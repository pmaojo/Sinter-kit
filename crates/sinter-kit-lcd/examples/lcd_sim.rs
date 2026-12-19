//! Simulador: renderiza ST7789 240x240, ILI9341 320x240, SSD1306 128x64
//! y HD44780 16x2 a un PNG para juzgar a ojo sin hardware.
//! Uso: cargo run -p sinter-kit-lcd --example lcd_sim [salida.png]

use sinter_kit_lcd::framebuffer::{Framebuffer, PixelFormat};
use sinter_kit_lcd::raster::draw_text;
use sinter_kit_lcd::ui::{draw_meter, draw_waveform, LcdParam, LcdTheme, LcdUi};
use sinter_kit_ui::color::Color;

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
        &mut hd,
        6,
        4,
        "SINTER KIT  P.03",
        2,
        Color::rgb(220, 255, 230),
    );
    draw_text(
        &mut hd,
        6,
        24,
        "132BPM CUT 2.4K",
        2,
        Color::rgb(220, 255, 230),
    );

    // Composición con marcos y etiquetas.
    let (cw, ch) = (680u32, 680u32);
    let label = Color::rgb(200, 205, 215);
    let mut canvas = Framebuffer::new(cw, ch, PixelFormat::Rgb888);
    canvas.clear(Color::rgb(24, 26, 30));
    draw_text(&mut canvas, 16, 8, "ST7789 240X240 SPI", 2, label);
    blit(&mut canvas, &st, 16, 26, 1);
    draw_text(&mut canvas, 280, 8, "ILI9341 320X240 SPI", 2, label);
    blit(&mut canvas, &ili, 280, 26, 1);
    draw_text(&mut canvas, 16, 286, "SSD1306 128X64 I2C OLED", 2, label);
    blit(&mut canvas, &oled, 16, 304, 3);
    draw_text(&mut canvas, 16, 516, "HD44780 16X2 I2C", 2, label);
    blit(&mut canvas, &hd, 16, 534, 2);
    draw_text(
        &mut canvas,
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

fn blit(dst: &mut Framebuffer, src: &Framebuffer, ox: u32, oy: u32, scale: u32) {
    let (w, h) = src.phys_size();
    // Marco.
    dst.fill_rect(
        ox as i32 - 2,
        oy as i32 - 2,
        (w * scale) as i32 + 4,
        (h * scale) as i32 + 4,
        Color::rgb(70, 76, 88),
    );
    for y in 0..h {
        for x in 0..w {
            let c = src.get_phys(x, y);
            dst.fill_rect(
                (ox + x * scale) as i32,
                (oy + y * scale) as i32,
                scale as i32,
                scale as i32,
                c,
            );
        }
    }
}

fn encode_png(fb: &Framebuffer) -> Vec<u8> {
    let (w, h) = fb.phys_size();
    let mut raw = Vec::new();
    for y in 0..h {
        raw.push(0u8);
        for x in 0..w {
            let c = fb.get_phys(x, y);
            raw.extend_from_slice(&[c.r, c.g, c.b]);
        }
    }
    let mut png = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut png, b"IHDR", &ihdr);
    chunk(&mut png, b"IDAT", &zlib_stored(&raw));
    chunk(&mut png, b"IEND", &[]);
    png
}

fn chunk(png: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
    png.extend_from_slice(&(data.len() as u32).to_be_bytes());
    png.extend_from_slice(name);
    png.extend_from_slice(data);
    let mut crc_data = name.to_vec();
    crc_data.extend_from_slice(data);
    png.extend_from_slice(&crc32(&crc_data).to_be_bytes());
}

fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    for (i, block) in data.chunks(65535).enumerate() {
        let last = (i + 1) * 65535 >= data.len();
        out.push(u8::from(last));
        out.extend_from_slice(&(block.len() as u16).to_le_bytes());
        out.extend_from_slice(&(!(block.len() as u16)).to_le_bytes());
        out.extend_from_slice(block);
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}
