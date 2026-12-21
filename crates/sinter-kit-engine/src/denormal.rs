//! Protección contra números *denormales* (subnormales) en el hilo de audio.
//!
//! [`enable_flush_to_zero`] activa a nivel de FPU el modo "Flush-To-Zero" (FTZ) /
//! "Denormals-Are-Zero" (DAZ): cualquier resultado denormal se redondea a `0.0`
//! en hardware, sin coste de rama en el código DSP. Es por hilo: debe llamarse
//! desde el hilo de audio real.

/// Activa FTZ/DAZ en la FPU del hilo actual. Idempotente y sin asignaciones.
#[allow(unsafe_code)]
#[inline(always)]
pub fn enable_flush_to_zero() {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: `stmxcsr`/`ldmxcsr` leen y escriben el registro MXCSR del hilo
    // actual activando solo los bits estándar FTZ (15) y DAZ (6) sobre una
    // variable local válida en pila.
    unsafe {
        use std::arch::asm;
        const FTZ_DAZ: u32 = (1 << 15) | (1 << 6);
        let mut mxcsr: u32 = 0;
        asm!("stmxcsr [{0}]", in(reg) &mut mxcsr);
        mxcsr |= FTZ_DAZ;
        asm!("ldmxcsr [{0}]", in(reg) &mxcsr);
    }

    #[cfg(target_arch = "aarch64")]
    // SAFETY: `mrs`/`msr fpcr` leen y escriben el registro FPCR del hilo actual
    // activando solo el bit estándar FZ (24) para escalar y NEON.
    unsafe {
        use std::arch::asm;
        let mut fpcr: u64;
        asm!("mrs {0}, fpcr", out(reg) fpcr);
        fpcr |= 1 << 24;
        asm!("msr fpcr, {0}", in(reg) fpcr);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn does_not_panic_on_current_platform() {
        enable_flush_to_zero();
        enable_flush_to_zero();
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn actually_flushes_denormals_to_zero() {
        enable_flush_to_zero();
        let tiny = f32::MIN_POSITIVE / 4.0;
        assert!(tiny != 0.0 && !tiny.is_normal());
        let result = std::hint::black_box(tiny) * std::hint::black_box(0.5_f32);
        assert_eq!(result, 0.0);
    }
}
