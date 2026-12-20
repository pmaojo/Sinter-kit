//! Tono: EQ paramétrico/de canal/gráfico/tilt (biquads RBJ en
//! cascada), exciter, bass enhancer y filtro ZDF existente.

use super::common::{db_to_gain, mix2, Biquad, BiquadKind, OnePole};
use crate::ZdfSvf;

pub struct ToneState {
    bands: [[Biquad; 10]; 2],
    n_bands: usize,
    cached: [f32; 12],
    cached_id: &'static str,
    svf: [ZdfSvf; 2],
    aux: [Biquad; 2],
    sub_lp: [OnePole; 2],
    sub_state: [f32; 2],
}
impl ToneState {
    pub fn new(_sr: f32) -> Self {
        Self {
            bands: [[Biquad::default(); 10]; 2],
            n_bands: 0,
            cached: [f32::NAN; 12],
            cached_id: "",
            svf: [ZdfSvf::new(), ZdfSvf::new()],
            aux: [Biquad::default(); 2],
            sub_lp: [OnePole::default(); 2],
            sub_state: [0.0; 2],
        }
    }
}

/// Bandas (tipo, freq, Q, ganancia) que declara cada EQ.
fn band_specs(id: &str, v: &[f32]) -> ([(BiquadKind, f32, f32, f32); 10], usize) {
    use BiquadKind::{HighPass, HighShelf, LowShelf, Peak};
    let mut out = [(Peak, 1000.0, 1.0, 0.0); 10];
    let n = match id {
        "equalizer" => {
            out[0] = (HighPass, v[0], 0.707, 0.0);
            out[1] = (LowShelf, 150.0, 0.8, v[1]);
            out[2] = (Peak, v[2], v[4], v[3]);
            out[3] = (HighShelf, 8000.0, 0.8, v[5]);
            4
        }
        "channel_eq" => {
            out[0] = (LowShelf, 100.0, 0.8, v[0]);
            out[1] = (Peak, v[1], 1.0, v[2]);
            out[2] = (HighShelf, 8000.0, 0.8, v[3]);
            3
        }
        "graphic_eq" => {
            let freqs = [
                31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
            ];
            for (i, f) in freqs.iter().enumerate() {
                out[i] = (Peak, *f, 1.4, v[i]);
            }
            10
        }
        _ => {
            // tilt_eq: shelves opuestos alrededor del pivote.
            out[0] = (LowShelf, v[1], 0.7, -v[0] / 2.0);
            out[1] = (HighShelf, v[1], 0.7, v[0] / 2.0);
            2
        }
    };
    (out, n)
}

fn refresh(s: &mut ToneState, id: &'static str, v: &[f32], sr: f32) {
    if s.cached_id == id && s.cached[..v.len().min(12)] == v[..v.len().min(12)] {
        return;
    }
    s.cached_id = id;
    s.cached[..v.len().min(12)].copy_from_slice(&v[..v.len().min(12)]);
    let (specs, n) = band_specs(id, v);
    s.n_bands = n;
    for bands in &mut s.bands {
        for (i, &(kind, freq, q, gain)) in specs.iter().take(n).enumerate() {
            bands[i].set(kind, freq, q, gain, sr);
        }
    }
}

pub fn process(id: &str, s: &mut ToneState, v: &[f32], input: (f32, f32), sr: f32) -> (f32, f32) {
    match id {
        "equalizer" | "channel_eq" | "graphic_eq" | "tilt_eq" => {
            refresh(s, leak_id(id), v, sr);
            let mut out = input;
            for i in 0..s.n_bands {
                out = (s.bands[0][i].process(out.0), s.bands[1][i].process(out.1));
            }
            let gain = match id {
                "equalizer" => db_to_gain(v[6]),
                "tilt_eq" => db_to_gain(v[2]),
                _ => 1.0,
            };
            (out.0 * gain, out.1 * gain)
        }
        "exciter" => {
            // Armónicos: paso-alto → saturación asimétrica → mezcla.
            if s.cached[0] != v[0] {
                s.cached[0] = v[0];
                for b in &mut s.aux {
                    b.set(BiquadKind::HighPass, v[0], 0.707, 0.0, sr);
                }
            }
            let drive = 1.0 + v[1] * 9.0;
            let harm = (
                crate::fast_tanh(s.aux[0].process(input.0) * drive),
                crate::fast_tanh(s.aux[1].process(input.1) * drive),
            );
            mix2(
                input,
                (input.0 + harm.0 * 0.5, input.1 + harm.1 * 0.5),
                v[2],
            )
        }
        "bass_enhancer" => {
            // Subarmónico: rectifica la banda grave y lo suaviza
            // (genera energía una octava por debajo, aproximación).
            let mut wet = (0.0, 0.0);
            for ch in 0..2 {
                let x = if ch == 0 { input.0 } else { input.1 };
                let low = s.sub_lp[ch].lowpass(x, v[0] * 2.0, sr);
                let rect = low.abs() - 0.3;
                s.sub_state[ch] += (rect - s.sub_state[ch]) * (v[0] * 2.0 / sr).min(0.5);
                let sub = crate::fast_tanh(s.sub_state[ch] * (1.0 + v[2] * 4.0)) * v[1];
                if ch == 0 {
                    wet.0 = input.0 + sub;
                } else {
                    wet.1 = input.1 + sub;
                }
            }
            mix2(input, wet, v[3])
        }
        _ => {
            // filter: ZDF SVF existente, modo LP/BP/HP/notch.
            let q = 0.5 + v[1] * v[1] * 12.0;
            let mut out = (0.0, 0.0);
            for (ch, svf) in s.svf.iter_mut().enumerate() {
                svf.set_params(v[0], q, sr);
                let (lp, bp, hp, notch) = svf.process(if ch == 0 { input.0 } else { input.1 });
                let y = match v[2].round() as i32 {
                    1 => bp * 2.0,
                    2 => hp,
                    3 => notch,
                    _ => lp,
                };
                if ch == 0 {
                    out.0 = y;
                } else {
                    out.1 = y;
                }
            }
            mix2(input, out, v[3])
        }
    }
}

/// Los ids vienen de la tabla estática; se internan por comparación.
fn leak_id(id: &str) -> &'static str {
    match id {
        "equalizer" => "equalizer",
        "channel_eq" => "channel_eq",
        "graphic_eq" => "graphic_eq",
        _ => "tilt_eq",
    }
}

/// Respuesta en magnitud normalizada (±18 dB → 0..=1), eje log.
pub fn plot_y(id: &str, v: &[f32], x: f32, sr: f32) -> f32 {
    let freq = 20.0 * 1000f32.powf(x);
    let db = match id {
        "equalizer" | "channel_eq" | "graphic_eq" | "tilt_eq" => {
            let (specs, n) = band_specs(id, v);
            let mut total = 0.0;
            for &(kind, f, q, gain) in specs.iter().take(n) {
                let mut b = Biquad::default();
                b.set(kind, f, q, gain, sr);
                total += b.response_db(freq, sr);
            }
            total
        }
        "exciter" => {
            let above = (freq / v[0]).log2().clamp(0.0, 2.0);
            above * v[1] * v[2] * 6.0
        }
        "bass_enhancer" => {
            let below = (v[0] / freq).log2().clamp(0.0, 2.0);
            below * v[1] * v[3] * 5.0
        }
        _ => {
            // filter: pendiente 12 dB/oct desde el corte según modo.
            let d = (freq / v[0]).log2();
            let slope = match v[2].round() as i32 {
                1 => -12.0 * d.abs(),
                2 => (12.0 * d).min(0.0),
                3 => -18.0 * (-d * d * 2.0).exp(),
                _ => (-12.0 * d).min(0.0),
            };
            slope + v[1] * 8.0 * (-d * d * 4.0).exp()
        }
    };
    0.5 + db / 36.0
}
