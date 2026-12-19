//! Handler baseview: eventos de ventana ↔ superficie del panel y
//! presentación softbuffer del raster software.

use super::raster;
use super::surface::PanelSurface;
use super::Shared;
use baseview::{
    Event, EventStatus, HandlerError, MouseButton, MouseEvent, PlatformHandle, ScrollDelta,
    WindowContext, WindowHandler, WindowSize,
};
use keyboard_types::{Key, KeyState, NamedKey};
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub struct EditorHandler {
    inner: Mutex<Inner>,
}

struct Inner {
    surface: PanelSurface,
    // El contexto debe vivir tanto como la superficie softbuffer.
    _context: softbuffer::Context<PlatformHandle>,
    soft: softbuffer::Surface<PlatformHandle, PlatformHandle>,
    size: (u32, u32),
    cursor: (f64, f64),
    started: Instant,
    last_frame: Instant,
    shared: Arc<Shared>,
    presented: bool,
}

impl EditorHandler {
    pub fn new(
        context: WindowContext,
        surface: PanelSurface,
        shared: Arc<Shared>,
    ) -> Result<Self, HandlerError> {
        let handle = context.platform_handle();
        let soft_context = softbuffer::Context::new(handle.clone())
            .map_err(|e| HandlerError::from_boxed(e.to_string().into()))?;
        let mut soft = softbuffer::Surface::new(&soft_context, handle)
            .map_err(|e| HandlerError::from_boxed(e.to_string().into()))?;
        let physical = context.size().physical;
        let size = (physical.width.max(1), physical.height.max(1));
        if let (Some(w), Some(h)) = (NonZeroU32::new(size.0), NonZeroU32::new(size.1)) {
            let _ = soft.resize(w, h);
        }
        shared.set_native_size(context.size());
        let now = Instant::now();
        Ok(Self {
            inner: Mutex::new(Inner {
                surface,
                _context: soft_context,
                soft,
                size,
                cursor: (0.0, 0.0),
                started: now,
                last_frame: now,
                shared,
                presented: false,
            }),
        })
    }
}

impl Inner {
    /// Píxel físico de ventana → coordenadas de panel (letterbox).
    fn panel_coords(&self, x: f64, y: f64) -> (f32, f32) {
        let (scale, ox, oy) = raster::fit(self.surface.panel_size(), self.size);
        ((x as f32 - ox) / scale, (y as f32 - oy) / scale)
    }

    fn present(&mut self) -> Result<(), HandlerError> {
        let list = self.surface.display_list();
        let Some(pixmap) = raster::render(&list, self.size.0, self.size.1) else {
            return Ok(());
        };
        let mut buffer = self
            .soft
            .buffer_mut()
            .map_err(|e| HandlerError::from_boxed(e.to_string().into()))?;
        let (bw, bh) = (buffer.width().get(), buffer.height().get());
        for y in 0..bh.min(self.size.1) {
            for x in 0..bw.min(self.size.0) {
                if let Some(px) = pixmap.pixel(x, y) {
                    buffer[(y * bw + x) as usize] = (u32::from(px.red()) << 16)
                        | (u32::from(px.green()) << 8)
                        | u32::from(px.blue());
                }
            }
        }
        buffer
            .present()
            .map_err(|e| HandlerError::from_boxed(e.to_string().into()))?;
        self.surface.mark_clean();
        self.presented = true;
        Ok(())
    }
}

impl WindowHandler for EditorHandler {
    fn on_frame(&self) -> Result<(), HandlerError> {
        let Ok(mut inner) = self.inner.lock() else {
            return Ok(());
        };
        let now = Instant::now();
        let dt = now.duration_since(inner.last_frame).as_secs_f32().min(0.05);
        inner.last_frame = now;
        // Automatización entrante y agujas: sondeo por frame del
        // temporizador baseview; solo se repinta si algo cambió.
        inner.surface.sync_from_host();
        inner.surface.tick(dt);
        let host_dirty = inner.shared.take_dirty();
        if host_dirty || inner.surface.is_dirty() || !inner.presented {
            inner.present()?;
        }
        Ok(())
    }

    fn resized(&self, new_size: WindowSize) -> Result<(), HandlerError> {
        let Ok(mut inner) = self.inner.lock() else {
            return Ok(());
        };
        inner.size = (
            new_size.physical.width.max(1),
            new_size.physical.height.max(1),
        );
        if let (Some(w), Some(h)) = (NonZeroU32::new(inner.size.0), NonZeroU32::new(inner.size.1)) {
            inner
                .soft
                .resize(w, h)
                .map_err(|e| HandlerError::from_boxed(e.to_string().into()))?;
        }
        inner.shared.set_native_size(new_size);
        inner.presented = false;
        Ok(())
    }

    fn on_event(&self, event: Event) -> EventStatus {
        let Ok(mut inner) = self.inner.lock() else {
            return EventStatus::Ignored;
        };
        match event {
            Event::Mouse(mouse) => {
                match mouse {
                    MouseEvent::CursorMoved {
                        position,
                        modifiers,
                    } => {
                        inner.cursor = (position.x, position.y);
                        let (x, y) = inner.panel_coords(position.x, position.y);
                        inner.surface.pointer_move(x, y, modifiers.shift());
                    }
                    MouseEvent::ButtonPressed {
                        button: MouseButton::Left,
                        ..
                    } => {
                        let (x, y) = inner.panel_coords(inner.cursor.0, inner.cursor.1);
                        let now_ms = inner.started.elapsed().as_millis() as u64;
                        inner.surface.pointer_down(x, y, now_ms);
                    }
                    MouseEvent::ButtonReleased {
                        button: MouseButton::Left,
                        ..
                    } => inner.surface.pointer_up(),
                    MouseEvent::WheelScrolled { delta, modifiers } => {
                        let notches = match delta {
                            ScrollDelta::Lines { y, .. } => y,
                            ScrollDelta::Pixels { y, .. } => y / 40.0,
                        };
                        let (x, y) = inner.panel_coords(inner.cursor.0, inner.cursor.1);
                        inner.surface.wheel(x, y, notches, modifiers.shift());
                    }
                    _ => {}
                }
                EventStatus::Captured
            }
            Event::Keyboard(keyboard) => {
                if keyboard.state != KeyState::Down {
                    return EventStatus::Ignored;
                }
                let name = match &keyboard.key {
                    Key::Named(NamedKey::ArrowUp) => "ArrowUp",
                    Key::Named(NamedKey::ArrowDown) => "ArrowDown",
                    Key::Named(NamedKey::ArrowLeft) => "ArrowLeft",
                    Key::Named(NamedKey::ArrowRight) => "ArrowRight",
                    Key::Named(NamedKey::PageUp) => "PageUp",
                    Key::Named(NamedKey::PageDown) => "PageDown",
                    Key::Named(NamedKey::Home) => "Home",
                    Key::Named(NamedKey::End) => "End",
                    Key::Named(NamedKey::Escape) => "Escape",
                    Key::Named(NamedKey::Enter) => "Enter",
                    Key::Named(NamedKey::Backspace) => "Backspace",
                    Key::Named(NamedKey::Delete) => "Delete",
                    Key::Character(c) if c == " " => "Space",
                    _ => return EventStatus::Ignored,
                };
                inner.surface.key(name, keyboard.modifiers.shift());
                EventStatus::Captured
            }
            _ => EventStatus::Ignored,
        }
    }
}
