//! Frames SVG del vídeo demo: panel `classic_synth` animado como lo
//! movería un músico (barrido de cutoff, resonancia, rockers, fader y
//! agujas VU con la balística del núcleo sobre una señal sintética).
//!
//! Uso: cargo run -p sinter-kit-ui --example demo_video -- [dir] [fps] [seg]
//! Después: ffmpeg -framerate 30 -i dir/frame_%04d.svg ... demo.mp4

use sinter_kit_ui::ballistics::{dbfs_to_vu, vu_to_position, Needle};
use sinter_kit_ui::draw_panel::draw_panel;
use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::yaml::load_panel;
use sinter_kit_ui::Panel;

/// Interpolación suave entre puntos (t, valor) con smoothstep.
fn track(t: f32, pts: &[(f32, f32)]) -> f32 {
    if t <= pts[0].0 {
        return pts[0].1;
    }
    for w in pts.windows(2) {
        let (t0, v0) = w[0];
        let (t1, v1) = w[1];
        if t <= t1 {
            let x = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
            let s = x * x * (3.0 - 2.0 * x);
            return v0 + (v1 - v0) * s;
        }
    }
    pts[pts.len() - 1].1
}

fn set(panel: &mut Panel, id: &str, value: f32) {
    for row in &mut panel.rows {
        for c in row.iter_mut() {
            if c.id == id {
                c.value = value.clamp(0.0, 1.0);
            }
        }
    }
}

fn get(panel: &Panel, id: &str) -> f32 {
    panel
        .rows
        .iter()
        .flatten()
        .find(|c| c.id == id)
        .map_or(0.0, |c| c.value)
}

/// Nivel RMS sintético en dBFS: patrón de corcheas a 122 bpm con acentos,
/// más brillante (y algo más alto) con el cutoff abierto y el fader arriba.
fn signal_dbfs(t: f32, cutoff: f32, level: f32, channel: usize) -> f32 {
    let beat = t * 122.0 / 60.0 * 2.0; // corcheas
    let phase = beat.fract();
    let step = beat.floor() as i64;
    let accent = match step.rem_euclid(8) {
        0 => 1.0,
        4 => 0.85,
        2 | 6 => 0.7,
        _ => 0.5,
    };
    // Envolvente de nota: ataque corto y caída exponencial.
    let env = (-phase * 4.5).exp() * accent;
    let stereo = if channel == 0 {
        1.0
    } else {
        0.88 + 0.12 * (t * 0.9).sin()
    };
    let amp = env * stereo * (0.35 + 0.65 * level) * (0.55 + 0.45 * cutoff);
    // Suelo de ruido de sala para que la aguja nunca muera del todo.
    20.0 * (amp + 0.004).log10() + 3.0
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = args.get(1).map_or("/tmp/sk-frames", String::as_str);
    let fps: f32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(30.0);
    let secs: f32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(10.0);
    let frames = (fps * secs) as usize;

    let yaml = std::fs::read_to_string("demo/panel-video.yaml").expect("demo/panel-video.yaml");
    let (mut panel, theme) = load_panel(&yaml, None).expect("YAML válido");
    std::fs::create_dir_all(dir).expect("crear dir de frames");

    let mut needles = [Needle::new(), Needle::new()];
    let mut rms = [-40.0f32; 2];
    let dt = 1.0 / fps;
    for f in 0..frames {
        let t = f as f32 * dt;
        // Gesto de músico: barridos con pausa y micro-temblor de mano.
        let tremor = 0.004 * (t * 7.3).sin();
        let cutoff = track(
            t,
            &[
                (0.0, 0.25),
                (0.8, 0.28),
                (3.2, 0.92),
                (4.6, 0.88),
                (6.8, 0.34),
                (8.2, 0.42),
                (9.6, 0.8),
                (10.0, 0.8),
            ],
        ) + tremor;
        set(&mut panel, "cutoff", cutoff);
        set(
            &mut panel,
            "resonance",
            track(
                t,
                &[
                    (0.0, 0.3),
                    (2.0, 0.34),
                    (4.8, 0.78),
                    (7.0, 0.7),
                    (9.5, 0.52),
                ],
            ),
        );
        set(
            &mut panel,
            "env_amount",
            track(t, &[(0.0, 0.55), (5.0, 0.62), (10.0, 0.5)]),
        );
        set(
            &mut panel,
            "decay",
            track(t, &[(0.0, 0.48), (6.0, 0.48), (8.5, 0.66), (10.0, 0.66)]),
        );
        set(
            &mut panel,
            "level",
            track(
                t,
                &[
                    (0.0, 0.55),
                    (1.5, 0.58),
                    (4.0, 0.86),
                    (7.5, 0.8),
                    (10.0, 0.68),
                ],
            ),
        );
        set(
            &mut panel,
            "send",
            track(t, &[(0.0, 0.4), (5.5, 0.4), (8.0, 0.62), (10.0, 0.62)]),
        );
        // Rockers: basculan en instantes musicales.
        set(&mut panel, "glide", if t >= 3.44 { 1.0 } else { 0.0 });
        set(&mut panel, "modulation", if t >= 6.89 { 0.0 } else { 1.0 });
        set(&mut panel, "retrigger", if t >= 8.61 { 0.0 } else { 1.0 });

        // VU: RMS ~300 ms + muelle de aguja del núcleo, subpasos a 240 Hz.
        let level = get(&panel, "level");
        for ch in 0..2 {
            let inst = signal_dbfs(t, cutoff, level, ch);
            let a = 1.0 - (-dt / 0.3).exp();
            rms[ch] += (inst - rms[ch]) * a;
            let target = vu_to_position(dbfs_to_vu(rms[ch]));
            for _ in 0..8 {
                needles[ch].update(dt / 8.0, target);
            }
        }
        for row in &mut panel.rows {
            for c in row.iter_mut() {
                if c.id == "master" {
                    c.value = needles[0].position.clamp(0.0, 1.0);
                    c.value_r = needles[1].position.clamp(0.0, 1.0);
                }
            }
        }

        let svg = render_svg(&draw_panel(&panel, &theme), &theme.font_family);
        std::fs::write(format!("{dir}/frame_{f:04}.svg"), svg).expect("escribir frame");
    }
    println!("{frames} frames en {dir}");
}
