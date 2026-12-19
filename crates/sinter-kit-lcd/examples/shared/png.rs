//! Blit con marco y encoder PNG mínimo (stored, sin dependencias)
//! para el simulador LCD.

use sinter_kit_lcd::framebuffer::Framebuffer;
use sinter_kit_ui::color::Color;

pub fn blit(dst: &mut Framebuffer, src: &Framebuffer, ox: u32, oy: u32, scale: u32) {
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

pub fn encode_png(fb: &Framebuffer) -> Vec<u8> {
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
