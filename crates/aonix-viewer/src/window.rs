//! The window: turns its events into calls on the [`Viewer`] and draws when
//! something changed.

use std::sync::Arc;
use std::time::{Duration, Instant};

use aonix::view::{Viewer, panel, tessellate};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::gpu::{self, Gpu};

/// Time between two columns of the animation.
const STEP: Duration = Duration::from_millis(350);
/// Frames shown before the speed is measured: opening the window is not it.
const WARM_UP: u32 = 30;
/// A press that moves less than this is a click, not a drag.
const CLICK: f32 = 4.0;

struct Screen {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    samples: wgpu::TextureView,
    gpu: Gpu,
}

struct App {
    viewer: Viewer,
    title: String,
    instance: wgpu::Instance,
    screen: Option<Screen>,
    cursor: [f32; 2],
    /// Where the button went down, while it is down.
    pressed: Option<[f32; 2]>,
    dragged: bool,
    /// The geometry no longer matches the viewer.
    stale: bool,
    next_step: Instant,
    /// Leave after this many frames, and report the speed.
    frames: Option<u32>,
    drawn: u32,
    started: Instant,
    outcome: Result<(), String>,
}

impl App {
    fn open(&mut self, event_loop: &ActiveEventLoop) -> Result<Screen, String> {
        let attributes = Window::default_attributes()
            .with_title(format!("AONIX - {}", self.title))
            .with_inner_size(LogicalSize::new(1200.0, 800.0));
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .map_err(|error| format!("cannot open a window: {error}"))?,
        );
        let surface = self
            .instance
            .create_surface(window.clone())
            .map_err(|error| format!("cannot draw on the window: {error}"))?;
        // A format without sRGB conversion, so colours arrive as written.
        let gpu = Gpu::new(&self.instance, Some(&surface), |adapter| {
            let formats = surface.get_capabilities(adapter).formats;
            let plain = formats
                .iter()
                .copied()
                .find(|format| !format.has_srgb_suffix());
            plain.unwrap_or(wgpu::TextureFormat::Bgra8Unorm)
        })?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
            .ok_or("the device cannot present to this window")?;
        config.format = gpu.format();
        config.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&gpu.device, &config);
        let samples = gpu.samples(config.width, config.height);
        self.viewer
            .resize(config.width as f32, config.height as f32);
        self.viewer.fit();
        Ok(Screen {
            window,
            surface,
            config,
            samples,
            gpu,
        })
    }

    fn draw(&mut self) {
        let Some(screen) = &mut self.screen else {
            return;
        };
        if self.stale {
            let mesh = tessellate(self.viewer.model(), &self.viewer.look());
            let bar = panel(&self.viewer.status(), self.viewer.viewport());
            screen.gpu.set_geometry(&mesh.vertices, &bar);
            self.stale = false;
        }
        screen
            .gpu
            .set_camera(self.viewer.transform(), self.viewer.viewport());
        let frame = match screen.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            // The window changed under us: set the surface up again.
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                screen.surface.configure(&screen.gpu.device, &screen.config);
                screen.window.request_redraw();
                return;
            }
            _ => return,
        };
        let target = frame.texture.create_view(&Default::default());
        screen.gpu.draw(&screen.samples, &target);
        screen.gpu.queue.present(frame);
        self.drawn += 1;
        if self.drawn == WARM_UP {
            self.started = Instant::now();
        }
    }

    fn redraw(&self) {
        if let Some(screen) = &self.screen {
            screen.window.request_redraw();
        }
    }

    /// Something shown changed, not only the camera.
    fn changed(&mut self) {
        self.stale = true;
        self.redraw();
    }

    /// Runs `move_camera` and rebuilds only if names appear or disappear.
    fn look_around(&mut self, move_camera: impl FnOnce(&mut Viewer)) {
        let labels = self.viewer.labels();
        move_camera(&mut self.viewer);
        self.stale |= labels != self.viewer.labels();
        self.redraw();
    }

    fn key(&mut self, event_loop: &ActiveEventLoop, key: KeyCode) {
        const DIGITS: [KeyCode; 9] = [
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
            KeyCode::Digit6,
            KeyCode::Digit7,
            KeyCode::Digit8,
            KeyCode::Digit9,
        ];
        match key {
            KeyCode::Escape => event_loop.exit(),
            KeyCode::KeyF => {
                self.look_around(Viewer::fit);
                // The panel is in screen units and the fit may change names.
                self.changed();
            }
            KeyCode::Space => {
                self.viewer.animate();
                self.next_step = Instant::now() + STEP;
                self.changed();
            }
            KeyCode::ArrowLeft | KeyCode::ArrowRight => {
                if self.viewer.step(key == KeyCode::ArrowRight) {
                    self.changed();
                }
            }
            other => {
                if let Some(input) = DIGITS.iter().position(|&digit| digit == other)
                    && self.viewer.toggle(input)
                {
                    self.changed();
                }
            }
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.screen.is_some() {
            return;
        }
        match self.open(event_loop) {
            Ok(screen) => {
                self.screen = Some(screen);
                self.changed();
            }
            Err(error) => {
                self.outcome = Err(error);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(screen) = &mut self.screen
                    && size.width > 0
                    && size.height > 0
                {
                    (screen.config.width, screen.config.height) = (size.width, size.height);
                    screen.surface.configure(&screen.gpu.device, &screen.config);
                    screen.samples = screen.gpu.samples(size.width, size.height);
                    self.viewer.resize(size.width as f32, size.height as f32);
                    self.changed();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let now = [position.x as f32, position.y as f32];
                let delta = [now[0] - self.cursor[0], now[1] - self.cursor[1]];
                self.cursor = now;
                if let Some(from) = self.pressed {
                    let far = (now[0] - from[0]).abs() + (now[1] - from[1]).abs();
                    self.dragged |= far > CLICK;
                    if self.dragged {
                        self.look_around(|viewer| viewer.pan(delta));
                    }
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => match state {
                ElementState::Pressed => {
                    (self.pressed, self.dragged) = (Some(self.cursor), false);
                }
                ElementState::Released => {
                    if self.pressed.take().is_some() && !self.dragged {
                        self.viewer.click(self.cursor);
                        self.changed();
                    }
                }
            },
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Right,
                ..
            } => {
                if self.viewer.mark_from(self.cursor) {
                    self.changed();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let notches = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(position) => position.y as f32 / 60.0,
                };
                let cursor = self.cursor;
                self.look_around(|viewer| viewer.zoom_at(cursor, 1.15_f32.powf(notches)));
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed
                    && let PhysicalKey::Code(key) = event.physical_key
                {
                    self.key(event_loop, key);
                }
            }
            WindowEvent::RedrawRequested => {
                self.draw();
                if let Some(limit) = self.frames {
                    if self.drawn >= limit {
                        event_loop.exit();
                    } else {
                        self.redraw();
                    }
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if !self.viewer.animating() {
            event_loop.set_control_flow(ControlFlow::Wait);
            return;
        }
        if Instant::now() >= self.next_step {
            if self.viewer.tick() {
                self.changed();
            }
            self.next_step = Instant::now() + STEP;
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_step));
    }
}

/// Opens the window and returns when it is closed, or after `frames` frames.
pub fn run(viewer: Viewer, title: &str, frames: Option<u32>) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|error| format!("no window system: {error}"))?;
    let mut app = App {
        viewer,
        title: title.to_string(),
        instance: gpu::instance(),
        screen: None,
        cursor: [0.0, 0.0],
        pressed: None,
        dragged: false,
        stale: true,
        next_step: Instant::now(),
        frames,
        drawn: 0,
        started: Instant::now(),
        outcome: Ok(()),
    };
    event_loop
        .run_app(&mut app)
        .map_err(|error| format!("the window failed: {error}"))?;
    if frames.is_some() && app.outcome.is_ok() {
        let counted = app.drawn.saturating_sub(WARM_UP);
        let seconds = app.started.elapsed().as_secs_f64();
        println!("{} frames shown", app.drawn);
        if counted > 0 {
            println!(
                "after the first {WARM_UP}: {:.0} per second, tied to the screen",
                f64::from(counted) / seconds
            );
        }
    }
    app.outcome
}
