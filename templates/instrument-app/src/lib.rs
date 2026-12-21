//! Plantilla de instrumento Sinter Kit sobre `SinterApp`.
//!
//! Piezas: [`synth::MonoSynth`] (contrato `SynthEngine`), panel declarado
//! en `panel.yaml`/`theme.yaml`, ensamblado mediante [`build_app`] con
//! `sinter-kit-app` y render offline verificable sin GPU ni tarjeta de
//! sonido. El binario escribe `render.wav` y `panel.svg`.

pub mod export;
pub mod synth;

/// Tipo exportable que busca la CLI `sinter-kit`.
pub type Instrument = export::TemplateInstrument;
pub mod wav;

use sinter_kit_app::{
    AppBuilder, AppCommand, AppError, AudioEngineProvider, MidiProvider, PersistenceProvider,
    SinterApp, UiBindingProvider,
};
use sinter_kit_ui::yaml::load_panel;
use sinter_kit_ui::{draw_panel, Panel, Theme};

/// Panel y tema de la plantilla, embebidos para que el binario sea autónomo.
pub const PANEL_YAML: &str = include_str!("../panel.yaml");
pub const THEME_YAML: &str = include_str!("../theme.yaml");

/// Carga el panel declarado y su tema.
pub fn load_template_panel() -> Result<(Panel, Theme), String> {
    load_panel(PANEL_YAML, Some(THEME_YAML))
}

/// Ensambla el instrumento sobre el App Kernel (`SinterApp`), enlazando
/// automáticamente los controles de `panel.yaml` y registrando el sinte.
pub fn build_app(sample_rate: f32) -> Result<SinterApp, AppError> {
    let (panel, _theme) = load_template_panel().map_err(AppError::Config)?;
    let mut synth = synth::MonoSynth::new(synth::Params::default());
    for comp in panel.rows.iter().flatten() {
        if let Some(binding) = &comp.binding {
            synth.set_binding(binding, comp.value);
        }
    }
    AppBuilder::new("instrument-app")
        .with(
            AudioEngineProvider::new()
                .sample_rate(sample_rate)
                .max_block_size(512),
        )
        .with(MidiProvider::default().with_learn())
        .with(PersistenceProvider::versioned(1))
        .with(UiBindingProvider::from_yaml(
            PANEL_YAML,
            Some(THEME_YAML.into()),
        ))
        .register_device("mono", Box::new(synth))
        .build()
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

/// Renderiza una frase corta (La menor) a través de [`build_app`].
///
/// Devuelve los canales y sus estadísticas: es la prueba de que la
/// plantilla suena sin necesitar hardware.
pub fn render_phrase(sample_rate: f32) -> Result<(Vec<f32>, Vec<f32>, RenderStats), String> {
    let mut app = build_app(sample_rate).map_err(|e| e.to_string())?;

    // (nota, inicio en segundos, duración) — frase determinista.
    let notes = [
        (57u8, 0.0f32, 0.45f32),
        (60, 0.5, 0.45),
        (64, 1.0, 0.45),
        (69, 1.5, 0.9),
    ];
    let total = (2.6 * sample_rate) as usize;
    let (mut left, mut right) = (vec![0.0f32; total], vec![0.0f32; total]);
    let mut schedule: Vec<(usize, AppCommand)> = Vec::new();
    for (note, start, dur) in notes {
        schedule.push((
            (start * sample_rate) as usize,
            AppCommand::NoteOn {
                device: "mono".into(),
                note,
                velocity: 0.9,
            },
        ));
        schedule.push((
            ((start + dur) * sample_rate) as usize,
            AppCommand::NoteOff {
                device: "mono".into(),
                note,
            },
        ));
    }
    schedule.sort_by_key(|(at, _)| *at);

    let mut pos = 0;
    while pos < total {
        let end = (pos + 512).min(total);
        for (at, cmd) in &schedule {
            if *at >= pos && *at < end {
                app.dispatch(cmd.clone()).map_err(|e| e.to_string())?;
            }
        }
        app.process_block(&mut left[pos..end], &mut right[pos..end]);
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
