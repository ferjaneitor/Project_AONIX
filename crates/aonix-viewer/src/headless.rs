//! Drawing without a window: a picture to a file, and how fast frames come.

use std::time::Instant;

use aonix::view::{Viewer, panel, tessellate};

use crate::gpu::{self, Gpu};
use crate::png;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

struct Canvas {
    gpu: Gpu,
    texture: wgpu::Texture,
    samples: wgpu::TextureView,
    width: u32,
    height: u32,
}

impl Canvas {
    /// The viewer fitted to a canvas of this size, its geometry uploaded.
    fn new(viewer: &mut Viewer, width: u32, height: u32) -> Result<Self, String> {
        let mut gpu = Gpu::new(&gpu::instance(), None, |_| FORMAT)?;
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let samples = gpu.samples(width, height);
        viewer.resize(width as f32, height as f32);
        viewer.fit();
        let mesh = tessellate(viewer.model(), &viewer.look());
        gpu.set_geometry(&mesh.vertices, &panel(&viewer.status(), viewer.viewport()));
        gpu.set_camera(viewer.transform(), viewer.viewport());
        Ok(Self {
            gpu,
            texture,
            samples,
            width,
            height,
        })
    }

    fn frame(&self) {
        let target = self.texture.create_view(&Default::default());
        self.gpu.draw(&self.samples, &target);
    }

    /// The pixels of the last frame, RGBA.
    fn pixels(&self) -> Result<Vec<u8>, String> {
        // Rows in a buffer are padded to a multiple of 256 bytes.
        let row = self.width * 4;
        let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(padded) * u64::from(self.height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            self.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: None,
                },
            },
            self.texture.size(),
        );
        self.gpu.queue.submit([encoder.finish()]);
        let (sender, receiver) = std::sync::mpsc::channel();
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                let _ = sender.send(result);
            });
        self.gpu.wait()?;
        receiver
            .recv()
            .map_err(|_| "the frame was never read back".to_string())?
            .map_err(|error| format!("cannot read the frame: {error}"))?;
        let mapped = buffer
            .slice(..)
            .get_mapped_range()
            .map_err(|error| format!("cannot read the frame: {error}"))?;
        Ok(mapped
            .chunks(padded as usize)
            .flat_map(|line| line[..row as usize].iter().copied())
            .collect())
    }
}

/// Saves what the window would show, at `width` x `height`, as a PNG.
pub fn screenshot(viewer: &mut Viewer, width: u32, height: u32, file: &str) -> Result<(), String> {
    if !file.ends_with(".png") {
        return Err(format!("the screenshot must end in .png, not {file}"));
    }
    let canvas = Canvas::new(viewer, width, height)?;
    canvas.frame();
    let bytes = png::encode(width, height, &canvas.pixels()?);
    std::fs::write(file, bytes).map_err(|error| format!("cannot write {file}: {error}"))
}

/// Draws `frames` frames with the camera moving, waiting for each; returns the
/// seconds per frame.
fn pace(viewer: &mut Viewer, canvas: &Canvas, frames: u32) -> Result<f64, String> {
    canvas.frame();
    canvas.gpu.wait()?;
    let start = Instant::now();
    for frame in 0..frames {
        let way = if frame % 100 < 50 { 4.0 } else { -4.0 };
        viewer.pan([way, 0.0]);
        canvas.gpu.set_camera(viewer.transform(), viewer.viewport());
        canvas.frame();
        canvas.gpu.wait()?;
    }
    Ok(start.elapsed().as_secs_f64() / f64::from(frames.max(1)))
}

/// How fast frames come with the whole circuit in view and, zoomed in enough
/// for every name to be part of the geometry, in the heaviest case.
pub fn bench(viewer: &mut Viewer, width: u32, height: u32, frames: u32) -> Result<String, String> {
    let mut canvas = Canvas::new(viewer, width, height)?;
    let info = canvas.gpu.adapter.get_info();
    let mut report = format!(
        "{} ({:?}), {width}x{height}, {} nodes",
        info.name,
        info.backend,
        viewer.model().nodes.len()
    );
    for case in ["whole circuit", "zoomed in, with names"] {
        if !report.ends_with("nodes") {
            let middle = [width as f32 / 2.0, height as f32 / 2.0];
            viewer.zoom_at(middle, (1.0 / viewer.zoom()).max(1.0));
        }
        // What a change of state costs: new geometry, as when a level lights up.
        let start = Instant::now();
        let mesh = tessellate(viewer.model(), &viewer.look());
        canvas
            .gpu
            .set_geometry(&mesh.vertices, &panel(&viewer.status(), viewer.viewport()));
        let rebuild = start.elapsed().as_secs_f64();
        canvas.gpu.set_camera(viewer.transform(), viewer.viewport());
        let per_frame = pace(viewer, &canvas, frames)?;
        report.push_str(&format!(
            "\n{case}: {} vertices, {:.2} ms per frame = {:.0} fps, rebuild {:.2} ms",
            mesh.vertices.len(),
            per_frame * 1000.0,
            1.0 / per_frame,
            rebuild * 1000.0
        ));
    }
    Ok(report)
}
