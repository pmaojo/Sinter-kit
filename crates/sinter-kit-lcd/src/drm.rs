//! DRM/KMS dumb buffer para Raspberry Pi (sin GPU ni EGL): crea un
//! buffer XRGB8888, lo mapea y lo pone en el CRTC del primer conector
//! conectado. Unsafe acotado a ioctls de `drm.h`; sin verificar en
//! hardware real desde esta máquina.

use crate::drivers::Display;
use crate::framebuffer::{Framebuffer, Rotation};
use std::io;
use std::os::unix::io::AsRawFd;

const DRM_IOCTL_BASE: u64 = 0x64;
const fn iowr(nr: u64, size: u64) -> u64 {
    (3 << 30) | (size << 16) | (DRM_IOCTL_BASE << 8) | nr
}

#[repr(C)]
#[derive(Default)]
struct GetResources {
    fb_id_ptr: u64,
    crtc_id_ptr: u64,
    connector_id_ptr: u64,
    encoder_id_ptr: u64,
    count_fbs: u32,
    count_crtcs: u32,
    count_connectors: u32,
    count_encoders: u32,
    min_width: u32,
    max_width: u32,
    min_height: u32,
    max_height: u32,
}

#[repr(C)]
#[derive(Default)]
struct GetConnector {
    encoders_ptr: u64,
    modes_ptr: u64,
    props_ptr: u64,
    prop_values_ptr: u64,
    count_modes: u32,
    count_props: u32,
    count_encoders: u32,
    encoder_id: u32,
    connector_id: u32,
    connector_type: u32,
    connector_type_id: u32,
    connection: u32,
    mm_width: u32,
    mm_height: u32,
    subpixel: u32,
    pad: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ModeInfo {
    clock: u32,
    hdisplay: u16,
    hsync_start: u16,
    hsync_end: u16,
    htotal: u16,
    hskew: u16,
    vdisplay: u16,
    vsync_start: u16,
    vsync_end: u16,
    vtotal: u16,
    vscan: u16,
    vrefresh: u32,
    flags: u32,
    ty: u32,
    name: [u8; 32],
}

#[repr(C)]
#[derive(Default)]
struct GetEncoder {
    encoder_id: u32,
    encoder_type: u32,
    crtc_id: u32,
    possible_crtcs: u32,
    possible_clones: u32,
}

#[repr(C)]
#[derive(Default)]
struct CreateDumb {
    height: u32,
    width: u32,
    bpp: u32,
    flags: u32,
    handle: u32,
    pitch: u32,
    size: u64,
}

#[repr(C)]
#[derive(Default)]
struct MapDumb {
    handle: u32,
    pad: u32,
    offset: u64,
}

#[repr(C)]
#[derive(Default)]
struct AddFb {
    width: u32,
    height: u32,
    pitch: u32,
    bpp: u32,
    depth: u32,
    handle: u32,
    fb_id: u32,
}

#[repr(C)]
#[derive(Default)]
struct SetCrtc {
    set_connectors_ptr: u64,
    count_connectors: u32,
    crtc_id: u32,
    fb_id: u32,
    x: u32,
    y: u32,
    gamma_size: u32,
    mode_valid: u32,
    mode: ModeInfo,
}

fn ioctl<T>(fd: i32, nr: u64, arg: &mut T) -> io::Result<()> {
    let req = iowr(nr, core::mem::size_of::<T>() as u64);
    // SAFETY: arg es un struct repr(C) de drm.h vivo durante la llamada.
    let ret = unsafe { libc::ioctl(fd, req as _, arg as *mut T) };
    if ret < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

pub struct DrmDisplay {
    file: std::fs::File,
    width: u32,
    height: u32,
    pitch: u32,
    map: *mut u8,
    map_len: usize,
}

impl DrmDisplay {
    pub fn open(path: &str) -> io::Result<Self> {
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)?;
        let fd = file.as_raw_fd();
        let mut res = GetResources::default();
        ioctl(fd, 0xa0, &mut res)?; // MODE_GETRESOURCES
        let mut connectors = vec![0u32; res.count_connectors as usize];
        res.connector_id_ptr = connectors.as_mut_ptr() as u64;
        let mut crtcs = vec![0u32; res.count_crtcs as usize];
        res.crtc_id_ptr = crtcs.as_mut_ptr() as u64;
        ioctl(fd, 0xa0, &mut res)?;

        let mut chosen = None;
        for &cid in &connectors {
            let mut conn = GetConnector {
                connector_id: cid,
                ..Default::default()
            };
            ioctl(fd, 0xa7, &mut conn)?; // MODE_GETCONNECTOR
            if conn.connection != 1 || conn.count_modes == 0 {
                continue;
            }
            let mut modes = vec![ModeInfo::default(); conn.count_modes as usize];
            conn.modes_ptr = modes.as_mut_ptr() as u64;
            ioctl(fd, 0xa7, &mut conn)?;
            let mut enc = GetEncoder {
                encoder_id: conn.encoder_id,
                ..Default::default()
            };
            ioctl(fd, 0xa6, &mut enc)?; // MODE_GETENCODER
            let crtc = if enc.crtc_id != 0 {
                enc.crtc_id
            } else {
                crtcs.first().copied().unwrap_or(0)
            };
            chosen = Some((cid, crtc, modes[0]));
            break;
        }
        let (connector_id, crtc_id, mode) = chosen
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "sin conector DRM conectado"))?;
        let (width, height) = (u32::from(mode.hdisplay), u32::from(mode.vdisplay));

        let mut dumb = CreateDumb {
            width,
            height,
            bpp: 32,
            ..Default::default()
        };
        ioctl(fd, 0xb2, &mut dumb)?; // MODE_CREATE_DUMB
        let mut fb = AddFb {
            width,
            height,
            pitch: dumb.pitch,
            bpp: 32,
            depth: 24,
            handle: dumb.handle,
            fb_id: 0,
        };
        ioctl(fd, 0xae, &mut fb)?; // MODE_ADDFB
        let mut map_req = MapDumb {
            handle: dumb.handle,
            ..Default::default()
        };
        ioctl(fd, 0xb3, &mut map_req)?; // MODE_MAP_DUMB
                                        // SAFETY: offset devuelto por el kernel para este dumb buffer.
        let map = unsafe {
            libc::mmap(
                core::ptr::null_mut(),
                dumb.size as usize,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                fd,
                map_req.offset as libc::off_t,
            )
        };
        if map == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        let mut conn_ids = [connector_id];
        let mut set = SetCrtc {
            set_connectors_ptr: conn_ids.as_mut_ptr() as u64,
            count_connectors: 1,
            crtc_id,
            fb_id: fb.fb_id,
            mode_valid: 1,
            mode,
            ..Default::default()
        };
        ioctl(fd, 0xa2, &mut set)?; // MODE_SETCRTC
        Ok(Self {
            file,
            width,
            height,
            pitch: dumb.pitch,
            map: map.cast(),
            map_len: dumb.size as usize,
        })
    }
}

impl Drop for DrmDisplay {
    fn drop(&mut self) {
        // SAFETY: map/map_len vienen de mmap en open.
        unsafe { libc::munmap(self.map.cast(), self.map_len) };
        let _ = &self.file;
    }
}

impl Display for DrmDisplay {
    type Error = io::Error;
    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }
    fn set_rotation(&mut self, _rotation: Rotation) -> Result<(), Self::Error> {
        Ok(())
    }
    fn flush(&mut self, fb: &mut Framebuffer) -> Result<(), Self::Error> {
        let Some(d) = fb.take_dirty() else {
            return Ok(());
        };
        for y in d.y..d.y + d.h {
            for x in d.x..d.x + d.w {
                let c = fb.get_phys(x, y);
                let off = y as usize * self.pitch as usize + x as usize * 4;
                if off + 4 <= self.map_len {
                    // SAFETY: off acotado por map_len; XRGB8888 LE.
                    unsafe {
                        let p = self.map.add(off);
                        *p = c.b;
                        *p.add(1) = c.g;
                        *p.add(2) = c.r;
                        *p.add(3) = 255;
                    }
                }
            }
        }
        Ok(())
    }
}
