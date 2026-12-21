//! Acid Kit: bassline acid completa construida solo con Sinter Kit.
//!
//! Secuenciador de 16 pasos (nota, gate, accent, slide), 32 patrones
//! en 4 bancos, 8 presets, tempo y swing, voz con ladder resonante,
//! envolvente de filtro, accent y slide reales, drive, delay
//! sincronizado y reverb. Se exporta a standalone, CLAP, VST3, web
//! y Android con la CLI `sinter-kit`.

pub mod acid;
pub mod export;
pub mod feedback;
pub mod pattern;
pub mod presets;
pub mod seq;
pub mod wav;

use sinter_kit_app::{
    AppBuilder, AppError, AudioEngineProvider, MidiProvider, PersistenceProvider, SinterApp,
    TransportProvider, UiBindingProvider,
};
use sinter_kit_host::ExportableInstrument;
use sinter_kit_ui::yaml::load_panel;
use sinter_kit_ui::{draw_panel, Panel, Theme};

/// Tipo exportable que busca la CLI `sinter-kit`.
pub type Instrument = export::AcidKit;

pub const PANEL_YAML: &str = include_str!("../panel.yaml");
pub const THEME_YAML: &str = include_str!("../theme.yaml");

/// Panel y tema de la app.
pub fn load_panel_app() -> Result<(Panel, Theme), String> {
    load_panel(PANEL_YAML, Some(THEME_YAML))
}

/// Ensambla Acid Kit sobre el App Kernel (`SinterApp`) con transporte a
/// 132 BPM, MIDI learn, persistencia versionada y auto-binding del panel.
pub fn build_app(sample_rate: f32) -> Result<SinterApp, AppError> {
    AppBuilder::new("acid-kit")
        .with(
            AudioEngineProvider::new()
                .sample_rate(sample_rate)
                .max_block_size(512),
        )
        .with(TransportProvider::default().bpm(132.0))
        .with(MidiProvider::default().with_learn())
        .with(PersistenceProvider::versioned(1))
        .with(UiBindingProvider::from_yaml(
            PANEL_YAML,
            Some(THEME_YAML.into()),
        ))
        .build()
}

/// SVG del panel con el renderer de referencia.
pub fn panel_svg() -> Result<String, String> {
    let (panel, theme) = load_panel_app()?;
    Ok(sinter_kit_ui::svg::render_svg(
        &draw_panel(&panel, &theme),
        &theme.font_family,
    ))
}

/// Estadísticas de un render offline.
#[derive(Debug, Clone, Copy)]
pub struct RenderStats {
    pub peak: f32,
    pub rms: f32,
    pub frames: usize,
}

/// Renderiza el patrón 0 sonando 2 compases a 132 BPM con un barrido
/// de cutoff, como demo verificable sin hardware.
pub fn render_demo(sample_rate: f32) -> (Vec<f32>, Vec<f32>, RenderStats) {
    let mut kit = Instrument::default();
    kit.set_param(export::idx::PLAY, 1.0);
    let seconds = 2.0 * 4.0 * 60.0 / 132.0 + 0.8;
    let total = (seconds * sample_rate) as usize;
    let (mut left, mut right) = (vec![0.0f32; total], vec![0.0f32; total]);
    let silence = vec![0.0f32; 512];
    let mut pos = 0;
    while pos < total {
        let end = (pos + 512).min(total);
        // Barrido de cutoff 0.35 → 0.85 → 0.5 a lo largo del render.
        let t = pos as f32 / total as f32;
        let cutoff = if t < 0.6 {
            0.35 + 0.5 * (t / 0.6)
        } else {
            0.85 - 0.35 * ((t - 0.6) / 0.4)
        };
        kit.set_param(export::idx::CUTOFF, cutoff);
        kit.process(
            &silence[..end - pos],
            &silence[..end - pos],
            &mut left[pos..end],
            &mut right[pos..end],
            &[],
            sample_rate,
        );
        pos = end;
    }
    // Fade final de 30 ms: cola limpia sin clic.
    let fade = (0.03 * sample_rate) as usize;
    for i in 0..fade.min(total) {
        let g = 1.0 - i as f32 / fade as f32;
        left[total - 1 - i] *= g;
        right[total - 1 - i] *= g;
    }
    let peak = left.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let rms = (left.iter().map(|s| s * s).sum::<f32>() / total as f32).sqrt();
    (
        left,
        right,
        RenderStats {
            peak,
            rms,
            frames: total,
        },
    )
}
