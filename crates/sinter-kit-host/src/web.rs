//! Web/WASM: el instrumento como objeto JS procesable desde
//! AudioWorklet/ScriptProcessor y el panel Canvas2D del SDK.
//!
//! El shim que genera la CLI invoca
//! `sinter_kit_host::export_web_instrument!(Instrument);` y la CLI
//! corre wasm-bindgen sobre el cdylib resultante.

pub use sinter_kit_web::SinterPanelWeb;
pub use wasm_bindgen;

/// Genera `WebInstrument` (wasm-bindgen) sobre un instrumento.
///
/// API JS: `new WebInstrument(sampleRate)`, `note_on(note, vel)`,
/// `note_off(note)`, `set_param(index, value)`,
/// `process(inputL, inputR, outputL, outputR)` con Float32Array.
#[macro_export]
macro_rules! export_web_instrument {
    ($instrument:ty) => {
        #[cfg_attr(
            target_arch = "wasm32",
            $crate::web::wasm_bindgen::prelude::wasm_bindgen
        )]
        pub struct WebInstrument {
            inner: $instrument,
            sample_rate: f32,
            events: Vec<$crate::HostEvent>,
        }

        #[cfg_attr(
            target_arch = "wasm32",
            $crate::web::wasm_bindgen::prelude::wasm_bindgen
        )]
        impl WebInstrument {
            #[wasm_bindgen(constructor)]
            pub fn new(sample_rate: f32) -> WebInstrument {
                let mut inner = <$instrument>::default();
                $crate::ExportableInstrument::prepare(&mut inner, sample_rate, 4096);
                WebInstrument {
                    inner,
                    sample_rate,
                    events: Vec::new(),
                }
            }

            pub fn note_on(&mut self, note: u8, velocity: f32) {
                self.events.push($crate::HostEvent::NoteOn {
                    timing: 0,
                    channel: 0,
                    note,
                    velocity,
                });
            }

            pub fn note_off(&mut self, note: u8) {
                self.events.push($crate::HostEvent::NoteOff {
                    timing: 0,
                    channel: 0,
                    note,
                    velocity: 0.0,
                });
            }

            pub fn set_param(&mut self, index: usize, value: f32) {
                $crate::ExportableInstrument::set_param(&mut self.inner, index, value);
            }

            pub fn process(
                &mut self,
                input_l: &[f32],
                input_r: &[f32],
                output_l: &mut [f32],
                output_r: &mut [f32],
            ) {
                let events = std::mem::take(&mut self.events);
                $crate::ExportableInstrument::process(
                    &mut self.inner,
                    input_l,
                    input_r,
                    output_l,
                    output_r,
                    &events,
                    self.sample_rate,
                );
            }
        }
    };
}
