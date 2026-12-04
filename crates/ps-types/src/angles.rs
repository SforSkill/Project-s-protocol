//! View angles and direction conventions (Y-up, yaw 0 = −Z, degrees).

use crate::detmath::DetMath;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// View angles in degrees.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct ViewAngles {
    /// Positive looks up, clamped to ±89°.
    pub pitch: f32,
    /// Positive turns left; kept in (−180, 180].
    pub yaw: f32,
}

pub const MAX_PITCH: f32 = 89.0;

impl ViewAngles {
    pub fn new(pitch: f32, yaw: f32) -> Self {
        Self { pitch, yaw }.normalized()
    }

    pub fn normalized(self) -> Self {
        Self {
            pitch: self.pitch.clamp(-MAX_PITCH, MAX_PITCH),
            yaw: wrap_degrees(self.yaw),
        }
    }

    pub fn forward(&self) -> Vec3 {
        angles_to_forward(self.pitch, self.yaw)
    }

    /// Horizontal right vector.
    pub fn right_flat(&self) -> Vec3 {
        let y = self.yaw.to_radians();
        Vec3::new(y.det_cos(), 0.0, -y.det_sin())
    }

    /// Horizontal forward vector.
    pub fn forward_flat(&self) -> Vec3 {
        let y = self.yaw.to_radians();
        Vec3::new(-y.det_sin(), 0.0, -y.det_cos())
    }

    /// Shortest interpolation (yaw wraps).
    pub fn lerp(self, other: ViewAngles, t: f32) -> ViewAngles {
        let dy = wrap_degrees(other.yaw - self.yaw);
        ViewAngles {
            pitch: self.pitch + (other.pitch - self.pitch) * t,
            yaw: wrap_degrees(self.yaw + dy * t),
        }
    }
}

/// Wraps an angle in degrees to (−180, 180].
pub fn wrap_degrees(a: f32) -> f32 {
    let mut r = a % 360.0;
    if r > 180.0 {
        r -= 360.0;
    } else if r <= -180.0 {
        r += 360.0;
    }
    r
}

/// Unit direction for (pitch, yaw) in degrees.
pub fn angles_to_forward(pitch: f32, yaw: f32) -> Vec3 {
    let p = pitch.to_radians();
    let y = yaw.to_radians();
    Vec3::new(
        -y.det_sin() * p.det_cos(),
        p.det_sin(),
        -y.det_cos() * p.det_cos(),
    )
}

/// (pitch, yaw) in degrees of a direction.
pub fn forward_to_angles(dir: Vec3) -> ViewAngles {
    let d = dir.normalize_or(Vec3::NEG_Z);
    let pitch = d.y.clamp(-1.0, 1.0).det_asin().to_degrees();
    let yaw = (-d.x).det_atan2(-d.z).to_degrees();
    ViewAngles { pitch, yaw }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_conventions() {
        assert!(angles_to_forward(0.0, 0.0).abs_diff_eq(Vec3::NEG_Z, 1e-6));
        assert!(angles_to_forward(0.0, 90.0).abs_diff_eq(Vec3::NEG_X, 1e-6));
        assert!(angles_to_forward(90.0, 0.0).abs_diff_eq(Vec3::Y, 1e-6));
        let a = ViewAngles::new(10.0, 37.0);
        let back = forward_to_angles(a.forward());
        assert!((back.pitch - 10.0).abs() < 1e-3 && (back.yaw - 37.0).abs() < 1e-3);
    }

    #[test]
    fn right_is_perpendicular_and_to_the_right() {
        let a = ViewAngles::new(0.0, 0.0);
        assert!(a.right_flat().abs_diff_eq(Vec3::X, 1e-6));
        for yaw in [-170.0f32, -45.0, 12.0, 133.0] {
            let v = ViewAngles::new(0.0, yaw);
            assert!(v.right_flat().dot(v.forward_flat()).abs() < 1e-6);
            // right = forward × up
            assert!(
                v.forward_flat()
                    .cross(Vec3::Y)
                    .abs_diff_eq(v.right_flat(), 1e-5)
            );
        }
    }

    #[test]
    fn wrap() {
        assert_eq!(wrap_degrees(190.0), -170.0);
        assert_eq!(wrap_degrees(-180.0), 180.0);
        assert_eq!(wrap_degrees(540.0), 180.0);
    }
}
