//! Herramientas de medida para tests de referencia y presupuestos de CPU: respuesta en
//! frecuencia de un filtro, espectro de un oscilador y tiempos de una envolvente. Solo para
//! tests y herramientas: asignan memoria libremente y no pertenecen al camino de audio.

use std::time::Instant;

/// Amplitud de pico de la componente de `freq` Hz en `signal` (Goertzel, con ventana de Hann
/// para que una frecuencia que no cae en un bin no se escurra a los vecinos).
#[must_use]
pub fn tone_amplitude(signal: &[f32], freq: f32, sample_rate: f32) -> f32 {
    let n = signal.len();
    if n < 2 {
        return 0.0;
    }
    let w = std::f64::consts::TAU * f64::from(freq) / f64::from(sample_rate);
    let (mut re, mut im, mut win_sum) = (0.0_f64, 0.0_f64, 0.0_f64);
    for (i, &x) in signal.iter().enumerate() {
        let hann = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / (n - 1) as f64).cos();
        let phase = w * i as f64;
        re += f64::from(x) * hann * phase.cos();
        im -= f64::from(x) * hann * phase.sin();
        win_sum += hann;
    }
    (2.0 * (re * re + im * im).sqrt() / win_sum) as f32
}

/// Convierte una razón de amplitudes a decibelios (suelo de -200 dB).
#[must_use]
pub fn to_db(ratio: f32) -> f32 {
    20.0 * ratio.max(1.0e-10).log10()
}

/// Ganancia en dB de un filtro (cualquier cierre muestra a muestra) a `freq` Hz: se excita con
/// un seno, se descarta el transitorio inicial y se mide la amplitud de salida.
pub fn filter_gain_db(mut process: impl FnMut(f32) -> f32, freq: f32, sample_rate: f32) -> f32 {
    let total = (sample_rate * 0.5) as usize;
    let settle = total / 2;
    let w = std::f64::consts::TAU * f64::from(freq) / f64::from(sample_rate);
    let out: Vec<f32> = (0..total)
        .map(|i| process((w * i as f64).sin() as f32))
        .skip(settle)
        .collect();
    to_db(tone_amplitude(&out, freq, sample_rate))
}

/// Pendiente en dB por octava entre dos frecuencias de la respuesta de un filtro. Negativa en
/// la banda de rechazo de un paso bajo.
pub fn filter_slope_db_per_octave(
    mut process: impl FnMut(f32) -> f32,
    low_hz: f32,
    high_hz: f32,
    sample_rate: f32,
    reset: impl Fn(),
) -> f32 {
    let a = filter_gain_db(&mut process, low_hz, sample_rate);
    reset();
    let b = filter_gain_db(&mut process, high_hz, sample_rate);
    (b - a) / (high_hz / low_hz).log2()
}

/// Niveles en dB (relativos al fundamental) de los primeros `count` armónicos de `f0` en una
/// señal periódica; el índice 0 es el fundamental (0 dB por definición).
#[must_use]
pub fn harmonic_levels_db(signal: &[f32], f0: f32, sample_rate: f32, count: usize) -> Vec<f32> {
    let fundamental = tone_amplitude(signal, f0, sample_rate).max(1.0e-10);
    (1..=count)
        .map(|h| {
            let f = f0 * h as f32;
            if f >= 0.5 * sample_rate {
                -200.0
            } else {
                to_db(tone_amplitude(signal, f, sample_rate) / fundamental)
            }
        })
        .collect()
}

/// Energía fuera de armónicos (aliasing y ruido) respecto de la total, en dB: resta de la
/// potencia total la de los armónicos de `f0` hasta Nyquist.
#[must_use]
pub fn inharmonic_ratio_db(signal: &[f32], f0: f32, sample_rate: f32) -> f32 {
    let total: f64 = signal
        .iter()
        .map(|&x| f64::from(x) * f64::from(x))
        .sum::<f64>()
        / signal.len().max(1) as f64;
    let mut harmonic = 0.0_f64;
    let mut h = 1;
    while f0 * h as f32 <= 0.5 * sample_rate {
        let a = f64::from(tone_amplitude(signal, f0 * h as f32, sample_rate));
        harmonic += a * a / 2.0;
        h += 1;
    }
    let rest = (total - harmonic).max(1.0e-20);
    10.0 * (rest / total.max(1.0e-20)).log10() as f32
}

/// Envolvente RMS de `signal` en ventanas de `window` muestras.
#[must_use]
pub fn rms_envelope(signal: &[f32], window: usize) -> Vec<f32> {
    signal
        .chunks(window.max(1))
        .map(|c| (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt())
        .collect()
}

/// Segundos que tarda la envolvente RMS en caer `db` dB por debajo de su pico, o `None` si no
/// llega a caer tanto dentro de la señal.
#[must_use]
pub fn time_to_decay_db(signal: &[f32], db: f32, sample_rate: f32) -> Option<f32> {
    let window = (sample_rate * 0.002) as usize;
    let env = rms_envelope(signal, window.max(1));
    let (peak_i, peak) = env
        .iter()
        .copied()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(&b.1))?;
    let threshold = peak * 10f32.powf(-db / 20.0);
    env[peak_i..]
        .iter()
        .position(|&v| v <= threshold)
        .map(|i| (peak_i + i) as f32 * window.max(1) as f32 / sample_rate)
}

/// Segundos desde el inicio hasta que la envolvente RMS alcanza el 90 % de su pico.
#[must_use]
pub fn attack_time_90(signal: &[f32], sample_rate: f32) -> Option<f32> {
    let window = ((sample_rate * 0.0005) as usize).max(1);
    let env = rms_envelope(signal, window);
    let peak = env.iter().copied().fold(0.0_f32, f32::max);
    env.iter()
        .position(|&v| v >= 0.9 * peak)
        .map(|i| i as f32 * window as f32 / sample_rate)
}

/// Resultado de [`bench_ns_per_sample`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BenchResult {
    /// Nanosegundos por muestra de audio (mejor de las repeticiones).
    pub ns_per_sample: f64,
    /// Fracción de un núcleo que ocupa tiempo real a `sample_rate` (1.0 = justo al límite).
    pub realtime_load: f64,
}

/// Mide el coste de un bloque de audio: ejecuta `render(block)` `reps` veces tras un
/// calentamiento y se queda con la mejor, para que el ruido del planificador no cuente.
pub fn bench_ns_per_sample(
    block: usize,
    reps: usize,
    sample_rate: f32,
    mut render: impl FnMut(usize),
) -> BenchResult {
    for _ in 0..4 {
        render(block);
    }
    let mut best = f64::MAX;
    for _ in 0..reps.max(1) {
        let t = Instant::now();
        render(block);
        best = best.min(t.elapsed().as_nanos() as f64 / block.max(1) as f64);
    }
    BenchResult {
        ns_per_sample: best,
        realtime_load: best * f64::from(sample_rate) / 1.0e9,
    }
}

/// Coste de un motor con `notes` sonando a la vez (notas MIDI distintas, sostenidas): renderiza
/// bloques de 256 muestras con la nota re-disparada al empezar cada repetición, para medir
/// siempre voces vivas. Sirve de presupuesto por instrumento en los tests.
pub fn engine_load<E: crate::SynthEngine>(
    engine: &mut E,
    notes: &[u8],
    sample_rate: f32,
) -> BenchResult {
    const BLOCK: usize = 256;
    engine.prepare(sample_rate, BLOCK);
    let (mut l, mut r) = (vec![0.0_f32; BLOCK], vec![0.0_f32; BLOCK]);
    bench_ns_per_sample(BLOCK, 20, sample_rate, |_| {
        for &n in notes {
            engine.note_on(n, 0.8);
        }
        l.fill(0.0);
        r.fill(0.0);
        engine.process_block(&mut l, &mut r, &[], sample_rate);
    })
}

/// Falla si el motor, con `notes` sonando, ocupa más de `max_load` de un núcleo en tiempo
/// real. Es una red de seguridad contra regresiones grandes, no un benchmark fino.
///
/// La carga se mide en tiempo de pared, y `cargo test` ejecuta las pruebas en paralelo: si otra
/// prueba roba CPU durante la medida, sale más alta de lo que cuesta el motor. Por eso se acepta
/// la mejor de hasta tres rondas separadas por una pausa: una carga ajena pasajera no tumba la
/// prueba, pero una regresión real (que sube todas las rondas) sí.
pub fn assert_cpu_budget<E: crate::SynthEngine>(engine: &mut E, notes: &[u8], max_load: f64) {
    let mut result = engine_load(engine, notes, 48_000.0);
    for _ in 0..2 {
        if result.realtime_load <= max_load {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(60));
        let again = engine_load(engine, notes, 48_000.0);
        if again.realtime_load < result.realtime_load {
            result = again;
        }
    }
    assert!(
        result.realtime_load <= max_load,
        "{}: {:.0} ns/muestra = {:.1} % de un núcleo con {} notas (presupuesto {:.0} %)",
        engine.name(),
        result.ns_per_sample,
        result.realtime_load * 100.0,
        notes.len(),
        max_load * 100.0
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goertzel_recovers_amplitude_and_rejects_other_tones() {
        let sr = 48_000.0;
        let sig: Vec<f32> = (0..48_000)
            .map(|i| 0.5 * (std::f32::consts::TAU * 1000.0 * i as f32 / sr).sin())
            .collect();
        assert!((tone_amplitude(&sig, 1000.0, sr) - 0.5).abs() < 0.01);
        assert!(tone_amplitude(&sig, 3000.0, sr) < 0.005);
    }

    #[test]
    fn one_pole_lowpass_matches_its_documented_curve() {
        let sr = 48_000.0_f32;
        let fc = 1000.0_f32;
        let a = 1.0 - (-std::f32::consts::TAU * fc / sr).exp();
        let mut y = 0.0;
        let g = filter_gain_db(
            |x| {
                y += a * (x - y);
                y
            },
            fc,
            sr,
        );
        assert!((g + 3.0).abs() < 0.5, "-3 dB en el corte, medido {g}");
    }

    #[test]
    fn square_wave_has_odd_harmonics_at_one_over_n() {
        let sr = 48_000.0;
        let f0 = 480.0;
        let sig: Vec<f32> = (0..48_000)
            .map(|i| {
                if (f0 * i as f32 / sr).fract() < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            })
            .collect();
        let h = harmonic_levels_db(&sig, f0, sr, 5);
        assert!(h[1] < -40.0 && h[3] < -40.0, "pares ausentes {h:?}");
        assert!((h[2] - to_db(1.0 / 3.0)).abs() < 1.0, "3.º a -9,5 dB {h:?}");
        assert!((h[4] - to_db(1.0 / 5.0)).abs() < 1.0, "5.º a -14 dB {h:?}");
    }

    #[test]
    fn exponential_decay_time_is_measured() {
        let sr = 48_000.0;
        // Decae 60 dB en 0,5 s.
        let sig: Vec<f32> = (0..48_000)
            .map(|i| {
                10f32.powf(-60.0 / 20.0 * (i as f32 / sr) / 0.5)
                    * if i % 2 == 0 { 1.0 } else { -1.0 }
            })
            .collect();
        let t = time_to_decay_db(&sig, 20.0, sr).expect("cae 20 dB");
        assert!((t - 0.1667).abs() < 0.01, "{t}");
        assert!(time_to_decay_db(&sig[..100], 60.0, sr).is_none());
        assert_eq!(attack_time_90(&sig, sr), Some(0.0));
    }

    #[test]
    fn bench_reports_a_finite_positive_cost() {
        let mut x = 0.0_f32;
        let r = bench_ns_per_sample(256, 3, 48_000.0, |n| {
            for i in 0..n {
                x += (i as f32).sin();
            }
            std::hint::black_box(x);
        });
        assert!(r.ns_per_sample > 0.0 && r.realtime_load.is_finite());
    }
}
