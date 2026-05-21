/// Common mathematical utilities for the Track Management Subsystem.
///
/// Provides clamping, normalization, and angular arithmetic used
/// across multiple modules.

use crate::track_types::{Meters, MetersPerSecond, Radians};

/// Pi constant.
pub const PI: f64 = std::f64::consts::PI;

/// Restrict `value` to the range `[lo, hi]`.
pub fn clamp(value: f64, lo: f64, hi: f64) -> f64 {
    if value < lo {
        lo
    } else if value > hi {
        hi
    } else {
        value
    }
}

/// Wrap an angle to the range (-Pi, Pi].
pub fn normalize_angle(angle: Radians) -> Radians {
    let mut a = angle;
    while a > PI {
        a -= 2.0 * PI;
    }
    while a <= -PI {
        a += 2.0 * PI;
    }
    a
}

/// Convert degrees to radians.
pub fn degrees_to_radians(deg: f64) -> Radians {
    deg * PI / 180.0
}

/// Convert radians to degrees.
pub fn radians_to_degrees(rad: Radians) -> f64 {
    rad * 180.0 / PI
}

/// Compute the bearing from north (clockwise positive) given
/// east (`dx`) and north (`dy`) displacement components.
pub fn heading(dx: Meters, dy: Meters) -> Radians {
    normalize_angle(dx.atan2(dy))
}

/// Magnitude of 2-D velocity vector.
pub fn speed(vx: MetersPerSecond, vy: MetersPerSecond) -> MetersPerSecond {
    (vx * vx + vy * vy).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clamp_within_range() {
        assert_eq!(clamp(5.0, 0.0, 10.0), 5.0);
    }

    #[test]
    fn test_clamp_below() {
        assert_eq!(clamp(-1.0, 0.0, 10.0), 0.0);
    }

    #[test]
    fn test_clamp_above() {
        assert_eq!(clamp(15.0, 0.0, 10.0), 10.0);
    }

    #[test]
    fn test_normalize_angle_within_range() {
        let a = normalize_angle(1.0);
        assert!((a - 1.0).abs() < 1e-12);
    }

    #[test]
    fn test_normalize_angle_wraps_positive() {
        let a = normalize_angle(4.0 * PI);
        assert!(a.abs() < 1e-10);
    }

    #[test]
    fn test_normalize_angle_wraps_negative() {
        let a = normalize_angle(-3.0 * PI);
        assert!((a - PI).abs() < 1e-10);
    }

    #[test]
    fn test_degrees_to_radians() {
        let r = degrees_to_radians(180.0);
        assert!((r - PI).abs() < 1e-12);
    }

    #[test]
    fn test_radians_to_degrees() {
        let d = radians_to_degrees(PI);
        assert!((d - 180.0).abs() < 1e-12);
    }

    #[test]
    fn test_roundtrip_angle_conversion() {
        let deg = 45.0;
        let result = radians_to_degrees(degrees_to_radians(deg));
        assert!((result - deg).abs() < 1e-12);
    }

    #[test]
    fn test_heading_north() {
        let h = heading(0.0, 100.0);
        assert!(h.abs() < 1e-12);
    }

    #[test]
    fn test_heading_east() {
        let h = heading(100.0, 0.0);
        assert!((h - PI / 2.0).abs() < 1e-12);
    }

    #[test]
    fn test_speed_zero() {
        assert_eq!(speed(0.0, 0.0), 0.0);
    }

    #[test]
    fn test_speed_3_4_5_triangle() {
        let s = speed(3.0, 4.0);
        assert!((s - 5.0).abs() < 1e-12);
    }

    #[test]
    fn test_speed_single_axis() {
        assert!((speed(10.0, 0.0) - 10.0).abs() < 1e-12);
        assert!((speed(0.0, 7.0) - 7.0).abs() < 1e-12);
    }
}
