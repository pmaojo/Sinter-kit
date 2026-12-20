//! Dinámica: compresor (bloque existente), multibanda, limitador,
//! puerta, expansor, ducker, compander, unlimiter, de-esser y
//! transient shaper. Envolventes de pico enlazadas en estéreo.

use super::common::{db_to_gain, gain_to_db, mix2, smooth_gain, Biquad, BiquadKind, PeakEnv};
use crate::Compressor;

pub struct DynState {
    comp: Compressor,
    env: PeakEnv,
    env_fast: PeakEnv,
    env_slow: PeakEnv,
    gain: f32,
    hold_left: f32,
    band_env: [PeakEnv; 3],
    xover_lp: [[Biquad; 2]; 2],
    xover_hp: [[Biquad; 2]; 2],
    deess_bp: [Biquad; 2],
    cached: [f32; 4],
}
impl DynState {
    pub fn new(_sr: f32) -> Self {
        Self {
            comp: Compressor::new(),
            env: PeakEnv::default(),
            env_fast: PeakEnv::default(),
            env_slow: PeakEnv::default(),
            gain: 1.0,
            hold_left: 0.0,
            band_env: [PeakEnv::default(); 3],
            xover_lp: [[Biquad::default(); 2]; 2],
            xover_hp: [[Biquad::default(); 2]; 2],
            deess_bp: [Biquad::default(); 2],
            cached: [f32::NAN; 4],
        }
    }
}

/// Ganancia de reducción (dB, ≤0) de un compresor ideal.
fn comp_gr_db(level_db: f32, threshold: f32, ratio: f32) -> f32 {
    -(level_db - threshold).max(0.0) * (1.0 - 1.0 / ratio.max(1.0))
}

pub fn process(
    id: &str,
    s: &mut DynState,
    v: &[f32],
    input: (f32, f32),
    sidechain: Option<(f32, f32)>,
    sr: f32,
) -> (f32, f32) {
    let peak = input.0.abs().max(input.1.abs());
    match id {
        "compressor" => {
            s.comp.threshold_db = v[0];
            s.comp.ratio = v[1];
            s.comp.attack_s = v[2] * 0.001;
            s.comp.release_s = v[3] * 0.001;
            s.comp.makeup_db = v[4];
            mix2(input, s.comp.process(input, sr), v[5])
        }
        "limiter" => {
            // Ataque casi instantáneo + techo duro de seguridad.
            let driven = (input.0 * db_to_gain(v[0]), input.1 * db_to_gain(v[0]));
            let env = s.env.process(peak * db_to_gain(v[0]), 0.05, v[2], sr);
            let over = gain_to_db(env) - v[1];
            let g = db_to_gain((-over).min(0.0));
            let ceil = db_to_gain(v[1]);
            (
                (driven.0 * g).clamp(-ceil, ceil),
                (driven.1 * g).clamp(-ceil, ceil),
            )
        }
        "gate" => {
            let env = s.env.process(peak, v[2], v[4], sr);
            let open = gain_to_db(env) >= v[0];
            if open {
                s.hold_left = v[3] * 0.001 * sr;
            } else if s.hold_left > 0.0 {
                s.hold_left -= 1.0;
            }
            let target = if open || s.hold_left > 0.0 {
                1.0
            } else {
                db_to_gain(-v[1])
            };
            let g = smooth_gain(&mut s.gain, target, sr);
            (input.0 * g, input.1 * g)
        }
        "expander" => {
            let env = s.env.process(peak, v[2], v[3], sr);
            let below = (v[0] - gain_to_db(env)).max(0.0);
            let gr = -(below * (v[1].max(1.0) - 1.0)).min(v[4]);
            let g = smooth_gain(&mut s.gain, db_to_gain(gr), sr);
            (input.0 * g, input.1 * g)
        }
        "ducker" => {
            let sc = sidechain.unwrap_or(input);
            let env = s.env.process(sc.0.abs().max(sc.1.abs()), v[2], v[3], sr);
            let over = ((gain_to_db(env) - v[0]) / 12.0).clamp(0.0, 1.0);
            let g = smooth_gain(&mut s.gain, db_to_gain(-v[1] * over), sr);
            (input.0 * g, input.1 * g)
        }
        "compander" => {
            let env = s.env.process(peak, v[2], v[3], sr);
            let level = gain_to_db(env);
            // Comprime sobre el umbral y expande bajo él (recíproco).
            let gr = if level > v[0] {
                comp_gr_db(level, v[0], v[1])
            } else {
                -((v[0] - level) * (1.0 - 1.0 / v[1].max(1.0)))
            };
            let g = smooth_gain(&mut s.gain, db_to_gain(gr + v[4]), sr);
            mix2(input, (input.0 * g, input.1 * g), v[5])
        }
        "unlimiter" => {
            // Expansión hacia arriba sobre el umbral, con techo suave.
            let env = s.env.process(peak, v[2], v[3], sr);
            let over = ((gain_to_db(env) - v[0]) / 12.0).clamp(0.0, 1.0);
            let g = smooth_gain(&mut s.gain, db_to_gain(v[1] * over), sr);
            let ceil = db_to_gain(v[4]);
            let soft = |x: f32| ceil * crate::fast_tanh(x * g / ceil);
            (soft(input.0), soft(input.1))
        }
        "deesser" => deesser(s, v, input, sr),
        "transient_shaper" => {
            let fast = s.env_fast.process(peak, 0.5, 30.0, sr);
            let slow = s.env_slow.process(peak, 30.0, 200.0, sr);
            let sens = 0.2 + v[2] * 1.6;
            let attack_amt = ((fast - slow) * sens).clamp(0.0, 1.0);
            let sustain_amt = (slow * sens).clamp(0.0, 1.0);
            let gr = v[0] * attack_amt + v[1] * sustain_amt * (1.0 - attack_amt);
            let g = smooth_gain(&mut s.gain, db_to_gain(gr), sr);
            mix2(input, (input.0 * g, input.1 * g), v[3])
        }
        _ => multiband(s, v, input, sr),
    }
}

fn deesser(s: &mut DynState, v: &[f32], input: (f32, f32), sr: f32) -> (f32, f32) {
    if s.cached[0] != v[0] || s.cached[1] != v[3] {
        s.cached[0] = v[0];
        s.cached[1] = v[3];
        for bp in &mut s.deess_bp {
            bp.set(BiquadKind::BandPass, v[0], v[3], 0.0, sr);
        }
    }
    let band = (
        s.deess_bp[0].process(input.0),
        s.deess_bp[1].process(input.1),
    );
    let env = s.env.process(band.0.abs().max(band.1.abs()), 1.0, 60.0, sr);
    let over = ((gain_to_db(env) - v[1]) / 12.0).clamp(0.0, 1.0);
    // Resta la banda sibilante escalada: solo baja donde hay siseo.
    let cut = 1.0 - db_to_gain(-v[2] * over);
    (input.0 - band.0 * cut * 2.0, input.1 - band.1 * cut * 2.0)
}

fn multiband(s: &mut DynState, v: &[f32], input: (f32, f32), sr: f32) -> (f32, f32) {
    if s.cached[2] != v[0] || s.cached[3] != v[1] {
        s.cached[2] = v[0];
        s.cached[3] = v[1];
        for ch in 0..2 {
            // Linkwitz-Riley aproximado: dos Butterworth en cascada.
            for stage in 0..2 {
                s.xover_lp[ch][stage].set(BiquadKind::LowPass, v[0], 0.707, 0.0, sr);
                s.xover_hp[ch][stage].set(BiquadKind::HighPass, v[1], 0.707, 0.0, sr);
            }
        }
    }
    let mut bands = [(0.0f32, 0.0f32); 3];
    for ch in 0..2 {
        let x = if ch == 0 { input.0 } else { input.1 };
        let lp0 = s.xover_lp[ch][0].process(x);
        let low = s.xover_lp[ch][1].process(lp0);
        let hp0 = s.xover_hp[ch][0].process(x);
        let high = s.xover_hp[ch][1].process(hp0);
        let mid = x - low - high;
        if ch == 0 {
            bands = [(low, 0.0), (mid, 0.0), (high, 0.0)];
        } else {
            bands[0].1 = low;
            bands[1].1 = mid;
            bands[2].1 = high;
        }
    }
    let mut out = (0.0, 0.0);
    for (i, band) in bands.iter().enumerate() {
        let env = s.band_env[i].process(band.0.abs().max(band.1.abs()), v[4], v[5], sr);
        let g = db_to_gain(comp_gr_db(gain_to_db(env), v[2], v[3]) + v[6]);
        out.0 += band.0 * g;
        out.1 += band.1 * g;
    }
    mix2(input, out, v[7])
}

/// Curva de transferencia normalizada: x = entrada -60..0 dB,
/// y = salida -60..0 dB (de-esser: respuesta de la banda).
pub fn plot_y(id: &str, v: &[f32], x: f32) -> f32 {
    let level = -60.0 + x * 60.0;
    let out_db = match id {
        "compressor" | "multiband_compressor" => {
            let (thr, ratio, makeup) = if id == "compressor" {
                (v[0], v[1], v[4])
            } else {
                (v[2], v[3], v[6])
            };
            level + comp_gr_db(level, thr, ratio) + makeup
        }
        "limiter" => (level + v[0]).min(v[1]),
        "gate" => {
            if level >= v[0] {
                level
            } else {
                level - v[1]
            }
        }
        "expander" => level - ((v[0] - level).max(0.0) * (v[1] - 1.0)).min(v[4]),
        "ducker" => level - v[1] * ((level - v[0]) / 12.0).clamp(0.0, 1.0),
        "compander" => {
            if level > v[0] {
                level + comp_gr_db(level, v[0], v[1]) + v[4]
            } else {
                level - (v[0] - level) * (1.0 - 1.0 / v[1].max(1.0)) + v[4]
            }
        }
        "unlimiter" => (level + v[1] * ((level - v[0]) / 12.0).clamp(0.0, 1.0)).min(v[4]),
        "deesser" => {
            // Campana de la banda de detección en eje log 20 Hz..20 kHz.
            let freq = 20.0 * 1000f32.powf(x);
            let d = libm::log2f(freq / v[0]);
            -v[2] * libm::expf(-d * d * v[3]) / 2.0
        }
        _ => level + v[0] * x, // transient: ganancia de ataque creciente
    };
    if id == "deesser" {
        0.5 + out_db / 48.0
    } else {
        (out_db + 60.0) / 60.0
    }
}
