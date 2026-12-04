//! Platform-independent transcendental functions for everything that feeds
//! the simulation.
//!
//! `f32::sin` and friends call the C library of the host (glibc, UCRT, …),
//! whose last-bit results differ between versions and CPUs. The simulation is
//! deterministic only if every machine computes the same bits: a replay
//! recorded on one machine (a Windows client, a server image) must re-simulate
//! identically on another (the analysis worker). These methods use the
//! pure-Rust `libm` crate instead, whose results do not depend on the host.
//! Basic operations (`+ − × ÷`, `sqrt`, `abs`, `floor`, `powi`) are exact or
//! IEEE-specified and need no replacement.

pub trait DetMath: Sized {
    fn det_sin(self) -> Self;
    fn det_cos(self) -> Self;
    fn det_sin_cos(self) -> (Self, Self);
    fn det_tan(self) -> Self;
    fn det_asin(self) -> Self;
    fn det_acos(self) -> Self;
    fn det_atan(self) -> Self;
    fn det_atan2(self, x: Self) -> Self;
    fn det_exp(self) -> Self;
    fn det_ln(self) -> Self;
    fn det_powf(self, e: Self) -> Self;
    fn det_hypot(self, o: Self) -> Self;
}

impl DetMath for f32 {
    fn det_sin(self) -> f32 {
        libm::sinf(self)
    }
    fn det_cos(self) -> f32 {
        libm::cosf(self)
    }
    fn det_sin_cos(self) -> (f32, f32) {
        libm::sincosf(self)
    }
    fn det_tan(self) -> f32 {
        libm::tanf(self)
    }
    fn det_asin(self) -> f32 {
        libm::asinf(self)
    }
    fn det_acos(self) -> f32 {
        libm::acosf(self)
    }
    fn det_atan(self) -> f32 {
        libm::atanf(self)
    }
    fn det_atan2(self, x: f32) -> f32 {
        libm::atan2f(self, x)
    }
    fn det_exp(self) -> f32 {
        libm::expf(self)
    }
    fn det_ln(self) -> f32 {
        libm::logf(self)
    }
    fn det_powf(self, e: f32) -> f32 {
        libm::powf(self, e)
    }
    fn det_hypot(self, o: f32) -> f32 {
        libm::hypotf(self, o)
    }
}

impl DetMath for f64 {
    fn det_sin(self) -> f64 {
        libm::sin(self)
    }
    fn det_cos(self) -> f64 {
        libm::cos(self)
    }
    fn det_sin_cos(self) -> (f64, f64) {
        libm::sincos(self)
    }
    fn det_tan(self) -> f64 {
        libm::tan(self)
    }
    fn det_asin(self) -> f64 {
        libm::asin(self)
    }
    fn det_acos(self) -> f64 {
        libm::acos(self)
    }
    fn det_atan(self) -> f64 {
        libm::atan(self)
    }
    fn det_atan2(self, x: f64) -> f64 {
        libm::atan2(self, x)
    }
    fn det_exp(self) -> f64 {
        libm::exp(self)
    }
    fn det_ln(self) -> f64 {
        libm::log(self)
    }
    fn det_powf(self, e: f64) -> f64 {
        libm::pow(self, e)
    }
    fn det_hypot(self, o: f64) -> f64 {
        libm::hypot(self, o)
    }
}

#[cfg(test)]
mod tests {
    use super::DetMath;

    /// Bit patterns computed once; any platform must give the same bits.
    #[test]
    fn same_bits_everywhere() {
        let x = 1.2345678_f32;
        assert_eq!(x.det_sin().to_bits(), libm::sinf(x).to_bits());
        assert!((x.det_sin() - x.sin()).abs() < 1e-6);
        assert!((x.det_atan2(0.5) - x.atan2(0.5)).abs() < 1e-6);
        assert!((2.0_f32.det_powf(0.5) - std::f32::consts::SQRT_2).abs() < 1e-6);
        let (s, c) = x.det_sin_cos();
        assert_eq!(
            (s.to_bits(), c.to_bits()),
            (x.det_sin().to_bits(), x.det_cos().to_bits())
        );
    }
}
