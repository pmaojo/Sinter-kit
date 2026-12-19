//! Editor gráfico del plugin: ventana baseview embebida en el DAW
//! que renderiza el panel del kit con raster software (tiny-skia +
//! softbuffer). nice-plug 0.4.2 no trae ventana: su trait `Editor`
//! es agnóstico y está pensado para baseview sin depender de él.
//!
//! wgpu dentro de baseview no se usa: sin GPU en la máquina de
//! desarrollo (`/dev/dri` ausente) no se puede verificar, y metería
//! ~150 crates en cada plugin. La display list es idéntica; si un
//! día se mide que el raster software no llega, el renderer wgpu
//! del SDK puede sustituir a `raster` sin tocar gesto ni host.

mod handler;
mod paint;
mod raster;
mod surface;
#[cfg(test)]
mod tests;

use super::params::DynamicParams;
use crate::HostParam;
use handler::EditorHandler;

use nice_plug::context::gui::GuiContext;
use nice_plug::editor::dpi::{NativeSize, Size as NiceSize};
use nice_plug::editor::{
    Editor, EditorHandle, HostMethods, ParentWindowHandle as NiceParent, ResizeHint, SpawnedEditor,
};
/// Raster software de una display list (el mismo del editor):
/// útil para previews y miniaturas sin GPU ni ventana.
pub use raster::render as render_display_list;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use surface::PanelSurface;

/// Estado compartido editor ↔ handle (hilos del host y de ventana).
pub struct Shared {
    dirty: AtomicBool,
    native_size: Mutex<(u32, u32)>,
}

impl Shared {
    fn new(size: (u32, u32)) -> Self {
        Self {
            dirty: AtomicBool::new(true),
            native_size: Mutex::new(size),
        }
    }

    fn mark_dirty(&self) {
        self.dirty.store(true, Ordering::Relaxed);
    }

    fn take_dirty(&self) -> bool {
        self.dirty.swap(false, Ordering::Relaxed)
    }

    fn set_native_size(&self, size: baseview::WindowSize) {
        let native: baseview::dpi::NativeSize<u32> = size.to_native_size();
        if let Ok(mut current) = self.native_size.lock() {
            *current = (native.width.max(1), native.height.max(1));
        }
        self.mark_dirty();
    }

    fn native_size(&self) -> (u32, u32) {
        self.native_size.lock().map_or((640, 320), |s| *s)
    }
}

/// Editor del panel declarado por el instrumento.
pub struct PanelEditor {
    descriptors: &'static [HostParam],
    params: Arc<DynamicParams>,
    panel_yaml: &'static str,
    theme_yaml: Option<&'static str>,
    title: &'static str,
    panel_size: (f32, f32),
    shared: Arc<Shared>,
}

impl PanelEditor {
    pub(super) fn new(
        descriptors: &'static [HostParam],
        params: Arc<DynamicParams>,
        panel_yaml: &'static str,
        theme_yaml: Option<&'static str>,
        title: &'static str,
    ) -> Option<Self> {
        // Panel inválido = sin editor (UI genérica del DAW), nunca
        // un plugin que no abre. El error se ve en standalone/CLI.
        let (panel, _) = sinter_kit_ui::yaml::load_panel(panel_yaml, theme_yaml).ok()?;
        let panel_size = panel.size();
        Some(Self {
            descriptors,
            params,
            panel_yaml,
            theme_yaml,
            title,
            panel_size,
            shared: Arc::new(Shared::new((
                panel_size.0.round() as u32,
                panel_size.1.round() as u32,
            ))),
        })
    }
}

/// Handle del editor abierto; la ventana la posee el wrapper.
pub struct PanelEditorHandle {
    shared: Arc<Shared>,
}

impl EditorHandle for PanelEditorHandle {
    type Window = baseview::Window;
    type Error = baseview::Error;

    fn run_until_closed(window: Self::Window) -> Result<(), Self::Error> {
        window.run_until_closed()
    }

    fn set_parent(&self, parent: NiceParent, window: &Self::Window) -> Result<(), Self::Error> {
        window.set_parent(&parent)
    }

    fn show(&self, window: &Self::Window) -> Result<(), Self::Error> {
        window.show()
    }

    fn hide(&self, window: &Self::Window) -> Result<(), Self::Error> {
        window.hide()
    }

    fn set_size(
        &self,
        new_size: NativeSize<u32>,
        window: &Self::Window,
    ) -> Result<(), Self::Error> {
        if let Ok(mut current) = self.shared.native_size.lock() {
            *current = (new_size.width.max(1), new_size.height.max(1));
        }
        self.shared.mark_dirty();
        window.resize(baseview::dpi::NativeSize::new(
            f64::from(new_size.width),
            f64::from(new_size.height),
        ))
    }

    fn host_main_thread_callback(&self, window: &Self::Window) {
        window.host_main_thread_callback();
    }

    fn set_fallback_scale_factor(
        &self,
        scale_factor: f64,
        window: &Self::Window,
    ) -> Result<(), Self::Error> {
        window.suggest_fallback_scale_factor(scale_factor)
    }

    fn state_changed(&self) {
        self.shared.mark_dirty();
    }

    fn param_value_changed(&self, _id: &str, _normalized_value: f32) {
        // El valor ya vive en DynamicParams; on_frame lo refleja.
        self.shared.mark_dirty();
    }

    fn param_modulation_changed(&self, _id: &str, _modulation_offset: f32) {}
}

/// Adaptador de callbacks del host: nice-plug → baseview.
struct HostAdapter {
    callbacks: Box<dyn nice_plug::editor::HostCallbacks>,
}

impl baseview::host::HostCallbacks for HostAdapter {
    fn request_resize(
        &mut self,
        new_size: baseview::WindowSize,
    ) -> Result<(), baseview::HandlerError> {
        let size: NiceSize = new_size.to_native_size::<f64>().into();
        self.callbacks
            .request_resize(size, new_size.scale_factor)
            .map_err(baseview::HandlerError::from_boxed)
    }

    fn destroyed(&mut self) {
        self.callbacks.destroyed();
    }
}

struct MainThreadAdapter {
    caller: Box<dyn nice_plug::editor::HostMainThreadCaller>,
}

impl baseview::host::HostMainThreadCaller for MainThreadAdapter {
    fn call_main_thread(&mut self) {
        self.caller.call_main_thread();
    }
}

impl Editor for PanelEditor {
    type Handle = PanelEditorHandle;

    fn spawn(
        &self,
        parent: Option<NiceParent>,
        wait_for_parent: bool,
        fallback_scale_factor: Option<f64>,
        gui_context: GuiContext,
        host: Option<HostMethods>,
    ) -> Result<SpawnedEditor<Self::Handle>, Box<dyn std::error::Error>> {
        let mut settings = baseview::WindowSettings::new()
            .with_title(self.title)
            .with_size(baseview::dpi::LogicalSize::new(
                f64::from(self.panel_size.0),
                f64::from(self.panel_size.1),
            ))
            .with_resizable(true)
            .with_wait_for_parent(wait_for_parent);
        if let Some(parent) = &parent {
            settings = settings.with_parent(parent);
        }
        if let Some(scale) = fallback_scale_factor {
            settings = settings.with_fallback_scale_factor(scale);
        }
        let baseview_host = host.map(|host| {
            baseview::host::Host::new()
                .with_callbacks(HostAdapter {
                    callbacks: host.callbacks,
                })
                .with_main_thread(MainThreadAdapter {
                    caller: host.main_thread_caller,
                })
        });
        let (descriptors, params, panel_yaml, theme_yaml, shared) = (
            self.descriptors,
            Arc::clone(&self.params),
            self.panel_yaml,
            self.theme_yaml,
            Arc::clone(&self.shared),
        );
        let window = baseview::Window::create_with_host(
            settings,
            move |context| {
                let surface =
                    PanelSurface::new(panel_yaml, theme_yaml, descriptors, params, gui_context)
                        .map_err(|e| baseview::HandlerError::from_boxed(e.into()))?;
                EditorHandler::new(context, surface, shared)
            },
            baseview_host,
        )?;
        self.shared.set_native_size(window.size());
        Ok(SpawnedEditor {
            handle: PanelEditorHandle {
                shared: Arc::clone(&self.shared),
            },
            window,
        })
    }

    fn size(&self) -> NativeSize<u32> {
        let (width, height) = self.shared.native_size();
        NativeSize::new(width, height)
    }

    fn resize_hint(&self) -> ResizeHint {
        ResizeHint::RESIZABLE
    }
}
