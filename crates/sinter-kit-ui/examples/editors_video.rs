//! Frames SVG del vídeo de editores: playhead sincronizado recorriendo
//! piano roll, timeline y forma de onda (16 beats a 120 BPM = 8 s, con
//! vuelta de loop visible al final). Notas y clips bajo el playhead se
//! iluminan; la onda es un loop de 2 compases que se repite dos veces.
//!
//! Uso: cargo run -p sinter-kit-ui --example editors_video -- [dir] [fps] [seg]
//! Después: ffmpeg -framerate 30 -i dir/frame_%04d.svg ... editors.mp4

use sinter_kit_ui::color::Color;
use sinter_kit_ui::draw_panel::draw_panel;
use sinter_kit_ui::editors::EditorDoc;
use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::yaml::load_panel;
use sinter_kit_ui::Panel;

/// Velocidades y colores base para poder iluminar sin perder el original.
struct Base {
    velocities: Vec<f32>,
    clip_colors: Vec<Vec<Color>>,
}

fn snapshot(panel: &Panel) -> Base {
    let mut base = Base {
        velocities: Vec::new(),
        clip_colors: Vec::new(),
    };
    for comp in panel.rows.iter().flatten() {
        match &comp.editor {
            Some(EditorDoc::PianoRoll(doc)) => {
                base.velocities = doc.notes.iter().map(|n| n.velocity).collect();
            }
            Some(EditorDoc::Timeline(doc)) => {
                base.clip_colors = doc
                    .tracks
                    .iter()
                    .map(|t| t.clips.iter().map(|c| c.color).collect())
                    .collect();
            }
            _ => {}
        }
    }
    base
}

/// Coloca los tres playheads en el mismo beat y enciende lo que suena.
fn pose(panel: &mut Panel, base: &Base, beat: f32) {
    for comp in panel.rows.iter_mut().flatten() {
        match &mut comp.editor {
            Some(EditorDoc::PianoRoll(doc)) => {
                doc.playhead_beats = beat;
                doc.selected = None;
                for (i, note) in doc.notes.iter_mut().enumerate() {
                    let active = beat >= note.start_beats && beat < note.end_beats();
                    let v = base.velocities.get(i).copied().unwrap_or(0.8);
                    note.velocity = if active { 1.0 } else { v * 0.5 };
                    if active && v >= 0.85 {
                        doc.selected = Some(i);
                    }
                }
            }
            Some(EditorDoc::Timeline(doc)) => {
                doc.playhead_beats = beat;
                doc.selected = None;
                for (ti, track) in doc.tracks.iter_mut().enumerate() {
                    for (ci, clip) in track.clips.iter_mut().enumerate() {
                        let active = beat >= clip.start_beats && beat < clip.end_beats();
                        let c = base
                            .clip_colors
                            .get(ti)
                            .and_then(|row| row.get(ci))
                            .copied()
                            .unwrap_or(clip.color);
                        clip.color = if active && !track.muted {
                            c.lighten(0.38)
                        } else {
                            c.darken(0.22)
                        };
                        if active && ti == 0 {
                            doc.selected = Some((ti, ci));
                        }
                    }
                }
            }
            Some(EditorDoc::Waveform(doc)) => {
                // Loop de 2 compases a 120 BPM: 4 s, dos vueltas por ciclo.
                doc.playhead_secs = (beat * 0.5) % doc.len_secs().max(0.1);
            }
            _ => {}
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = args.get(1).map_or("/tmp/sk-editors-frames", String::as_str);
    let fps: f32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(30.0);
    let secs: f32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(9.0);
    let frames = (fps * secs) as usize;

    let yaml = std::fs::read_to_string("demo/panel-editors.yaml").expect("demo/panel-editors.yaml");
    let (mut panel, theme) = load_panel(&yaml, None).expect("YAML válido");
    let base = snapshot(&panel);
    std::fs::create_dir_all(dir).expect("crear dir de frames");

    for f in 0..frames {
        let t = f as f32 / fps;
        // 120 BPM = 2 beats/s; loop de 16 beats con vuelta a los 8 s.
        let beat = (t * 2.0) % 16.0;
        pose(&mut panel, &base, beat);
        let svg = render_svg(&draw_panel(&panel, &theme), &theme.font_family);
        std::fs::write(format!("{dir}/frame_{f:04}.svg"), svg).expect("escribir frame");
    }
    println!("{frames} frames en {dir}");
}
