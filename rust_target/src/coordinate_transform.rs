/// WGS-84 geodetic <-> ECEF <-> local ENU coordinate transformations.
///
/// Implements the standard geodetic-to-ECEF and ECEF-to-ENU
/// transformations per NGA.STND.0036_1.0.0_WGS84.

use crate::coordinate_types::{EcefPosition, EnuPosition, GeodeticPosition, WGS84_A, WGS84_E2};

/// Convert geodetic (lat, lon, alt) to Earth-Centered Earth-Fixed.
pub fn geodetic_to_ecef(pos: &GeodeticPosition) -> EcefPosition {
    let sin_lat = pos.latitude.sin();
    let cos_lat = pos.latitude.cos();
    let sin_lon = pos.longitude.sin();
    let cos_lon = pos.longitude.cos();

    let n = WGS84_A / (1.0 - WGS84_E2 * sin_lat * sin_lat).sqrt();
    let alt = pos.altitude;

    EcefPosition {
        x: (n + alt) * cos_lat * cos_lon,
        y: (n + alt) * cos_lat * sin_lon,
        z: (n * (1.0 - WGS84_E2) + alt) * sin_lat,
    }
}

/// Convert ECEF to local East-North-Up relative to a reference point.
pub fn ecef_to_enu(pos: &EcefPosition, reference: &GeodeticPosition) -> EnuPosition {
    let ref_ecef = geodetic_to_ecef(reference);

    let dx = pos.x - ref_ecef.x;
    let dy = pos.y - ref_ecef.y;
    let dz = pos.z - ref_ecef.z;

    let sin_lat = reference.latitude.sin();
    let cos_lat = reference.latitude.cos();
    let sin_lon = reference.longitude.sin();
    let cos_lon = reference.longitude.cos();

    let east = -sin_lon * dx + cos_lon * dy;
    let north = -sin_lat * cos_lon * dx - sin_lat * sin_lon * dy + cos_lat * dz;
    let up = cos_lat * cos_lon * dx + cos_lat * sin_lon * dy + sin_lat * dz;

    EnuPosition { east, north, up }
}

/// Convenience: geodetic directly to local ENU.
pub fn geodetic_to_enu(pos: &GeodeticPosition, reference: &GeodeticPosition) -> EnuPosition {
    ecef_to_enu(&geodetic_to_ecef(pos), reference)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_geodetic_to_ecef_equator_prime_meridian() {
        let pos = GeodeticPosition {
            latitude: 0.0,
            longitude: 0.0,
            altitude: 0.0,
        };
        let ecef = geodetic_to_ecef(&pos);
        assert!((ecef.x - WGS84_A).abs() < 1.0);
        assert!(ecef.y.abs() < 1e-6);
        assert!(ecef.z.abs() < 1e-6);
    }

    #[test]
    fn test_geodetic_to_ecef_north_pole() {
        let pos = GeodeticPosition {
            latitude: std::f64::consts::FRAC_PI_2,
            longitude: 0.0,
            altitude: 0.0,
        };
        let ecef = geodetic_to_ecef(&pos);
        assert!(ecef.x.abs() < 1e-3);
        assert!(ecef.y.abs() < 1e-3);
        let b = WGS84_A * (1.0 - WGS84_E2).sqrt();
        assert!((ecef.z - b).abs() < 1.0);
    }

    #[test]
    fn test_geodetic_to_ecef_with_altitude() {
        let pos = GeodeticPosition {
            latitude: 0.0,
            longitude: 0.0,
            altitude: 1000.0,
        };
        let ecef = geodetic_to_ecef(&pos);
        assert!((ecef.x - (WGS84_A + 1000.0)).abs() < 1.0);
    }

    #[test]
    fn test_ecef_to_enu_same_point_is_origin() {
        let reference = GeodeticPosition {
            latitude: 0.7,
            longitude: -1.2,
            altitude: 100.0,
        };
        let ecef = geodetic_to_ecef(&reference);
        let enu = ecef_to_enu(&ecef, &reference);
        assert!(enu.east.abs() < 1e-6);
        assert!(enu.north.abs() < 1e-6);
        assert!(enu.up.abs() < 1e-6);
    }

    #[test]
    fn test_geodetic_to_enu_same_point() {
        let reference = GeodeticPosition {
            latitude: 0.5,
            longitude: 1.0,
            altitude: 0.0,
        };
        let enu = geodetic_to_enu(&reference, &reference);
        assert!(enu.east.abs() < 1e-6);
        assert!(enu.north.abs() < 1e-6);
        assert!(enu.up.abs() < 1e-6);
    }

    #[test]
    fn test_geodetic_to_enu_offset_point() {
        let reference = GeodeticPosition {
            latitude: 0.0,
            longitude: 0.0,
            altitude: 0.0,
        };
        let target = GeodeticPosition {
            latitude: 0.0,
            longitude: 0.0,
            altitude: 500.0,
        };
        let enu = geodetic_to_enu(&target, &reference);
        assert!(enu.east.abs() < 1e-3);
        assert!(enu.north.abs() < 1e-3);
        assert!((enu.up - 500.0).abs() < 1.0);
    }
}
