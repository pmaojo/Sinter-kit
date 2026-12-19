//! Standalone: cpal (audio), midir (MIDI) y ventana winit+wgpu con
//! el panel del instrumento. El instrumento vive en el callback de
//! audio; UI y MIDI le hablan por atómicos y un anillo SPSC sin
//! bloqueos. Nada asigna ni bloquea en el callback.

mod ring;
mod window;

use crate::midi::parse_midi;
use crate::{ExportableInstrument, HostEvent};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use ring::EventRing;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

/// Estado compartido UI/MIDI → audio, todo atómico.
pub(crate) struct Shared {
    pub params: Vec<AtomicU32>,
    pub events: EventRing,
    /// RMS L/R en bits de f32, para el VU del panel.
    pub meter_l: AtomicU32,
    pub meter_r: AtomicU32,
}

impl Shared {
    fn new<I: ExportableInstrument>() -> Arc<Self> {
        Arc::new(Self {
            params: I::PARAMS
                .iter()
                .map(|d| AtomicU32::new(d.clamp(d.default).to_bits()))
                .collect(),
            events: EventRing::new(),
            meter_l: AtomicU32::new(0),
            meter_r: AtomicU32::new(0),
        })
    }

    pub fn set_param(&self, index: usize, value: f32) {
        if let Some(slot) = self.params.get(index) {
            slot.store(value.to_bits(), Ordering::Relaxed);
        }
    }

    pub fn push_event(&self, event: HostEvent) {
        self.events.push(event);
    }
}

/// Arranca el standalone: audio + MIDI (primer puerto si hay) +
/// ventana con el panel. Bloquea hasta cerrar la ventana.
///
/// Con `--offline-check` no abre hardware: renderiza una nota y
/// devuelve pico/RMS impresos (verificación en máquinas sin audio).
pub fn run_standalone<I: ExportableInstrument>(
    panel_yaml: &str,
    theme_yaml: &str,
) -> Result<(), String> {
    if std::env::args().any(|a| a == "--offline-check") {
        let (peak, rms) = crate::render_check::<I>(48_000.0);
        println!(
            "offline-check {}: pico {peak:.3} RMS {rms:.3}",
            I::META.name
        );
        return if peak > 0.01 {
            Ok(())
        } else {
            Err("el instrumento no suena en el render offline".to_string())
        };
    }
    let shared = Shared::new::<I>();
    let _midi = connect_midi::<I>(Arc::clone(&shared));
    let _stream = start_audio::<I>(Arc::clone(&shared))?;
    window::run::<I>(panel_yaml, theme_yaml, shared)
}

fn connect_midi<I: ExportableInstrument>(
    shared: Arc<Shared>,
) -> Option<midir::MidiInputConnection<()>> {
    let input = midir::MidiInput::new(I::META.name).ok()?;
    let port = input.ports().into_iter().next()?;
    let name = input.port_name(&port).unwrap_or_default();
    let connection = input
        .connect(
            &port,
            "sinter-kit-in",
            move |_stamp, bytes, _| {
                if let Some(event) = parse_midi(bytes, 0) {
                    shared.push_event(event);
                }
            },
            (),
        )
        .ok()?;
    eprintln!("MIDI conectado: {name}");
    Some(connection)
}

fn start_audio<I: ExportableInstrument>(shared: Arc<Shared>) -> Result<cpal::Stream, String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or("sin dispositivo de salida de audio")?;
    let config = device
        .default_output_config()
        .map_err(|e| format!("configuración de audio: {e}"))?;
    let sample_rate = config.sample_rate() as f32;
    let channels = config.channels() as usize;
    let mut instrument = I::default();
    instrument.prepare(sample_rate, 4096);
    let mut events: Vec<HostEvent> = Vec::with_capacity(256);
    let (mut left, mut right) = (vec![0.0f32; 4096], vec![0.0f32; 4096]);
    let silence = vec![0.0f32; 4096];
    let stream = device
        .build_output_stream(
            config.into(),
            move |data: &mut [f32], _info: &cpal::OutputCallbackInfo| {
                let frames = (data.len() / channels.max(1)).min(4096);
                for (index, descriptor) in I::PARAMS.iter().enumerate() {
                    let value = f32::from_bits(shared.params[index].load(Ordering::Relaxed));
                    instrument.set_param(index, descriptor.clamp(value));
                }
                events.clear();
                shared.events.drain_into(&mut events);
                instrument.process(
                    &silence[..frames],
                    &silence[..frames],
                    &mut left[..frames],
                    &mut right[..frames],
                    &events,
                    sample_rate,
                );
                let (mut sum_l, mut sum_r) = (0.0f32, 0.0f32);
                for (frame, chunk) in data.chunks_mut(channels.max(1)).enumerate() {
                    if frame >= frames {
                        chunk.fill(0.0);
                        continue;
                    }
                    sum_l += left[frame] * left[frame];
                    sum_r += right[frame] * right[frame];
                    for (channel, sample) in chunk.iter_mut().enumerate() {
                        *sample = if channel % 2 == 0 {
                            left[frame]
                        } else {
                            right[frame]
                        };
                    }
                }
                let n = frames.max(1) as f32;
                shared
                    .meter_l
                    .store((sum_l / n).sqrt().to_bits(), Ordering::Relaxed);
                shared
                    .meter_r
                    .store((sum_r / n).sqrt().to_bits(), Ordering::Relaxed);
            },
            |error| eprintln!("error de audio: {error}"),
            None,
        )
        .map_err(|e| format!("abrir stream de audio: {e}"))?;
    stream.play().map_err(|e| format!("arrancar audio: {e}"))?;
    eprintln!(
        "audio: {} Hz, {channels} canales (cpal)",
        sample_rate as u32
    );
    Ok(stream)
}
