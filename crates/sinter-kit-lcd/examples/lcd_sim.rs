//! Simulador: renderiza ST7789 240x240, ILI9341 320x240, SSD1306 128x64,
//! HD44780 16x2, un panel real de la display list a 320x240 y un
//! muestrario de texturas/clip/glow/sombra a un PNG para juzgar a ojo
//! sin hardware.
//! Uso: cargo run -p sinter-kit-lcd --example lcd_sim [salida.png]

use sinter_kit_lcd::framebuffer::{Framebuffer, PixelFormat};
use sinter_kit_lcd::raster::{draw_text, render_display_list};
use sinter_kit_lcd::ui::{draw_meter, draw_waveform, LcdParam, LcdTheme, LcdUi};
use sinter_kit_ui::color::Color;
use sinter_kit_ui::display::{DisplayList, Paint, Point, Rect, Shape, Stop, Stroke, Texture};

#[path = "shared/png.rs"]
mod png;
#[path = "shared/panel.rs"]
mod shared;
use png::{blit, encode_png};

fn acid_ui() -> LcdUi {
    let mut ui = LcdUi::new(
        "ACID KIT",
        vec![
            LcdParam::new("CUTOFF", 2400.0, 50.0, 8000.0, 50.0, "HZ"),
            LcdParam::new("RESO", 0.82, 0.0, 1.0, 0.01, ""),
            LcdParam::new("ENV MOD", 0.65, 0.0, 1.0, 0.01, ""),
            LcdParam::new("DECAY", 0.42, 0.05, 2.0, 0.01, "S"),
            LcdParam::new("ACCENT", 0.75, 0.0, 1.0, 0.01, ""),
            LcdParam::new("TEMPO", 132.0, 60.0, 200.0, 1.0, "BPM"),
            LcdParam::new("SWING", 12.0, 0.0, 60.0, 1.0, "%"),
            LcdParam::new("DRIVE", 0.35, 0.0, 1.0, 0.01, ""),
        ],
    );
    ui.selected = 1;
    ui.editing = true;
    ui
}

fn sine() -> Vec<f32> {
    (0..512)
        .map(|i| {
            let t = i as f32 / 512.0;
            (t * std::f32::consts::TAU * 3.0).sin() * (1.0 - t * 0.6)
        })
        .collect()
}

/// Muestrario: las cuatro texturas, clip redondeado con una diagonal
/// que debe cortarse en las esquinas, glow radial con alfa y sombra.
fn swatches() -> DisplayList {
    let mut list = DisplayList::new(320.0, 200.0);
    let alu = Color::rgb(165, 168, 175);
    let rect = |x: f32, y: f32, w: f32, h: f32, fill: Paint| Shape::Rect {
        rect: Rect::new(x, y, w, h),
        radius: 8.0,
        fill: Some(fill),
        stroke: Some(Stroke::new(Color::rgb(40, 42, 48), 1.5)),
    };
    list.push(rect(
        0.0,
        0.0,
        320.0,
        200.0,
        Paint::solid(Color::rgb(52, 54, 60)),
    ));
    list.push(Shape::Shadow {
        center: Point::new(52.0, 92.0),
        rx: 38.0,
        ry: 10.0,
        alpha: 0.55,
    });
    list.push(Shape::Circle {
        center: Point::new(52.0, 52.0),
        radius: 38.0,
        fill: Some(Paint::Textured(Texture::Knurl {
            base: alu,
            pitch: 7.0,
        })),
        stroke: Some(Stroke::new(Color::rgb(30, 30, 34), 2.0)),
    });
    list.push(rect(
        108.0,
        14.0,
        88.0,
        76.0,
        Paint::Textured(Texture::Ribbed {
            base: alu,
            pitch: 7.0,
        }),
    ));
    list.push(rect(
        212.0,
        14.0,
        88.0,
        76.0,
        Paint::Textured(Texture::Brushed { base: alu }),
    ));
    // Papel dentro de clip redondeado; la diagonal roja no debe salir.
    list.push(Shape::Clip {
        rect: Rect::new(14.0, 112.0, 180.0, 74.0),
        radius: 18.0,
        shapes: vec![
            rect(
                0.0,
                100.0,
                220.0,
                100.0,
                Paint::Textured(Texture::Paper {
                    base: Color::rgb(243, 232, 204),
                }),
            ),
            Shape::Line {
                from: Point::new(0.0, 200.0),
                to: Point::new(220.0, 100.0),
                stroke: Stroke::new(Color::rgb(200, 40, 30), 3.0),
            },
        ],
    });
    // Glow LED: radial con alfa sobre el fondo.
    list.push(Shape::Circle {
        center: Point::new(252.0, 148.0),
        radius: 42.0,
        fill: Some(Paint::Radial {
            center: Point::new(252.0, 148.0),
            radius: 42.0,
            stops: vec![
                Stop::new(0.0, Color::rgba(255, 70, 40, 170)),
                Stop::new(0.45, Color::rgba(255, 70, 40, 60)),
                Stop::new(1.0, Color::rgba(255, 70, 40, 0)),
            ],
        }),
        stroke: None,
    });
    list.push(Shape::Circle {
        center: Point::new(252.0, 148.0),
        radius: 9.0,
        fill: Some(Paint::solid(Color::rgb(255, 90, 55))),
        stroke: None,
    });
    list
}

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "demo/lcd-sim.png".into());
    let ui = acid_ui();
    let theme = LcdTheme::color();

    let mut st = Framebuffer::new(240, 240, PixelFormat::Rgb565);
    ui.draw(&mut st, theme);
    draw_meter(&mut st, 8, 206, 224, 0.72, 0.9, theme);

    let mut ili = Framebuffer::new(320, 240, PixelFormat::Rgb565);
    ui.draw(&mut ili, theme);
    draw_waveform(&mut ili, 8, 188, 304, 26, &sine(), theme);

    let mut oled = Framebuffer::new(128, 64, PixelFormat::Mono1);
    ui.draw(&mut oled, LcdTheme::mono());

    // HD44780: celdas 5x8 escaladas, fondo verde azulado típico.
    let mut hd = Framebuffer::new(16 * 12, 2 * 20, PixelFormat::Rgb888);
    hd.clear(Color::rgb(30, 90, 60));
    draw_text(
        &mut |x, y, c| hd.set_pixel(x, y, c),
        6,
        4,
        "SINTER KIT  P.03",
        2,
        Color::rgb(220, 255, 230),
    );
    draw_text(
        &mut |x, y, c| hd.set_pixel(x, y, c),
        6,
        24,
        "132BPM CUT 2.4K",
        2,
        Color::rgb(220, 255, 230),
    );

    // Panel real de la display list y muestrario, a 320 de ancho.
    let mut panel = Framebuffer::new(320, 240, PixelFormat::Rgb565);
    render_display_list(&mut panel, &shared::bench_panel());
    let mut sw = Framebuffer::new(320, 200, PixelFormat::Rgb565);
    render_display_list(&mut sw, &swatches());

    // Composición con marcos y etiquetas.
    let (cw, ch) = (1000u32, 680u32);
    let label = Color::rgb(200, 205, 215);
    let mut canvas = Framebuffer::new(cw, ch, PixelFormat::Rgb888);
    canvas.clear(Color::rgb(24, 26, 30));
    draw_text(
        &mut |x, y, c| canvas.set_pixel(x, y, c),
        16,
        8,
        "ST7789 240X240 SPI",
        2,
        label,
    );
    blit(&mut canvas, &st, 16, 26, 1);
    draw_text(
        &mut |x, y, c| canvas.set_pixel(x, y, c),
        280,
        8,
        "ILI9341 320X240 SPI",
        2,
        label,
    );
    blit(&mut canvas, &ili, 280, 26, 1);
    draw_text(
        &mut |x, y, c| canvas.set_pixel(x, y, c),
        16,
        286,
        "SSD1306 128X64 I2C OLED",
        2,
        label,
    );
    blit(&mut canvas, &oled, 16, 304, 3);
    draw_text(
        &mut |x, y, c| canvas.set_pixel(x, y, c),
        16,
        516,
        "HD44780 16X2 I2C",
        2,
        label,
    );
    blit(&mut canvas, &hd, 16, 534, 2);
    draw_text(
        &mut |x, y, c| canvas.set_pixel(x, y, c),
        640,
        8,
        "PANEL DISPLAY LIST 320X240",
        2,
        label,
    );
    blit(&mut canvas, &panel, 640, 26, 1);
    draw_text(
        &mut |x, y, c| canvas.set_pixel(x, y, c),
        640,
        286,
        "TEXTURAS CLIP GLOW SOMBRA",
        2,
        label,
    );
    blit(&mut canvas, &sw, 640, 304, 1);
    draw_text(
        &mut |x, y, c| canvas.set_pixel(x, y, c),
        16,
        640,
        "SINTER KIT LCD - SIMULADOR SIN HARDWARE",
        2,
        Color::rgb(255, 140, 40),
    );

    let png = encode_png(&canvas);
    std::fs::write(&out, png).expect("escribir PNG");
    println!("{out}");
}
