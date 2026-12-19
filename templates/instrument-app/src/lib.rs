//! Plantilla de instrumento Sinter Kit.
//!
//! Piezas: [`synth::MonoSynth`] (contrato `SynthEngine`), panel declarado
//! en `panel.yaml`/`theme.yaml` y render offline verificable sin GPU ni
//! tarjeta de sonido. El binario escribe `render.wav` y `panel.svg`.

pub mod export;
pub mod synth;

/// Tipo exportable que busca la CLI `sinter-kit`.
pub type Instrument = export::TemplateInstrument;
pub mod wav;

use sinter_kit_engine::EngineHost;
use sinter_kit_synth_api::EngineEvent;
use sinter_kit_ui::yaml::load_panel;
use sinter_kit_ui::{draw_panel, Panel, Theme};

/// Panel y tema de la plantilla, embebidos para que el binario sea autónomo.
pub const PANEL_YAML: &str = include_str!("../panel.yaml");
pub const THEME_YAML: &str = include_str!("../theme.yaml");

/// Carga el panel declarado y su tema.
pub fn load_template_panel() -> Result<(Panel, Theme), String> {
    load_panel(PANEL_YAML, Some(THEME_YAML))
}

/// SVG del panel con el renderer de referencia.
pub fn panel_svg() -> Result<String, String> {
    let (panel, theme) = load_template_panel()?;
    Ok(sinter_kit_ui::svg::render_svg(
        &draw_panel(&panel, &theme),
        &theme.font_family,
    ))
}

/// Resultado medible de un render offline.
#[derive(Debug, Clone, Copy)]
pub struct RenderStats {
    pub peak: f32,
    pub rms: f32,
    pub frames: usize,
}

/// Renderiza una frase corta (La menor) aplicando los bindings del panel.
///
/// Devuelve los canales y sus estadísticas: es la prueba de que la
/// plantilla suena sin necesitar hardware.
pub fn render_phrase(sample_rate: f32) -> Result<(Vec<f32>, Vec<f32>, RenderStats), String> {
    let (panel, _theme) = load_template_panel()?;
    let mut synth = synth::MonoSynth::new(synth::Params::default());
    for row in &panel.rows {
        for comp in row {
            if let Some(binding) = &comp.binding {
                synth.set_binding(binding, comp.value);
            }
        }
    }
    let mut host = EngineHost::new();
    let id = host.register(Box::new(synth));
    host.prepare(sample_rate, 512);

    // (nota, inicio en segundos, duración) — frase determinista.
    let notes = [
        (57u8, 0.0f32, 0.45f32),
        (60, 0.5, 0.45),
        (64, 1.0, 0.45),
        (69, 1.5, 0.9),
    ];
    let total = (2.6 * sample_rate) as usize;
    let (mut left, mut right) = (vec![0.0f32; total], vec![0.0f32; total]);
    let mut events: Vec<(usize, EngineEvent)> = Vec::new();
    for (note, start, dur) in notes {
        events.push((
            (start * sample_rate) as usize,
            EngineEvent::note_on(id, note, 0.9),
        ));
        events.push((
            ((start + dur) * sample_rate) as usize,
            EngineEvent::note_off(id, note),
        ));
    }
    events.sort_by_key(|(at, _)| *at);

    let mut pos = 0;
    while pos < total {
        let end = (pos + 512).min(total);
        let block: Vec<EngineEvent> = events
            .iter()
            .filter(|(at, _)| *at >= pos && *at < end)
            .map(|(_, e)| *e)
            .collect();
        host.process_block(&mut left[pos..end], &mut right[pos..end], &block);
        pos = end;
    }
    let peak = left.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let rms = (left.iter().map(|s| s * s).sum::<f32>() / total as f32).sqrt();
    Ok((
        left,
        right,
        RenderStats {
            peak,
            rms,
            frames: total,
        },
    ))
}
