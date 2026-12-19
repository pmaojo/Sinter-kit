//! Framebuffer Linux `/dev/fb0` (Raspberry Pi con fbdev o emulación).
//! Lee geometría de sysfs y escribe filas; sin mmap ni unsafe.

use crate::drivers::Display;
use crate::framebuffer::{Framebuffer, Rotation};
use std::fs::OpenOptions;
use std::io::{self, Seek, SeekFrom, Write};
use std::path::PathBuf;

pub struct FbDev {
    path: PathBuf,
    width: u32,
    height: u32,
    stride: usize,
    bpp: u32,
}

impl FbDev {
    pub fn open(path: &str) -> io::Result<Self> {
        let name = PathBuf::from(path)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "fb0".into());
        let sys = format!("/sys/class/graphics/{name}");
        let size = std::fs::read_to_string(format!("{sys}/virtual_size"))?;
        let mut it = size.trim().split(',');
        let width: u32 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        let height: u32 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        let bpp: u32 = std::fs::read_to_string(format!("{sys}/bits_per_pixel"))
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(32);
        let stride: usize = std::fs::read_to_string(format!("{sys}/stride"))
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or((width * bpp / 8) as usize);
        Ok(Self {
            path: PathBuf::from(path),
            width,
            height,
            stride,
            bpp,
        })
    }
}

impl Display for FbDev {
    type Error = io::Error;
    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }
    fn set_rotation(&mut self, _rotation: Rotation) -> Result<(), Self::Error> {
        Ok(()) // la rotación la hace el framebuffer en RAM
    }
    fn flush(&mut self, fb: &mut Framebuffer) -> Result<(), Self::Error> {
        let Some(d) = fb.take_dirty() else {
            return Ok(());
        };
        let mut file = OpenOptions::new().write(true).open(&self.path)?;
        let bytes_pp = (self.bpp / 8).max(1) as usize;
        let mut row = vec![0u8; d.w as usize * bytes_pp];
        for y in d.y..d.y + d.h {
            for (i, x) in (d.x..d.x + d.w).enumerate() {
                let c = fb.get_phys(x, y);
                match self.bpp {
                    16 => {
                        let v = crate::framebuffer::rgb565(c).to_le_bytes();
                        row[i * 2..i * 2 + 2].copy_from_slice(&v);
                    }
                    24 => {
                        row[i * 3] = c.b;
                        row[i * 3 + 1] = c.g;
                        row[i * 3 + 2] = c.r;
                    }
                    _ => {
                        row[i * 4] = c.b;
                        row[i * 4 + 1] = c.g;
                        row[i * 4 + 2] = c.r;
                        row[i * 4 + 3] = 255;
                    }
                }
            }
            file.seek(SeekFrom::Start(
                (y as usize * self.stride + d.x as usize * bytes_pp) as u64,
            ))?;
            file.write_all(&row)?;
        }
        Ok(())
    }
}
