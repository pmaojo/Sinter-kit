//! Sinte completo solo con bloques del SDK: secuenciador euclídeo +
//! escala (lógica) → voz oscilador/ladder/VCA + envolvente (DSP/synth-api)
//! → chorus → delay → reverb → compresor. Render offline con pico/RMS.

use sinter_kit_dsp::{Chorus, Compressor, Delay, Reverb, SynthVoice, Wave};
use sinter_kit_logic::{euclidean, note_freq, Scale};
use sinter_kit_synth_api::{Envelope, EnvelopeParams};

fn main() {
    let sr = 48_000.0f32;
    let bpm = 122.0f32;
    let step_s = 60.0 / bpm / 4.0; // semicorcheas
    let scale = Scale::minor(9); // La menor
    let rhythm = euclidean(5, 16, 0);
    let degrees = [0, 2, 4, 7, 4, 2, 9, 7];

    let mut voice = SynthVoice::new(Wave::Saw);
    voice.resonance = 0.55;
    let mut env = Envelope::new();
    let params = EnvelopeParams::new(4.0, 180.0, 0.25, 220.0);
    let mut chorus = Chorus::new(sr);
    let mut delay = Delay::new(1.0, sr);
    delay.time_s = step_s * 3.0;
    let mut reverb = Reverb::new(sr);
    let mut comp = Compressor::new();
    comp.makeup_db = 3.0;

    let total = (sr * step_s * 64.0) as usize; // 4 compases
    let step_len = (sr * step_s) as usize;
    let (mut peak, mut sum_sq) = (0.0f32, 0.0f64);
    let mut degree_idx = 0usize;
    for i in 0..total {
        let step = i / step_len;
        if i % step_len == 0 {
            if rhythm[step % 16] {
                let note = scale.degree(45, degrees[degree_idx % degrees.len()]);
                degree_idx += 1;
                voice.osc.freq = note_freq(note);
                voice.cutoff = 500.0 + 2_500.0 * ((step % 16) as f32 / 16.0);
                env.trigger();
            } else {
                env.release();
            }
        }
        let level = env.process(&params, 1.0 / sr);
        voice.vca.target = level;
        let mono = voice.process(sr) * 0.8;
        let stereo = chorus.process((mono, mono), sr);
        let stereo = delay.process(stereo, sr);
        let stereo = reverb.process(stereo);
        let (l, r) = comp.process(stereo, sr);
        peak = peak.max(l.abs()).max(r.abs());
        sum_sq += (l as f64).powi(2);
    }
    let rms = (sum_sq / total as f64).sqrt();
    println!("blocks_synth: pico {peak:.3} RMS {rms:.3} (4 compases, {bpm} BPM)");
    assert!(peak > 0.05 && peak < 1.5 && rms > 0.005);
}
