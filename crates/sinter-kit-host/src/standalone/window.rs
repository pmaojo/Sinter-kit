//! Ventana standalone: winit + renderer wgpu del SDK sobre el panel
//! declarado. Los gestos escriben parámetros atómicos (binding del
//! componente = id del parámetro) y el teclado toca notas.

use super::Shared;
use crate::{ExportableInstrument, HostEvent};
use sinter_kit_ui::yaml::load_panel;
use sinter_kit_ui::{PanelController, PanelEvent};
use std::future::Future;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

pub fn run<I: ExportableInstrument>(
    panel_yaml: &str,
    theme_yaml: &str,
    shared: Arc<Shared>,
) -> Result<(), String> {
    let (panel, theme) = load_panel(panel_yaml, Some(theme_yaml))?;
    let mut app = App::<I> {
        controller: PanelController::new(panel, theme),
        shared,
        window: None,
        surface: None,
        renderer: None,
        config: None,
        cursor: (0.0, 0.0),
        shift: false,
        started: Instant::now(),
        last_frame: Instant::now(),
        marker: std::marker::PhantomData,
    };
    EventLoop::new()
        .map_err(|e| format!("event loop: {e}"))?
        .run_app(&mut app)
        .map_err(|e| format!("ventana: {e}"))
}
struct App<I: ExportableInstrument> {
    controller: PanelController,
    shared: Arc<Shared>,
    window: Option<Arc<Window>>,
    surface: Option<wgpu::Surface<'static>>,
    renderer: Option<sinter_kit_wgpu::Renderer>,
    config: Option<wgpu::SurfaceConfiguration>,
    cursor: (f64, f64),
    shift: bool,
    started: Instant,
    last_frame: Instant,
    marker: std::marker::PhantomData<I>,
}
impl<I: ExportableInstrument> App<I> {
    fn panel_coords(&self) -> (f32, f32) {
        let (pw, ph) = self.controller.panel.size();
        let size = self.window.as_ref().map_or((pw, ph), |w| {
            let s = w.inner_size();
            (s.width as f32, s.height as f32)
        });
        let scale = (size.0 / pw).min(size.1 / ph).max(0.01);
        (
            (self.cursor.0 as f32 - (size.0 - pw * scale) / 2.0) / scale,
            (self.cursor.1 as f32 - (size.1 - ph * scale) / 2.0) / scale,
        )
    }
    fn apply_events(&self, events: Vec<PanelEvent>) {
        for event in events {
            let binding = self
                .controller
                .panel
                .rows
                .iter()
                .flatten()
                .find(|c| c.id == event.id)
                .and_then(|c| c.binding.clone());
            if let Some(binding) = binding {
                if let Some(index) = I::PARAMS.iter().position(|d| d.id == binding) {
                    let d = &I::PARAMS[index];
                    let value = d.min + event.value.clamp(0.0, 1.0) * (d.max - d.min);
                    self.shared.set_param(index, value);
                }
            }
        }
    }
    fn request_redraw(&self) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
    fn redraw(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32().min(0.05);
        self.last_frame = now;
        let rms_l = f32::from_bits(self.shared.meter_l.load(Ordering::Relaxed));
        let rms_r = f32::from_bits(self.shared.meter_r.load(Ordering::Relaxed));
        self.controller.tick_vu(dt, rms_l, rms_r);
        if !self.controller.is_dirty() {
            return;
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
        let mut encoder = renderer
            .device()
            .create_command_encoder(&Default::default());
        let display_list = self.controller.display_list();
        renderer.draw(
            &mut encoder,
            &view,
            (config.width, config.height),
            &display_list,
            wgpu::Color {
                r: 0.05,
                g: 0.05,
                b: 0.05,
                a: 1.0,
            },
        );
        renderer.queue().submit([encoder.finish()]);
        renderer.queue().present(frame);
        self.controller.mark_clean();
        self.request_redraw();
    }
}
fn block_on<F: Future>(future: F) -> F::Output {
    let waker = std::task::Waker::noop();
    let mut cx = Context::from_waker(waker);
    let mut future = Box::pin(future);
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}
impl<I: ExportableInstrument> ApplicationHandler for App<I> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let (pw, ph) = self.controller.panel.size();
        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title(I::META.name)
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
                self.apply_events(events);
                self.request_redraw();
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
                self.apply_events(events);
                self.request_redraw();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let notches = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => (p.y / 40.0) as f32,
                };
                let (x, y) = self.panel_coords();
                let events = self.controller.wheel(x, y, notches, self.shift);
                self.apply_events(events);
                self.request_redraw();
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.shift = modifiers.state().shift_key();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                // Fila A-K como teclado de una octava desde Do central.
                if let Key::Character(text) = &event.logical_key {
                    let keys = "awsedftgyhujk";
                    let semitones = [0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
                    let note = text
                        .to_lowercase()
                        .chars()
                        .next()
                        .and_then(|c| keys.find(c))
                        .map(|i| 60 + semitones[i]);
                    if let Some(note) = note {
                        self.shared.push_event(match event.state {
                            ElementState::Pressed => HostEvent::NoteOn {
                                timing: 0,
                                channel: 0,
                                note,
                                velocity: 0.9,
                            },
                            ElementState::Released => HostEvent::NoteOff {
                                timing: 0,
                                channel: 0,
                                note,
                                velocity: 0.0,
                            },
                        });
                    }
                } else if event.state == ElementState::Pressed {
                    if let Key::Named(named) = &event.logical_key {
                        if *named != NamedKey::Space {
                            let events = self.controller.key(&format!("{named:?}"), self.shift);
                            self.apply_events(events);
                            self.request_redraw();
                        }
                    }
                }
            }
            WindowEvent::RedrawRequested => self.redraw(),
            _ => {}
        }
    }
}
