//! Runtime Android genérico: instrumento + panel + hilos.
//!
//! Tres hilos de Java hablan con él: el de audio tira bloques con
//! [`AndroidRuntime::render`] (AudioTrack bloqueante, patrón de
//! rackai), el de UI manda toques y pide la display list, y el de
//! MIDI USB entrega bytes crudos. Parámetros y eventos viajan por
//! atómicos y el anillo SPSC compartido con standalone; el
//! instrumento solo lo toca el hilo de audio (Mutex sin contención)
//! y el controlador solo el de UI.

use super::encode::encode_display_list;
use crate::midi::parse_midi;
use crate::ring::EventRing;
use crate::{ExportableInstrument, HostEvent};
use sinter_kit_ui::yaml::load_panel;
use sinter_kit_ui::{PanelController, PanelEvent};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

/// Acción táctil que manda la Activity (MotionEvent simplificado).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchAction {
    Down,
    Move,
    Up,
}

pub struct AndroidRuntime<I: ExportableInstrument> {
    instrument: Mutex<I>,
    controller: Mutex<PanelController>,
    params: Vec<AtomicU32>,
    events: EventRing,
    meter_l: AtomicU32,
    meter_r: AtomicU32,
    sample_rate: f32,
    scratch: Mutex<Scratch>,
}

struct Scratch {
    left: Vec<f32>,
    right: Vec<f32>,
    silence: Vec<f32>,
    events: Vec<HostEvent>,
}

impl<I: ExportableInstrument> AndroidRuntime<I> {
    /// Crea instrumento y panel desde el YAML del proyecto.
    pub fn new(panel_yaml: &str, theme_yaml: &str, sample_rate: f32) -> Result<Self, String> {
        let theme_yaml = (!theme_yaml.trim().is_empty()).then_some(theme_yaml);
        let (panel, theme) = load_panel(panel_yaml, theme_yaml)?;
        let mut instrument = I::default();
        instrument.prepare(sample_rate, 4096);
        Ok(Self {
            instrument: Mutex::new(instrument),
            controller: Mutex::new(PanelController::new(panel, theme)),
            params: I::PARAMS
                .iter()
                .map(|d| AtomicU32::new(d.clamp(d.default).to_bits()))
                .collect(),
            events: EventRing::new(),
            meter_l: AtomicU32::new(0),
            meter_r: AtomicU32::new(0),
            sample_rate,
            scratch: Mutex::new(Scratch {
                left: vec![0.0; 4096],
                right: vec![0.0; 4096],
                silence: vec![0.0; 4096],
                events: Vec::with_capacity(256),
            }),
        })
    }

    /// Tamaño lógico del panel (la Activity hace letterbox).
    #[must_use]
    pub fn panel_size(&self) -> (f32, f32) {
        self.controller
            .lock()
            .map_or((0.0, 0.0), |c| c.panel.size())
    }

    /// Rellena `out` intercalado estéreo. Hilo de audio: sin
    /// asignar tras el primer bloque (scratch preasignado).
    pub fn render(&self, out: &mut [f32]) {
        let frames = (out.len() / 2).min(4096);
        let (Ok(mut instrument), Ok(mut scratch)) = (self.instrument.lock(), self.scratch.lock())
        else {
            out.fill(0.0);
            return;
        };
        for (index, descriptor) in I::PARAMS.iter().enumerate() {
            let value = f32::from_bits(self.params[index].load(Ordering::Relaxed));
            instrument.set_param(index, descriptor.clamp(value));
        }
        scratch.events.clear();
        self.events.drain_into(&mut scratch.events);
        let Scratch {
            left,
            right,
            silence,
            events,
        } = &mut *scratch;
        instrument.process(
            &silence[..frames],
            &silence[..frames],
            &mut left[..frames],
            &mut right[..frames],
            events,
            self.sample_rate,
        );
        let (mut sum_l, mut sum_r) = (0.0f32, 0.0f32);
        for frame in 0..frames {
            out[frame * 2] = left[frame];
            out[frame * 2 + 1] = right[frame];
            sum_l += left[frame] * left[frame];
            sum_r += right[frame] * right[frame];
        }
        out[frames * 2..].fill(0.0);
        let n = frames.max(1) as f32;
        self.meter_l
            .store((sum_l / n).sqrt().to_bits(), Ordering::Relaxed);
        self.meter_r
            .store((sum_r / n).sqrt().to_bits(), Ordering::Relaxed);
    }

    /// Toque en coordenadas de panel. Los eventos del gesto
    /// escriben parámetros por binding, como en standalone.
    pub fn pointer(&self, action: TouchAction, x: f32, y: f32, now_ms: u64) {
        let Ok(mut controller) = self.controller.lock() else {
            return;
        };
        let events = match action {
            TouchAction::Down => controller.pointer_down(x, y, now_ms),
            TouchAction::Move => controller.pointer_move(x, y, false),
            TouchAction::Up => controller.pointer_up(),
        };
        for event in events {
            self.apply_panel_event(&controller, &event);
        }
    }

    fn apply_panel_event(&self, controller: &PanelController, event: &PanelEvent) {
        let binding = controller
            .panel
            .rows
            .iter()
            .flatten()
            .find(|c| c.id == event.id)
            .and_then(|c| c.binding.as_deref());
        if let Some(binding) = binding {
            if let Some(index) = I::PARAMS.iter().position(|d| d.id == binding) {
                let d = &I::PARAMS[index];
                let value = d.min + event.value.clamp(0.0, 1.0) * (d.max - d.min);
                self.params[index].store(value.to_bits(), Ordering::Relaxed);
            }
        }
    }

    /// Bytes MIDI crudos de un puerto USB (pueden venir varios
    /// mensajes seguidos, sin running status: Android entrega
    /// mensajes completos).
    pub fn midi(&self, bytes: &[u8]) {
        let mut rest = bytes;
        while !rest.is_empty() {
            let status = rest[0];
            let len = match status & 0xf0 {
                0xc0 | 0xd0 => 2,
                0x80..=0xe0 => 3,
                _ => break,
            };
            if rest.len() < len {
                break;
            }
            if let Some(event) = parse_midi(&rest[..len], 0) {
                self.events.push(event);
            }
            rest = &rest[len..];
        }
    }

    /// Display list codificada si hay algo nuevo que pintar
    /// (gesto o agujas VU); `None` en reposo: cero frames.
    #[must_use]
    pub fn display(&self, dt: f32) -> Option<Vec<u8>> {
        let mut controller = self.controller.lock().ok()?;
        let rms_l = f32::from_bits(self.meter_l.load(Ordering::Relaxed));
        let rms_r = f32::from_bits(self.meter_r.load(Ordering::Relaxed));
        controller.tick_vu(dt, rms_l, rms_r);
        // Feedback del instrumento: playhead y LED resincronizados.
        if let Ok(instrument) = self.instrument.try_lock() {
            let bound: Vec<(String, String)> = controller
                .panel
                .rows
                .iter()
                .flatten()
                .filter_map(|c| c.binding.clone().map(|b| (c.id.clone(), b)))
                .collect();
            for (id, binding) in bound {
                if let Some((value, aux)) = instrument.panel_feedback(&binding) {
                    controller.set_feedback(&id, value, aux);
                }
            }
        }
        if !controller.is_dirty() {
            return None;
        }
        let bytes = encode_display_list(&controller.display_list());
        controller.mark_clean();
        Some(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HostParam, InstrumentMeta};

    #[derive(Default)]
    struct Dummy {
        level: f32,
        note: bool,
    }

    impl ExportableInstrument for Dummy {
        const META: InstrumentMeta = InstrumentMeta {
            name: "Dummy",
            vendor: "test",
            version: "0",
            url: "",
            email: "",
            clap_id: "test.dummy",
            vst3_id: *b"DummyTest1234567",
            description: "",
        };
        const PARAMS: &'static [HostParam] = &[HostParam::normalized("amp.level", "Level", 0.5)];

        fn process(
            &mut self,
            _il: &[f32],
            _ir: &[f32],
            ol: &mut [f32],
            or: &mut [f32],
            events: &[HostEvent],
            _sr: f32,
        ) {
            for event in events {
                match event {
                    HostEvent::NoteOn { .. } => self.note = true,
                    HostEvent::NoteOff { .. } => self.note = false,
                    _ => {}
                }
            }
            let value = if self.note { self.level } else { 0.0 };
            ol.fill(value);
            or.fill(value);
        }

        fn set_param(&mut self, _index: usize, value: f32) {
            self.level = value;
        }

        fn get_param(&self, _index: usize) -> f32 {
            self.level
        }
    }

    const PANEL: &str = "schema: 1\ntitle: T\ntheme: classic\nrows:\n  - - id: level\n      kind: knob\n      model: chicken_head\n      label: LEVEL\n      bind: amp.level\n      value: 0.5\n";

    #[test]
    fn midi_toca_y_panel_pinta_una_vez() {
        let runtime = AndroidRuntime::<Dummy>::new(PANEL, "", 48_000.0).unwrap();
        assert!(runtime.panel_size().0 > 0.0);
        assert!(runtime.display(0.016).is_some());
        assert!(runtime.display(0.016).is_none());
        let mut out = vec![0.0f32; 256];
        runtime.render(&mut out);
        assert!(out.iter().all(|s| *s == 0.0));
        runtime.midi(&[0x90, 69, 100]);
        runtime.render(&mut out);
        assert!(out.iter().all(|s| (*s - 0.5).abs() < 1e-6));
        runtime.midi(&[0x80, 69, 0]);
        runtime.render(&mut out);
        assert!(out.iter().all(|s| *s == 0.0));
    }
}
