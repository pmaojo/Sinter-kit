use crate::bus::{MockBus, MockPin};
use crate::drivers::{Display, SpiChip, SpiDisplay, Ssd1306};
use crate::framebuffer::{rgb565, Framebuffer, PixelFormat, Rotation};
use crate::hd44780::Hd44780;
use crate::raster::{draw_text, render_display_list};
use crate::ui::{LcdParam, LcdTheme, LcdUi};
use alloc::vec;
use sinter_kit_ui::color::Color;
use sinter_kit_ui::display::{DisplayList, Paint, Rect, Shape};

#[test]
fn rgb565_packing_and_dirty() {
    assert_eq!(rgb565(Color::rgb(255, 0, 0)), 0xf800);
    assert_eq!(rgb565(Color::rgb(0, 255, 0)), 0x07e0);
    let mut fb = Framebuffer::new(240, 240, PixelFormat::Rgb565);
    fb.set_pixel(10, 20, Color::rgb(255, 255, 255));
    fb.set_pixel(30, 5, Color::rgb(255, 0, 0));
    let d = fb.take_dirty().unwrap();
    assert_eq!((d.x, d.y, d.w, d.h), (10, 5, 21, 16));
    assert!(fb.take_dirty().is_none());
}

#[test]
fn rotation_maps_coordinates() {
    let mut fb = Framebuffer::new(320, 240, PixelFormat::Rgb888);
    fb.set_rotation(Rotation::Deg90);
    assert_eq!((fb.width(), fb.height()), (240, 320));
    fb.set_pixel(0, 0, Color::rgb(255, 0, 0));
    assert_eq!(fb.get_phys(319, 0), Color::rgb(255, 0, 0));
}

#[test]
fn text_and_display_list_paint_pixels() {
    let mut fb = Framebuffer::new(128, 64, PixelFormat::Mono1);
    draw_text(
        &mut |x, y, c| fb.set_pixel(x, y, c),
        0,
        0,
        "ACID",
        1,
        Color::rgb(255, 255, 255),
    );
    assert!(fb.data().iter().any(|b| *b != 0));
    let mut list = DisplayList::new(100.0, 100.0);
    list.push(Shape::Rect {
        rect: Rect::new(10.0, 10.0, 50.0, 50.0),
        radius: 4.0,
        fill: Some(Paint::solid(Color::rgb(255, 140, 40))),
        stroke: None,
    });
    let mut fb2 = Framebuffer::new(240, 240, PixelFormat::Rgb565);
    render_display_list(&mut fb2, &list);
    assert_ne!(fb2.get_phys(60, 60), Color::rgb(0, 0, 0));
}

#[test]
fn spi_driver_flushes_only_dirty_window() {
    let mut disp = SpiDisplay::new(
        MockBus::default(),
        MockPin::default(),
        MockPin::default(),
        MockPin::default(),
        SpiChip::St7789,
        240,
        240,
    );
    disp.init().unwrap();
    let mut fb = Framebuffer::new(240, 240, PixelFormat::Rgb565);
    fb.fill_rect(4, 4, 2, 2, Color::rgb(255, 0, 0));
    disp.flush(&mut fb).unwrap();
    // Última escritura: 2x2 píxeles RGB565 big-endian en rojo.
    let (_dc, bytes) = disp.bus().spi.last().cloned().unwrap();
    // Ventana CASET 4..5 presente en el flujo.
    assert!(disp
        .bus()
        .spi
        .iter()
        .any(|(_, b)| b == &vec![0x00, 0x04, 0x00, 0x05]));
    assert_eq!(bytes, vec![0xf8, 0x00, 0xf8, 0x00, 0xf8, 0x00, 0xf8, 0x00]);
}

#[test]
fn ssd1306_flush_packs_pages() {
    let mut disp = Ssd1306::new(MockBus::default(), 128, 64);
    disp.init().unwrap();
    let mut fb = Framebuffer::new(128, 64, PixelFormat::Mono1);
    fb.set_pixel(0, 0, Color::rgb(255, 255, 255));
    fb.set_pixel(0, 7, Color::rgb(255, 255, 255));
    disp.flush(&mut fb).unwrap();
    assert!(fb.take_dirty().is_none());
}

#[test]
fn hd44780_writes_lines() {
    let mut lcd = Hd44780::new(MockBus::default(), 16, 2);
    lcd.init().unwrap();
    lcd.write_line(0, "SINTER KIT").unwrap();
    lcd.write_line(1, "132 BPM").unwrap();
    assert_eq!(lcd.lines()[0], "SINTER KIT");
}

#[test]
fn encoder_selects_and_edits() {
    let mut ui = LcdUi::new(
        "ACID",
        vec![
            LcdParam::new("CUTOFF", 800.0, 50.0, 8000.0, 50.0, "HZ"),
            LcdParam::new("RESO", 0.7, 0.0, 1.0, 0.05, ""),
        ],
    );
    ui.encoder(1);
    assert_eq!(ui.selected, 1);
    ui.click();
    ui.encoder(2);
    assert!((ui.params[1].value - 0.8).abs() < 1e-6);
    ui.click();
    ui.encoder(-1);
    assert_eq!(ui.selected, 0);
    let mut fb = Framebuffer::new(128, 64, PixelFormat::Mono1);
    ui.draw(&mut fb, LcdTheme::mono());
    assert!(fb.data().iter().any(|b| *b != 0));
}

use sinter_kit_ui::display::{Point, Stop, Texture};

fn list_with(shapes: alloc::vec::Vec<Shape>) -> DisplayList {
    let mut list = DisplayList::new(100.0, 100.0);
    list.extend(shapes);
    list
}

fn bg() -> Shape {
    Shape::Rect {
        rect: Rect::new(0.0, 0.0, 100.0, 100.0),
        radius: 0.0,
        fill: Some(Paint::solid(Color::rgb(200, 200, 200))),
        stroke: None,
    }
}

#[test]
fn rounded_clip_cuts_corners() {
    // Clip 20..80 con radio 20: la esquina (22,22) queda fuera, el
    // centro y el borde recto quedan dentro.
    let list = list_with(vec![
        bg(),
        Shape::Clip {
            rect: Rect::new(20.0, 20.0, 60.0, 60.0),
            radius: 20.0,
            shapes: vec![Shape::Rect {
                rect: Rect::new(0.0, 0.0, 100.0, 100.0),
                radius: 0.0,
                fill: Some(Paint::solid(Color::rgb(255, 0, 0))),
                stroke: None,
            }],
        },
    ]);
    let mut fb = Framebuffer::new(100, 100, PixelFormat::Rgb888);
    render_display_list(&mut fb, &list);
    assert_eq!(fb.get_phys(22, 22), Color::rgb(200, 200, 200));
    assert_eq!(fb.get_phys(50, 50), Color::rgb(255, 0, 0));
    assert_eq!(fb.get_phys(50, 21), Color::rgb(255, 0, 0));
    assert_eq!(fb.get_phys(10, 50), Color::rgb(200, 200, 200));
}

#[test]
fn textures_are_not_flat() {
    for tex in [
        Texture::Knurl {
            base: Color::rgb(160, 160, 165),
            pitch: 6.0,
        },
        Texture::Ribbed {
            base: Color::rgb(160, 160, 165),
            pitch: 6.0,
        },
        Texture::Brushed {
            base: Color::rgb(160, 160, 165),
        },
        Texture::Paper {
            base: Color::rgb(240, 230, 200),
        },
    ] {
        let list = list_with(vec![Shape::Rect {
            rect: Rect::new(0.0, 0.0, 100.0, 100.0),
            radius: 0.0,
            fill: Some(Paint::Textured(tex)),
            stroke: None,
        }]);
        let mut fb = Framebuffer::new(200, 200, PixelFormat::Rgb888);
        render_display_list(&mut fb, &list);
        let mut colors = alloc::collections::BTreeSet::new();
        for y in 20..180 {
            for x in 20..180 {
                let c = fb.get_phys(x, y);
                colors.insert((c.r, c.g, c.b));
            }
        }
        assert!(colors.len() > 8, "{tex:?} plano: {} colores", colors.len());
    }
}

#[test]
fn alpha_glow_and_shadow_blend() {
    // Glow radial con alfa sobre fondo: centro mezclado, no opaco.
    let list = list_with(vec![
        bg(),
        Shape::Circle {
            center: Point::new(50.0, 50.0),
            radius: 30.0,
            fill: Some(Paint::Radial {
                center: Point::new(50.0, 50.0),
                radius: 30.0,
                stops: vec![
                    Stop::new(0.0, Color::rgba(255, 0, 0, 128)),
                    Stop::new(1.0, Color::rgba(255, 0, 0, 0)),
                ],
            }),
            stroke: None,
        },
        Shape::Shadow {
            center: Point::new(50.0, 90.0),
            rx: 30.0,
            ry: 6.0,
            alpha: 0.6,
        },
    ]);
    let mut fb = Framebuffer::new(100, 100, PixelFormat::Rgb888);
    render_display_list(&mut fb, &list);
    let c = fb.get_phys(50, 50);
    assert!(
        c.r > 200 && c.g < 200 && c.g > 60,
        "glow sin mezclar: {c:?}"
    );
    let (core, edge, out) = (
        fb.get_phys(50, 90).r,
        fb.get_phys(50, 96).r,
        fb.get_phys(50, 99).r,
    );
    assert!(
        core < edge && edge <= 200 && out == 200,
        "sombra {core} {edge} {out}"
    );
}

#[test]
fn rounded_rect_corner_is_transparent() {
    let list = list_with(vec![
        bg(),
        Shape::Rect {
            rect: Rect::new(10.0, 10.0, 80.0, 80.0),
            radius: 24.0,
            fill: Some(Paint::solid(Color::rgb(0, 0, 255))),
            stroke: None,
        },
    ]);
    let mut fb = Framebuffer::new(100, 100, PixelFormat::Rgb888);
    render_display_list(&mut fb, &list);
    assert_eq!(fb.get_phys(12, 12), Color::rgb(200, 200, 200));
    assert_eq!(fb.get_phys(50, 50), Color::rgb(0, 0, 255));
}
