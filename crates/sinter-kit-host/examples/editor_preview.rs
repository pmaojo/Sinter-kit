//! Preview del raster software del editor: panel de la plantilla a
//! PPM (sin GPU ni ventana), para juzgar el aspecto a ojo.
//! Uso: cargo run -p sinter-kit-host --features plugin \
//!   --example editor_preview -- /tmp/panel.ppm [ancho] [alto]
use std::io::Write;

fn main() {
    if std::env::args().any(|a| a == "--window") {
        window_smoke::run();
        return;
    }
    let panel_yaml = include_str!("../../../templates/instrument-app/panel.yaml");
    let theme_yaml = include_str!("../../../templates/instrument-app/theme.yaml");
    let (panel, theme) = sinter_kit_ui::yaml::load_panel(panel_yaml, Some(theme_yaml))
        .expect("panel de la plantilla");
    let controller = sinter_kit_ui::PanelController::new(panel, theme);
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).map_or("/tmp/panel.ppm", String::as_str);
    let width: u32 = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(960);
    let height: u32 = args.get(3).and_then(|a| a.parse().ok()).unwrap_or(480);
    let pixmap =
        sinter_kit_host::plugin::render_display_list(&controller.display_list(), width, height)
            .expect("pixmap");
    let mut out = Vec::new();
    out.extend_from_slice(format!("P6\n{width} {height}\n255\n").as_bytes());
    for px in pixmap.pixels() {
        out.extend_from_slice(&[px.red(), px.green(), px.blue()]);
    }
    std::fs::File::create(path)
        .and_then(|mut f| f.write_all(&out))
        .expect("escribir PPM");
    println!("{path}: {width}x{height}");
}

/// Instrumento mínimo para el smoke de ventana (`--window`): abre el
/// editor real (baseview+softbuffer) sin DAW, espera y cierra.
mod window_smoke {
    use sinter_kit_host::plugin::nice_plug::editor::EditorHandle;
    use sinter_kit_host::plugin::nice_plug::prelude::*;
    use sinter_kit_host::plugin::PluginAdapter;
    use sinter_kit_host::{ExportableInstrument, HostEvent, HostParam, InstrumentMeta};
    use std::sync::Arc;

    #[derive(Default)]
    pub struct Smoke;
    impl ExportableInstrument for Smoke {
        const META: InstrumentMeta = InstrumentMeta {
            name: "Editor Smoke",
            vendor: "Sinter Kit",
            version: "0.1.0",
            url: "",
            email: "",
            clap_id: "dev.sinter-kit.smoke",
            vst3_id: *b"SinterEditorSmk1",
            description: "smoke",
        };
        const PANEL_YAML: Option<&'static str> =
            Some(include_str!("../../../templates/instrument-app/panel.yaml"));
        const THEME_YAML: Option<&'static str> =
            Some(include_str!("../../../templates/instrument-app/theme.yaml"));
        const PARAMS: &'static [HostParam] = &[
            HostParam::normalized("filter.cutoff", "Cutoff", 0.72),
            HostParam::normalized("filter.resonance", "Resonance", 0.45),
            HostParam::normalized("amp.level", "Level", 0.68),
        ];
        fn process(
            &mut self,
            _il: &[f32],
            _ir: &[f32],
            ol: &mut [f32],
            or: &mut [f32],
            _e: &[HostEvent],
            _sr: f32,
        ) {
            ol.fill(0.0);
            or.fill(0.0);
        }
        fn set_param(&mut self, _i: usize, _v: f32) {}
        fn get_param(&self, _i: usize) -> f32 {
            0.5
        }
    }

    struct NullHost;
    impl nice_plug::context::gui::GuiContextInner for NullHost {
        fn plugin_api(&self) -> nice_plug::context::PluginApi {
            nice_plug::context::PluginApi::Standalone
        }
        unsafe fn raw_begin_set_parameter(&self, _p: nice_plug::params::internals::ParamPtr) {}
        unsafe fn raw_set_parameter_normalized(
            &self,
            _p: nice_plug::params::internals::ParamPtr,
            _v: f32,
        ) {
        }
        unsafe fn raw_end_set_parameter(&self, _p: nice_plug::params::internals::ParamPtr) {}
        fn get_state(&self) -> PluginState {
            PluginState {
                version: String::new(),
                params: Default::default(),
                fields: Default::default(),
            }
        }
        fn set_state(&self, _s: PluginState) {}
        fn request_restart(&self) {}
    }

    pub fn run() {
        let mut adapter = PluginAdapter::<Smoke>::default();
        let executor = AsyncExecutor::new(Arc::new(|_| {}), Arc::new(|_| {}));
        let editor = adapter.editor(executor).expect("editor con panel");
        let gui = nice_plug::context::gui::GuiContext::new(Arc::new(NullHost));
        let spawned = editor
            .spawn(None, false, None, gui, None)
            .expect("spawn baseview");
        spawned.handle.show(&spawned.window).expect("show");
        std::thread::sleep(std::time::Duration::from_millis(2500));
        let size = spawned.window.size();
        println!(
            "ventana abierta={} tamaño físico={}x{} escala={}",
            spawned.window.is_open(),
            size.physical.width,
            size.physical.height,
            size.scale_factor
        );
        assert!(spawned.window.is_open(), "la ventana murió (¿present?)");
        spawned.window.close();
        println!("smoke OK");
    }
}
