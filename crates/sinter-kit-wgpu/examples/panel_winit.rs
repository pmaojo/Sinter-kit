//! Panel demo interactivo: winit + wgpu. Drag en knobs/faders, rueda,
//! flechas, doble clic reset, Esc cancela, Espacio pausa el VU sintético.
//! Sin cambios ni VU activo no se presenta frame (repintado bajo demanda).
//!
//! Uso: cargo run -p sinter-kit-wgpu --example panel_winit --release

use sinter_kit_ui::yaml::load_panel;
use sinter_kit_ui::PanelController;
use std::future::Future;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

const PANEL_YAML: &str = include_str!("../../../demo/panel.yaml");
const THEME_YAML: &str = include_str!("../../../demo/theme.yaml");

fn block_on<F: Future>(future: F) -> F::Output {
    let waker = std::task::Waker::noop();
    let mut cx = Context::from_waker(waker);
    let mut future = Box::pin(future);
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

struct App {
    controller: PanelController,
    window: Option<Arc<Window>>,
    surface: Option<wgpu::Surface<'static>>,
    renderer: Option<sinter_kit_wgpu::Renderer>,
    config: Option<wgpu::SurfaceConfiguration>,
    cursor: (f64, f64),
    shift: bool,
    vu_on: bool,
    started: Instant,
    last_frame: Instant,
}

impl App {
    fn panel_coords(&self) -> (f32, f32) {
        let (pw, ph) = self.controller.panel.size();
        let size = self.window.as_ref().map_or((pw, ph), |w| {
            let s = w.inner_size();
            (s.width as f32, s.height as f32)
        });
        let scale = (size.0 / pw).min(size.1 / ph);
        let ox = (size.0 - pw * scale) / 2.0;
        let oy = (size.1 - ph * scale) / 2.0;
        (
            (self.cursor.0 as f32 - ox) / scale,
            (self.cursor.1 as f32 - oy) / scale,
        )
    }
    fn request_redraw(&self) {
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }
    fn redraw(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32().min(0.05);
        self.last_frame = now;
        if self.vu_on {
            let t = now.duration_since(self.started).as_secs_f32();
            let rms = 0.10 + 0.07 * (t * 2.1).sin() * (t * 0.37).cos();
            self.controller
                .tick_vu(dt, rms.max(0.01), (rms * 0.92).max(0.01));
        }
        if !self.controller.is_dirty() && !self.vu_on {
            return; // reposo: cero frames presentados
        }
        let (Some(surface), Some(renderer), Some(config)) =
            (&self.surface, &mut self.renderer, &self.config)
        else {
            return;
        };
        let frame = match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f)
            | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            _ => return,
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = renderer_device(renderer).create_command_encoder(&Default::default());
        let dl = self.controller.display_list();
        let stats = renderer.draw(
            &mut encoder,
            &view,
            (config.width, config.height),
            &dl,
            wgpu::Color {
                r: 0.05,
                g: 0.05,
                b: 0.05,
                a: 1.0,
            },
        );
        if stats.layers_retessellated > 0 {
            eprintln!(
                "frame: {} capas ({} re-teseladas), {} vértices, {} triángulos, {} draws",
                stats.layers_total,
                stats.layers_retessellated,
                stats.vertices,
                stats.triangles,
                stats.draw_calls
            );
        }
        renderer_queue(renderer).submit([encoder.finish()]);
        renderer_queue(renderer).present(frame);
        self.controller.mark_clean();
        if self.vu_on {
            self.request_redraw();
        }
    }
}

// El renderer guarda device/queue; el ejemplo los pide prestados vía
// estos accesores para crear el encoder y presentar.
fn renderer_device(r: &sinter_kit_wgpu::Renderer) -> &wgpu::Device {
    r.device()
}
fn renderer_queue(r: &sinter_kit_wgpu::Renderer) -> &wgpu::Queue {
    r.queue()
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let (pw, ph) = self.controller.panel.size();
        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("Sinter Kit — panel demo wgpu")
                        .with_inner_size(winit::dpi::LogicalSize::new(pw, ph)),
                )
                .expect("crear ventana"),
        );
        let instance = wgpu::Instance::default();
        let surface = instance
            .create_surface(window.clone())
            .expect("crear superficie wgpu");
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .expect("sin adaptador GPU");
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .expect("sin device GPU");
        let size = window.inner_size();
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| {
                matches!(
                    f,
                    wgpu::TextureFormat::Bgra8UnormSrgb | wgpu::TextureFormat::Rgba8UnormSrgb
                )
            })
            .unwrap_or(caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        surface.configure(&device, &config);
        self.renderer = Some(sinter_kit_wgpu::Renderer::new(device, queue, format, 4));
        self.config = Some(config);
        self.surface = Some(surface);
        self.window = Some(window);
        self.request_redraw();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let (Some(surface), Some(renderer), Some(config)) =
                    (&self.surface, &self.renderer, &mut self.config)
                {
                    config.width = size.width.max(1);
                    config.height = size.height.max(1);
                    surface.configure(renderer.device(), config);
                }
                self.request_redraw();
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = (position.x, position.y);
                let (x, y) = self.panel_coords();
                let events = self.controller.pointer_move(x, y, self.shift);
                if !events.is_empty() {
                    eprintln!("{:?}", events[0]);
                    self.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                let (x, y) = self.panel_coords();
                let now_ms = self.started.elapsed().as_millis() as u64;
                let events = match state {
                    ElementState::Pressed => self.controller.pointer_down(x, y, now_ms),
                    ElementState::Released => self.controller.pointer_up(),
                };
                if !events.is_empty() {
                    eprintln!("{:?}", events[0]);
                }
                self.request_redraw();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let notches = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => (p.y / 40.0) as f32,
                };
                let (x, y) = self.panel_coords();
                self.controller.wheel(x, y, notches, self.shift);
                self.request_redraw();
            }
            WindowEvent::ModifiersChanged(m) => self.shift = m.state().shift_key(),
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                match &event.logical_key {
                    Key::Named(NamedKey::Space) => {
                        self.vu_on = !self.vu_on;
                        self.request_redraw();
                    }
                    Key::Named(named) => {
                        let name = format!("{named:?}");
                        self.controller.key(&name, self.shift);
                        self.request_redraw();
                    }
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested => self.redraw(),
            _ => {}
        }
    }
}

fn main() {
    let (panel, theme) = load_panel(PANEL_YAML, Some(THEME_YAML)).expect("YAML demo válido");
    let mut app = App {
        controller: PanelController::new(panel, theme),
        window: None,
        surface: None,
        renderer: None,
        config: None,
        cursor: (0.0, 0.0),
        shift: false,
        vu_on: true,
        started: Instant::now(),
        last_frame: Instant::now(),
    };
    EventLoop::new()
        .expect("event loop")
        .run_app(&mut app)
        .expect("ejecutar app");
}
