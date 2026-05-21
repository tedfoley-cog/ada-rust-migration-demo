/// Geodetic, ECEF, and local ENU type definitions.
///
/// Reference: NGA.STND.0036_1.0.0_WGS84 (World Geodetic System 1984)
/// All angles are in radians; all distances in meters.

use crate::track_types::{Meters, Radians};

/// WGS-84 semi-major axis (meters).
pub const WGS84_A: f64 = 6_378_137.0;

/// WGS-84 flattening.
pub const WGS84_F: f64 = 1.0 / 298.257_223_563;

/// WGS-84 first eccentricity squared.
pub const WGS84_E2: f64 = 2.0 * WGS84_F - WGS84_F * WGS84_F;

/// Geodetic position (latitude, longitude, altitude).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeodeticPosition {
    /// Latitude (phi) in radians.
    pub latitude: Radians,
    /// Longitude (lambda) in radians.
    pub longitude: Radians,
    /// Height above WGS-84 ellipsoid in meters.
    pub altitude: Meters,
}

impl Default for GeodeticPosition {
    fn default() -> Self {
        Self {
            latitude: 0.0,
            longitude: 0.0,
            altitude: 0.0,
        }
    }
}

/// Earth-Centered Earth-Fixed position.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EcefPosition {
    pub x: Meters,
    pub y: Meters,
    pub z: Meters,
}

impl Default for EcefPosition {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}

/// Local East-North-Up position.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnuPosition {
    pub east: Meters,
    pub north: Meters,
    pub up: Meters,
}

impl Default for EnuPosition {
    fn default() -> Self {
        Self {
            east: 0.0,
            north: 0.0,
            up: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wgs84_constants() {
        assert!((WGS84_A - 6_378_137.0).abs() < 1e-6);
        assert!((WGS84_F - 1.0 / 298.257_223_563).abs() < 1e-15);
        let expected_e2 = 2.0 * WGS84_F - WGS84_F * WGS84_F;
        assert!((WGS84_E2 - expected_e2).abs() < 1e-15);
    }

    #[test]
    fn test_default_geodetic() {
        let g = GeodeticPosition::default();
        assert_eq!(g.latitude, 0.0);
        assert_eq!(g.longitude, 0.0);
        assert_eq!(g.altitude, 0.0);
    }

    #[test]
    fn test_default_ecef() {
        let e = EcefPosition::default();
        assert_eq!(e.x, 0.0);
        assert_eq!(e.y, 0.0);
        assert_eq!(e.z, 0.0);
    }

    #[test]
    fn test_default_enu() {
        let e = EnuPosition::default();
        assert_eq!(e.east, 0.0);
        assert_eq!(e.north, 0.0);
        assert_eq!(e.up, 0.0);
    }

    #[test]
    fn test_geodetic_custom_values() {
        let g = GeodeticPosition {
            latitude: 0.7853981633974483,
            longitude: -1.2566370614359172,
            altitude: 1000.0,
        };
        assert!((g.latitude - std::f64::consts::FRAC_PI_4).abs() < 1e-12);
        assert_eq!(g.altitude, 1000.0);
    }

    #[test]
    fn test_ecef_custom_values() {
        let e = EcefPosition {
            x: 1_000_000.0,
            y: 2_000_000.0,
            z: 3_000_000.0,
        };
        assert_eq!(e.x, 1_000_000.0);
        assert_eq!(e.y, 2_000_000.0);
        assert_eq!(e.z, 3_000_000.0);
    }
}
