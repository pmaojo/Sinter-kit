//! Plantillas de código por arquetipo para `sinter-kit new --template`.

use sinter_kit_app::Archetype;

/// Genera `src/lib.rs` basado en `sinter_kit_app::AppBuilder` para los
/// arquetipos `effect`, `groovebox`, `daw` y `hardware-lcd`.
pub fn archetype_lib_rs(name: &str, archetype: Archetype) -> String {
    let (extra_imports, extra_providers, extra_use, extra_body) = match archetype {
        Archetype::Effect | Archetype::Instrument => ("", "", "", ""),
        Archetype::Groovebox => (
            ", MidiProvider, TransportProvider",
            "\n        .with(TransportProvider::default().bpm(124.0))\n\
             \x20       .with(MidiProvider::default().with_learn())",
            "",
            "",
        ),
        Archetype::Daw => (
            ", MidiProvider, TransportProvider",
            "\n        .with(TransportProvider::default().bpm(120.0))\n\
             \x20       .with(MidiProvider::default().with_learn())\n\
             \x20       .with(PluginHostProvider::new().sandbox(true))\n\
             \x20       .with(McpProvider)",
            "use sinter_kit_mcp::McpProvider;\nuse sinter_kit_plugin_host::PluginHostProvider;\n",
            "",
        ),
        Archetype::HardwareLcd => (
            ", TransportProvider",
            "\n        .with(TransportProvider::default().bpm(120.0))",
            "use sinter_kit_module_sdk::SceneSequencer;\n",
            "\n/// Secuenciador `no_std` / `no_alloc` para bucle embebido.\n\
             #[must_use]\n\
             pub const fn embedded_sequencer() -> SceneSequencer {\n\
             \x20   SceneSequencer::new(120)\n\
             }\n",
        ),
    };

    format!(
        "//! Aplicación `{name}` ({kind}) generada por Sinter Kit.\n\n\
         use sinter_kit_app::{{\n\
         \x20   AppBuilder, AppError, AudioEngineProvider, PersistenceProvider, SinterApp,\n\
         \x20   UiBindingProvider{extra_imports},\n\
         }};\n\
         {extra_use}\n\
         pub const PANEL_YAML: &str = include_str!(\"../panel.yaml\");\n\
         pub const THEME_YAML: &str = include_str!(\"../theme.yaml\");\n\n\
         /// Ensambla el núcleo headless de `{name}`.\n\
         pub fn build_app() -> Result<SinterApp, AppError> {{\n\
         \x20   AppBuilder::new(\"{name}\")\n\
         \x20       .with(AudioEngineProvider::new())\n\
         \x20       .with(PersistenceProvider::versioned(1))\n\
         \x20       .with(UiBindingProvider::from_yaml(PANEL_YAML, Some(THEME_YAML.into()))){extra_providers}\n\
         \x20       .build()\n\
         }}\n{extra_body}",
        kind = archetype.as_str(),
    )
}

/// Genera `src/main.rs` ligero para los arquetipos basados en `SinterApp`.
pub fn archetype_main_rs(snake: &str) -> String {
    format!(
        "fn main() {{\n\
         \x20   let app = {snake}::build_app().expect(\"fallo al iniciar app\");\n\
         \x20   println!(\"{{}}\", app.catalog_json());\n\
         }}\n"
    )
}

/// Genera `panel.yaml` inicial adaptado al arquetipo.
pub fn archetype_panel_yaml(name: &str, archetype: Archetype) -> String {
    let rows = match archetype {
        Archetype::Effect => {
            "  - - id: k_drive\n      kind: knob\n      model: chicken_head\n      label: DRIVE\n      bind: fx.drive\n      value: 0.4\n\
             \x20   - id: k_mix\n      kind: knob\n      model: knurled_alu\n      label: MIX\n      bind: fx.mix\n      value: 0.5\n"
        }
        Archetype::Groovebox => {
            "  - - id: k_cutoff\n      kind: knob\n      model: chicken_head\n      label: CUTOFF\n      bind: groove.cutoff\n      value: 0.65\n\
             \x20   - id: k_swing\n      kind: knob\n      model: knurled_alu\n      label: SWING\n      bind: groove.swing\n      value: 0.1\n"
        }
        Archetype::Daw => {
            "  - - id: k_master\n      kind: fader\n      model: mixer_concave\n      label: MASTER\n      bind: master.gain\n      value: 0.8\n"
        }
        Archetype::HardwareLcd => {
            "  - - id: k_enc1\n      kind: knob\n      model: knurled_alu\n      label: ENC 1\n      bind: hw.enc1\n      value: 0.5\n"
        }
        Archetype::Instrument => {
            "  - - id: k_gain\n      kind: knob\n      model: knurled_alu\n      label: GAIN\n      bind: synth.gain\n      value: 0.7\n"
        }
    };
    format!("schema: 1\ntitle: {name}\ntheme: classic\nrows:\n{rows}")
}

/// Tema base mínimo para arquetipos nuevos.
pub fn archetype_theme_yaml(_name: &str) -> String {
    "schema: 1\nbase: classic\ntokens:\n  accent: \"#e88c30\"\n  light_angle: \"-125\"\n  relief: \"1.0\"\n".to_string()
}
