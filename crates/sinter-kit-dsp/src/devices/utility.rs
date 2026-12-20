//! Utility: ganancia/pan/ancho/fase/mono, mid-side con mono-bass
//! y panner binaural (ITD + ILD + sombra de cabeza).

use super::common::{db_to_gain, mix2, DelayLine, OnePole};

pub struct UtilState {
    lines: [DelayLine; 2],
    shadow_lp: [OnePole; 2],
    bass_lp: [OnePole; 2],
}
impl UtilState {
    pub fn new(sr: f32) -> Self {
        Self {
            lines: [DelayLine::new(0.002, sr), DelayLine::new(0.002, sr)],
            shadow_lp: [OnePole::default(); 2],
            bass_lp: [OnePole::default(); 2],
        }
    }
}

pub fn process(id: &str, s: &mut UtilState, v: &[f32], input: (f32, f32), sr: f32) -> (f32, f32) {
    match id {
        "utility" => {
            let g = db_to_gain(v[0]) * if v[3] > 0.5 { -1.0 } else { 1.0 };
            let mid = (input.0 + input.1) * 0.5;
            let side = (input.0 - input.1) * 0.5 * v[2];
            let (mut l, mut r) = (mid + side, mid - side);
            if v[4] > 0.5 {
                l = mid;
                r = mid;
            }
            let angle = (v[1].clamp(-1.0, 1.0) + 1.0) * core::f32::consts::FRAC_PI_4;
            (
                l * g * libm::cosf(angle) * 1.414,
                r * g * libm::sinf(angle) * 1.414,
            )
        }
        "mid_side" => {
            let mid = (input.0 + input.1) * 0.5 * db_to_gain(v[0]);
            let mut side = (input.0 - input.1) * 0.5 * db_to_gain(v[1]) * v[3];
            // Mono-bass: quita del side lo que esté bajo el corte.
            let side_low = s.bass_lp[0].lowpass(side, v[2], sr);
            side -= side_low;
            let _ = s.bass_lp[1].lowpass(0.0, v[2], sr);
            (mid + side, mid - side)
        }
        _ => {
            // Binaural: ITD (≤0,7 ms), ILD y sombra paso-bajo del
            // oído lejano según el ángulo; distancia atenúa y oscurece.
            let mono = (input.0 + input.1) * 0.5;
            let angle = v[0].clamp(-90.0, 90.0) * core::f32::consts::PI / 180.0;
            let itd = libm::sinf(angle).abs() * 0.0007 * sr;
            let far_gain = 1.0 - 0.55 * libm::sinf(angle).abs();
            let dist_gain = 1.0 - v[1] * 0.6;
            let shadow_hz = 12000.0 - v[1] * 8000.0;
            s.lines[0].write(mono);
            s.lines[1].write(mono);
            let (near, far) = if angle >= 0.0 {
                (1usize, 0usize)
            } else {
                (0, 1)
            };
            let mut out = [0.0f32; 2];
            out[near] = s.lines[near].read(0.0) * dist_gain;
            let delayed = s.lines[far].read(itd);
            out[far] =
                s.shadow_lp[far].lowpass(delayed, shadow_hz * 0.5, sr) * far_gain * dist_gain;
            mix2(input, (out[0], out[1]), v[2])
        }
    }
}

/// Imagen estéreo normalizada: ganancia L (x<0,5) y R (x≥0,5).
pub fn plot_y(id: &str, v: &[f32], x: f32) -> f32 {
    let (l, r) = match id {
        "utility" => {
            let angle = (v[1].clamp(-1.0, 1.0) + 1.0) * core::f32::consts::FRAC_PI_4;
            (libm::cosf(angle), libm::sinf(angle))
        }
        "mid_side" => (0.5 + v[3] * 0.25, 0.5 + v[3] * 0.25),
        _ => {
            let a = libm::sinf(v[0] * core::f32::consts::PI / 180.0);
            (0.75 - a * 0.35, 0.75 + a * 0.35)
        }
    };
    if x < 0.5 {
        l
    } else {
        r
    }
}
