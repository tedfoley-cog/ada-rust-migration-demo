/// Sensor-to-track association engine.
///
/// Uses a nearest-neighbour gate (distance + velocity residual) to
/// decide whether an incoming sensor report correlates with an
/// existing track. If no gate is satisfied, the report seeds a
/// new tentative track.

use crate::track_types::{KinematicState, Meters, MetersPerSecond, TrackIndex, TrackRecord};
use crate::track_store::TrackStore;

/// Position gate threshold in meters.
pub const POSITION_GATE: Meters = 500.0;

/// Velocity gate threshold in meters per second.
pub const VELOCITY_GATE: MetersPerSecond = 50.0;

/// Result of a correlation attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorrelationResult {
    /// Matched an existing track at the returned slot.
    Correlated,
    /// No match — a new track was inserted at the returned slot.
    NewTrack,
    /// No match and the store is full.
    GateFailed,
}

/// Euclidean distance in 3-D position space.
pub fn distance(a: &KinematicState, b: &KinematicState) -> f64 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    let dz = a.z - b.z;
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Magnitude of the velocity difference vector.
pub fn velocity_residual(a: &KinematicState, b: &KinematicState) -> f64 {
    let dvx = a.vx - b.vx;
    let dvy = a.vy - b.vy;
    let dvz = a.vz - b.vz;
    (dvx * dvx + dvy * dvy + dvz * dvz).sqrt()
}

/// Attempt to correlate `report` against all active tracks in the store.
pub fn correlate(
    report: &TrackRecord,
    store: &mut TrackStore,
) -> (CorrelationResult, TrackIndex) {
    let mut best_dist = f64::MAX;
    let mut best_slot: TrackIndex = 0;
    let mut found = false;

    for i in 0..crate::track_types::MAX_TRACKS {
        if store.is_occupied(i) {
            let existing = store.get(i);
            let d = distance(&report.state, &existing.state);
            let v = velocity_residual(&report.state, &existing.state);

            if d < POSITION_GATE && v < VELOCITY_GATE && d < best_dist {
                best_dist = d;
                best_slot = i;
                found = true;
            }
        }
    }

    if found {
        (CorrelationResult::Correlated, best_slot)
    } else {
        match store.insert(*report) {
            Some(slot) => (CorrelationResult::NewTrack, slot),
            None => (CorrelationResult::GateFailed, 0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track_types::{IffCode, ThreatLevel};

    fn make_state(x: f64, y: f64, z: f64, vx: f64, vy: f64, vz: f64) -> KinematicState {
        KinematicState {
            x,
            y,
            z,
            vx,
            vy,
            vz,
        }
    }

    fn make_report(id: u16, state: KinematicState) -> TrackRecord {
        TrackRecord {
            id,
            source: 1,
            identity: IffCode::Pending,
            threat: ThreatLevel::None,
            quality: 50,
            state,
            last_update: 0.0,
        }
    }

    #[test]
    fn test_distance_zero() {
        let s = make_state(100.0, 200.0, 300.0, 0.0, 0.0, 0.0);
        assert!((distance(&s, &s)).abs() < 1e-12);
    }

    #[test]
    fn test_distance_known() {
        let a = make_state(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        let b = make_state(3.0, 4.0, 0.0, 0.0, 0.0, 0.0);
        assert!((distance(&a, &b) - 5.0).abs() < 1e-12);
    }

    #[test]
    fn test_velocity_residual_zero() {
        let s = make_state(0.0, 0.0, 0.0, 10.0, 20.0, 30.0);
        assert!((velocity_residual(&s, &s)).abs() < 1e-12);
    }

    #[test]
    fn test_correlate_new_track_on_empty_store() {
        let mut store = TrackStore::new();
        let report = make_report(1, make_state(100.0, 200.0, 300.0, 10.0, 20.0, 0.0));
        let (result, _slot) = correlate(&report, &mut store);
        assert_eq!(result, CorrelationResult::NewTrack);
        assert_eq!(store.active_count(), 1);
    }

    #[test]
    fn test_correlate_matches_nearby_track() {
        let mut store = TrackStore::new();
        let existing = make_report(1, make_state(100.0, 200.0, 300.0, 10.0, 20.0, 0.0));
        store.insert(existing).unwrap();

        let report = make_report(2, make_state(110.0, 210.0, 305.0, 12.0, 21.0, 0.0));
        let (result, _slot) = correlate(&report, &mut store);
        assert_eq!(result, CorrelationResult::Correlated);
    }

    #[test]
    fn test_correlate_no_match_outside_gate() {
        let mut store = TrackStore::new();
        let existing = make_report(1, make_state(0.0, 0.0, 0.0, 0.0, 0.0, 0.0));
        store.insert(existing).unwrap();

        let report = make_report(2, make_state(1000.0, 1000.0, 1000.0, 0.0, 0.0, 0.0));
        let (result, _slot) = correlate(&report, &mut store);
        assert_eq!(result, CorrelationResult::NewTrack);
        assert_eq!(store.active_count(), 2);
    }
}
