//! Matemática `f32` portable `std`/`no_std`.

#[inline]
pub fn sinf(x: f32) -> f32 {
    #[cfg(feature = "std")]
    {
        x.sin()
    }
    #[cfg(not(feature = "std"))]
    {
        // Pure-f32 range reduction + 5th-order odd polynomial on [-pi, pi] (no f64 promotion).
        let turns = x * (0.5 * core::f32::consts::FRAC_1_PI);
        if turns.abs() >= 1_048_576.0 {
            return libm::sinf(x);
        }
        let trunc = turns as i32;
        let nearest = trunc
            + if (turns - trunc as f32) >= 0.5 {
                1
            } else if (turns - trunc as f32) <= -0.5 {
                -1
            } else {
                0
            };
        let mut r = (turns - nearest as f32) * core::f32::consts::TAU;
        // Fold into [-pi/2, pi/2] via sin(pi - r) = sin(r)
        if r > core::f32::consts::FRAC_PI_2 {
            r = core::f32::consts::PI - r;
        } else if r < -core::f32::consts::FRAC_PI_2 {
            r = -core::f32::consts::PI - r;
        }
        let r2 = r * r;
        r * (1.0 + r2 * (-0.166_666_67 + r2 * (0.008_333_334 - r2 * 0.000_198_412_7)))
    }
}

#[inline]
pub fn cosf(x: f32) -> f32 {
    #[cfg(feature = "std")]
    {
        x.cos()
    }
    #[cfg(not(feature = "std"))]
    {
        libm::cosf(x)
    }
}

#[inline]
pub fn expf(x: f32) -> f32 {
    #[cfg(feature = "std")]
    {
        x.exp()
    }
    #[cfg(not(feature = "std"))]
    {
        libm::expf(x)
    }
}

#[inline]
pub fn powf(x: f32, y: f32) -> f32 {
    #[cfg(feature = "std")]
    {
        x.powf(y)
    }
    #[cfg(not(feature = "std"))]
    {
        if y == 0.0 {
            1.0
        } else if x == 2.0 {
            crate::pitch_envelope::fast_exp2(y)
        } else {
            libm::powf(x, y)
        }
    }
}

#[inline]
// `libm::floorf` under `not(feature = "std")` is not `const fn`.
#[allow(clippy::missing_const_for_fn)]
pub fn floorf(x: f32) -> f32 {
    #[cfg(feature = "std")]
    {
        x.floor()
    }
    #[cfg(not(feature = "std"))]
    {
        if x.abs() >= 2_147_483_520.0 {
            return libm::floorf(x);
        }
        let trunc = x as i32;
        (trunc - i32::from((trunc as f32) > x)) as f32
    }
}

#[inline]
pub fn sqrtf(x: f32) -> f32 {
    #[cfg(feature = "std")]
    {
        x.sqrt()
    }
    #[cfg(not(feature = "std"))]
    {
        libm::sqrtf(x)
    }
}

#[inline]
pub fn lnf(x: f32) -> f32 {
    #[cfg(feature = "std")]
    {
        x.ln()
    }
    #[cfg(not(feature = "std"))]
    {
        libm::logf(x)
    }
}

#[inline]
pub fn exp2f(x: f32) -> f32 {
    #[cfg(feature = "std")]
    {
        x.exp2()
    }
    #[cfg(not(feature = "std"))]
    {
        libm::exp2f(x)
    }
}
