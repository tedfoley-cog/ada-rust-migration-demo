/// Encodes `TrackRecord`s into Link-16 style `TrackMessage`s
/// for data-link transmission.

use crate::message_types::{
    JMessageId, LinkPosition, LinkVelocity, TrackMessage, LINK_POSITION_MAX, LINK_POSITION_MIN,
    LINK_VELOCITY_MAX, LINK_VELOCITY_MIN,
};
use crate::track_types::{Meters, MetersPerSecond, TrackRecord};

/// Meters per LSB in the Link-16 position field.
const POSITION_SCALE: f64 = 0.2;

/// Meters per second per knot (1 knot = 0.514444 m/s).
const VELOCITY_SCALE: f64 = 0.514_444;

/// Map a metric position to the 14-bit Link-16 encoding.
pub fn quantize_position(value: Meters) -> LinkPosition {
    let scaled = value / POSITION_SCALE;
    if scaled > LINK_POSITION_MAX as f64 {
        LINK_POSITION_MAX
    } else if scaled < LINK_POSITION_MIN as f64 {
        LINK_POSITION_MIN
    } else {
        scaled.round() as LinkPosition
    }
}

/// Map a metric velocity to the 10-bit Link-16 encoding.
pub fn quantize_velocity(value: MetersPerSecond) -> LinkVelocity {
    let knots = value / VELOCITY_SCALE;
    if knots > LINK_VELOCITY_MAX as f64 {
        LINK_VELOCITY_MAX
    } else if knots < LINK_VELOCITY_MIN as f64 {
        LINK_VELOCITY_MIN
    } else {
        knots.round() as LinkVelocity
    }
}

/// Choose the appropriate J-series message type based on the
/// track's altitude and velocity profile.
pub fn select_message_id(track: &TrackRecord) -> JMessageId {
    let alt = track.state.z;
    let spd_sq = track.state.vx * track.state.vx + track.state.vy * track.state.vy;

    if alt > 100.0 {
        JMessageId::J3_2 // Air track
    } else if spd_sq < 1.0 {
        JMessageId::J3_5 // Land track
    } else {
        JMessageId::J3_3 // Surface track
    }
}

/// Convert a `TrackRecord` to a Link-16 track message.
pub fn encode(track: &TrackRecord) -> TrackMessage {
    TrackMessage {
        msg_id: select_message_id(track),
        track: track.id,
        identity: track.identity,
        lat: quantize_position(track.state.y),
        lon: quantize_position(track.state.x),
        alt: quantize_position(track.state.z),
        speed: quantize_velocity(track.state.vx),
        heading: quantize_velocity(track.state.vy),
        quality: track.quality,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message_types::JMessageId;
    use crate::track_types::{IffCode, KinematicState, ThreatLevel, TrackRecord};

    fn make_track_with_state(x: f64, y: f64, z: f64, vx: f64, vy: f64) -> TrackRecord {
        TrackRecord {
            id: 1,
            source: 1,
            identity: IffCode::Friendly,
            threat: ThreatLevel::None,
            quality: 80,
            state: KinematicState {
                x,
                y,
                z,
                vx,
                vy,
                vz: 0.0,
            },
            last_update: 0.0,
        }
    }

    #[test]
    fn test_quantize_position_zero() {
        assert_eq!(quantize_position(0.0), 0);
    }

    #[test]
    fn test_quantize_position_positive() {
        assert_eq!(quantize_position(1.0), 5); // 1.0 / 0.2 = 5
    }

    #[test]
    fn test_quantize_position_clamp_high() {
        assert_eq!(quantize_position(100_000.0), LINK_POSITION_MAX);
    }

    #[test]
    fn test_quantize_position_clamp_low() {
        assert_eq!(quantize_position(-100_000.0), LINK_POSITION_MIN);
    }

    #[test]
    fn test_quantize_velocity_zero() {
        assert_eq!(quantize_velocity(0.0), 0);
    }

    #[test]
    fn test_quantize_velocity_one_knot() {
        assert_eq!(quantize_velocity(VELOCITY_SCALE), 1);
    }

    #[test]
    fn test_quantize_velocity_clamp_high() {
        assert_eq!(quantize_velocity(100_000.0), LINK_VELOCITY_MAX);
    }

    #[test]
    fn test_select_message_id_air() {
        let t = make_track_with_state(0.0, 0.0, 500.0, 100.0, 50.0);
        assert_eq!(select_message_id(&t), JMessageId::J3_2);
    }

    #[test]
    fn test_select_message_id_land() {
        let t = make_track_with_state(0.0, 0.0, 0.0, 0.0, 0.0);
        assert_eq!(select_message_id(&t), JMessageId::J3_5);
    }

    #[test]
    fn test_select_message_id_surface() {
        let t = make_track_with_state(0.0, 0.0, 50.0, 10.0, 10.0);
        assert_eq!(select_message_id(&t), JMessageId::J3_3);
    }

    #[test]
    fn test_encode_preserves_identity_fields() {
        let t = make_track_with_state(100.0, 200.0, 500.0, 50.0, 25.0);
        let msg = encode(&t);
        assert_eq!(msg.track, t.id);
        assert_eq!(msg.identity, t.identity);
        assert_eq!(msg.quality, t.quality);
        assert_eq!(msg.msg_id, JMessageId::J3_2);
    }

    #[test]
    fn test_encode_quantizes_position() {
        let t = make_track_with_state(10.0, 20.0, 500.0, 0.0, 0.0);
        let msg = encode(&t);
        assert_eq!(msg.lon, 50);  // 10.0 / 0.2
        assert_eq!(msg.lat, 100); // 20.0 / 0.2
    }
}
