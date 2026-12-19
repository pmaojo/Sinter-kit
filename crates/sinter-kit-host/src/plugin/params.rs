//! Parámetros dinámicos del adaptador plugin.

use crate::HostParam;
use nice_plug::prelude::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Parámetros dinámicos: un `FloatParam` por descriptor, en orden.
///
/// Las direcciones son estables porque viven en un `Box<[FloatParam]>`
/// dentro del `Arc<dyn Params>` que el wrapper retiene; es el
/// contrato de seguridad del trait `Params` de nice-plug.
pub(super) struct DynamicParams {
    params: Box<[FloatParam]>,
    ids: Box<[&'static str]>,
    /// Estado extra del instrumento, compartido con el adaptador.
    state: Arc<Mutex<Vec<u8>>>,
}

impl DynamicParams {
    pub(super) fn new(descriptors: &'static [HostParam], state: Arc<Mutex<Vec<u8>>>) -> Self {
        let params = descriptors
            .iter()
            .map(|d| {
                let range = if d.logarithmic && d.min > 0.0 {
                    // Skew que aproxima escala logarítmica en el host.
                    let decades = (d.max / d.min).log10().max(0.1);
                    FloatRange::Skewed {
                        min: d.min,
                        max: d.max,
                        factor: FloatRange::skew_factor(-decades),
                    }
                } else {
                    FloatRange::Linear {
                        min: d.min,
                        max: d.max,
                    }
                };
                FloatParam::new(d.name, d.clamp(d.default), range).with_unit(d.unit)
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Self {
            params,
            ids: descriptors.iter().map(|d| d.id).collect(),
            state,
        }
    }

    pub(super) fn value(&self, index: usize) -> f32 {
        self.params[index].value()
    }

    /// Parámetro por índice, para `ParamSetter` del editor.
    pub(super) fn param(&self, index: usize) -> &FloatParam {
        &self.params[index]
    }
}

// SAFETY: los ParamPtr apuntan a `self.params`, cuyo Box no se mueve
// ni se redimensiona tras construirse, y el objeto vive en el Arc que
// el wrapper de nice-plug retiene mientras usa los punteros.
unsafe impl Params for DynamicParams {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        self.ids
            .iter()
            .zip(self.params.iter())
            .map(|(id, param)| (id.to_string(), param.as_ptr(), String::new()))
            .collect()
    }

    fn serialize_fields(&self) -> BTreeMap<String, String> {
        let state = self.state.lock().map(|s| s.clone()).unwrap_or_default();
        if state.is_empty() {
            BTreeMap::new()
        } else {
            BTreeMap::from([("sinter_state".to_string(), hex_encode(&state))])
        }
    }

    fn deserialize_fields(&self, serialized: &BTreeMap<String, String>) {
        if let Some(hex) = serialized.get("sinter_state") {
            if let (Some(bytes), Ok(mut state)) = (hex_decode(hex), self.state.lock()) {
                *state = bytes;
            }
        }
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn hex_decode(hex: &str) -> Option<Vec<u8>> {
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok())
        .collect()
}
