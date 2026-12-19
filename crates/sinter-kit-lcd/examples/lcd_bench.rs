//! Medición del rasterizador: panel representativo (knobs, faders, VU,
//! botones, LED con glow, pad) a 320x240 RGB565 y 128x64 monocromo.
//! Uso: cargo run --release -p sinter-kit-lcd --example lcd_bench

use sinter_kit_lcd::framebuffer::{Framebuffer, PixelFormat};
use sinter_kit_lcd::raster::render_display_list;
use sinter_kit_ui::display::DisplayList;

#[path = "shared/panel.rs"]
mod shared;
use shared::bench_panel;
use std::time::Instant;

fn count(list: &DisplayList) -> usize {
    fn count_shapes(s: &[sinter_kit_ui::display::Shape]) -> usize {
        s.iter()
            .map(|x| match x {
                sinter_kit_ui::display::Shape::Clip { shapes, .. }
                | sinter_kit_ui::display::Shape::Layer { shapes, .. } => 1 + count_shapes(shapes),
                _ => 1,
            })
            .sum()
    }
    count_shapes(&list.shapes)
}

fn bench(list: &DisplayList, w: u32, h: u32, fmt: PixelFormat, label: &str) {
    let mut fb = Framebuffer::new(w, h, fmt);
    render_display_list(&mut fb, list); // calentamiento
    let n = 300;
    let mut times: Vec<f64> = (0..n)
        .map(|_| {
            let t = Instant::now();
            render_display_list(&mut fb, list);
            std::hint::black_box(fb.data()[0]);
            t.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    times.sort_by(f64::total_cmp);
    println!(
        "{label}: mediana {:.3} ms/frame  p90 {:.3}  min {:.3}  (n={n})",
        times[n / 2],
        times[n * 9 / 10],
        times[0]
    );
}

fn main() {
    let list = bench_panel();
    println!(
        "panel {:.0}x{:.0} unidades, {} shapes",
        list.width,
        list.height,
        count(&list)
    );
    bench(&list, 320, 240, PixelFormat::Rgb565, "320x240 RGB565");
    bench(&list, 128, 64, PixelFormat::Mono1, "128x64  Mono1 ");
}
