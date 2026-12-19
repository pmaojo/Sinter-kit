//! Medición de teselación del panel demo (sin GPU): coste por panel
//! completo y por capa dinámica suelta, contra el presupuesto de frame.
//! Uso: cargo run -p sinter-kit-wgpu --example tessellate_bench --release

use sinter_kit_ui::display::Shape;
use sinter_kit_ui::draw_panel::draw_panel;
use sinter_kit_ui::fingerprint::{census, fingerprint};
use sinter_kit_ui::yaml::load_panel;
use std::time::Instant;

const PANEL_YAML: &str = include_str!("../../../demo/panel.yaml");
const THEME_YAML: &str = include_str!("../../../demo/theme.yaml");

fn main() {
    let (mut panel, theme) = load_panel(PANEL_YAML, Some(THEME_YAML)).expect("YAML demo");
    let dl = draw_panel(&panel, &theme);
    let cen = census(&dl);
    let mesh = sinter_kit_wgpu::tessellate_list(&dl);
    println!(
        "panel {:.0}x{:.0}: {} primitivas, {} capas ({} estáticas), {} vértices, {} triángulos",
        dl.width,
        dl.height,
        cen.total(),
        cen.layers,
        cen.static_layers,
        mesh.vertices.len(),
        mesh.indices.len() / 3
    );
    let iters = 2_000;
    let start = Instant::now();
    let mut sink = 0usize;
    for _ in 0..iters {
        let dl = draw_panel(&panel, &theme);
        sink += sinter_kit_wgpu::tessellate_list(&dl).vertices.len();
    }
    let full = start.elapsed().as_secs_f64() * 1e3 / f64::from(iters);
    println!("display list + teselación completa: {full:.3} ms/frame (sink {sink})");
    // Girar un knob: solo su capa se re-tesela (huella + teselación).
    let start = Instant::now();
    for i in 0..iters {
        panel.rows[0][0].value = (i % 100) as f32 / 100.0;
        let dl = draw_panel(&panel, &theme);
        for shape in &dl.shapes {
            if let Shape::Layer { id, shapes, .. } = shape {
                sink += fingerprint(shapes) as usize % 7;
                if id == "cutoff" {
                    sink += sinter_kit_wgpu::tessellate(shapes).vertices.len();
                }
            }
        }
    }
    let one = start.elapsed().as_secs_f64() * 1e3 / f64::from(iters);
    println!("un knob girando (huellas + su capa): {one:.3} ms/frame (sink {sink})");
}
