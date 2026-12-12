//! The only code that talks to the GPU: one pipeline that draws coloured
//! triangles, in world units through the camera and in screen units for the
//! panel. Vulkan only (`docs/09`).

use aonix::view::{BACKGROUND, Vertex};

use crate::block::block_on;

/// Smooths the edges of the shapes.
const SAMPLES: u32 = 4;
const STRIDE: u64 = 24;

const SHADER: &str = "
struct Camera { scale: vec2<f32>, offset: vec2<f32> }
@group(0) @binding(0) var<uniform> camera: Camera;
struct Out { @builtin(position) position: vec4<f32>, @location(0) color: vec4<f32> }
@vertex
fn vertex(@location(0) position: vec2<f32>, @location(1) color: vec4<f32>) -> Out {
    var out: Out;
    out.position = vec4<f32>(position * camera.scale + camera.offset, 0.0, 1.0);
    out.color = color;
    return out;
}
@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    return in.color;
}
";

pub fn instance() -> wgpu::Instance {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::VULKAN;
    wgpu::Instance::new(descriptor)
}

/// Triangles already on the GPU.
struct Batch {
    buffer: wgpu::Buffer,
    vertices: u32,
}

/// The camera of a batch and where it is written.
struct Space {
    uniform: wgpu::Buffer,
    bind: wgpu::BindGroup,
}

pub struct Gpu {
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    world: Space,
    screen: Space,
    circuit: Option<Batch>,
    panel: Option<Batch>,
    format: wgpu::TextureFormat,
}

impl Gpu {
    /// A device that draws to `format`, able to present to `surface` if given.
    pub fn new(
        instance: &wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
        format: impl FnOnce(&wgpu::Adapter) -> wgpu::TextureFormat,
    ) -> Result<Self, String> {
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: surface,
            apply_limit_buckets: false,
        }))
        .map_err(|error| format!("no Vulkan device found: {error}"))?;
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .map_err(|error| format!("cannot open the device: {error}"))?;
        let format = format(&adapter);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let space = || {
            let uniform = device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: 16,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                }],
            });
            Space { uniform, bind }
        };
        let (world, screen) = (space(), space());
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: STRIDE,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4],
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: SAMPLES,
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        Ok(Self {
            adapter,
            device,
            queue,
            pipeline,
            world,
            screen,
            circuit: None,
            panel: None,
            format,
        })
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    fn upload(&self, vertices: &[Vertex]) -> Option<Batch> {
        if vertices.is_empty() {
            return None;
        }
        // Filled by slices: an iterator of single bytes is many times slower.
        let mut bytes = Vec::with_capacity(vertices.len() * STRIDE as usize);
        for vertex in vertices {
            for value in vertex.position.iter().chain(&vertex.color) {
                bytes.extend_from_slice(&value.to_ne_bytes());
            }
        }
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: bytes.len() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.queue.write_buffer(&buffer, 0, &bytes);
        Some(Batch {
            buffer,
            vertices: vertices.len() as u32,
        })
    }

    /// Replaces the geometry. Only needed when what is shown changes; moving
    /// the camera is not one of those times.
    pub fn set_geometry(&mut self, circuit: &[Vertex], panel: &[Vertex]) {
        self.circuit = self.upload(circuit);
        self.panel = self.upload(panel);
    }

    /// The camera (scale and offset) and the size of the window, for the panel.
    pub fn set_camera(&self, transform: [f32; 4], viewport: [f32; 2]) {
        let write = |space: &Space, values: [f32; 4]| {
            let bytes: Vec<u8> = values
                .iter()
                .flat_map(|value| value.to_ne_bytes())
                .collect();
            self.queue.write_buffer(&space.uniform, 0, &bytes);
        };
        write(&self.world, transform);
        write(
            &self.screen,
            [2.0 / viewport[0], -2.0 / viewport[1], -1.0, 1.0],
        );
    }

    /// The multisampled texture a frame of this size is drawn into.
    pub fn samples(&self, width: u32, height: u32) -> wgpu::TextureView {
        self.device
            .create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: SAMPLES,
                dimension: wgpu::TextureDimension::D2,
                format: self.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
            .create_view(&Default::default())
    }

    /// Draws the circuit and then the panel into `target`.
    pub fn draw(&self, samples: &wgpu::TextureView, target: &wgpu::TextureView) {
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let [red, green, blue, alpha] = BACKGROUND.map(f64::from);
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: samples,
                    depth_slice: None,
                    resolve_target: Some(target),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: red,
                            g: green,
                            b: blue,
                            a: alpha,
                        }),
                        store: wgpu::StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            for (batch, space) in [(&self.circuit, &self.world), (&self.panel, &self.screen)] {
                if let Some(batch) = batch {
                    pass.set_bind_group(0, &space.bind, &[]);
                    pass.set_vertex_buffer(0, batch.buffer.slice(..));
                    pass.draw(0..batch.vertices, 0..1);
                }
            }
        }
        self.queue.submit([encoder.finish()]);
    }

    /// Waits until the GPU has finished what was sent.
    pub fn wait(&self) -> Result<(), String> {
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map(drop)
            .map_err(|error| format!("the GPU stopped answering: {error}"))
    }
}
