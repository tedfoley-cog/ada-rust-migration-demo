/// Tactical data-link message definitions.
///
/// Models a simplified subset of Link-16-style J-series messages
/// used for track dissemination between command nodes.

use crate::track_types::{IffCode, TrackId, TrackQuality};

/// J-series message identifiers (simplified subset).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JMessageId {
    /// Indirect PPLI (Precise Participant Location)
    J2_0,
    /// Reference point
    J3_0,
    /// Air track
    J3_2,
    /// Surface track
    J3_3,
    /// Land track
    J3_5,
    /// Track management (drop / transfer)
    J7_0,
    /// Track quality report
    J7_1,
}

/// Fixed-point position encoding (simulates the 14-bit fields
/// used in actual Link-16 words). Range: -8192..=8191.
pub type LinkPosition = i16;

/// Fixed-point velocity encoding (simulates the 10-bit fields).
/// Range: -1024..=1023.
pub type LinkVelocity = i16;

/// Link position limits.
pub const LINK_POSITION_MIN: i16 = -8192;
pub const LINK_POSITION_MAX: i16 = 8191;

/// Link velocity limits.
pub const LINK_VELOCITY_MIN: i16 = -1024;
pub const LINK_VELOCITY_MAX: i16 = 1023;

/// A Link-16 style track message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackMessage {
    pub msg_id: JMessageId,
    pub track: TrackId,
    pub identity: IffCode,
    pub lat: LinkPosition,
    pub lon: LinkPosition,
    pub alt: LinkPosition,
    pub speed: LinkVelocity,
    pub heading: LinkVelocity,
    pub quality: TrackQuality,
}

impl Default for TrackMessage {
    fn default() -> Self {
        Self {
            msg_id: JMessageId::J3_2,
            track: 0,
            identity: IffCode::Pending,
            lat: 0,
            lon: 0,
            alt: 0,
            speed: 0,
            heading: 0,
            quality: 0,
        }
    }
}

/// Maximum messages in an outgoing buffer.
pub const MAX_MESSAGES: usize = 64;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_track_message() {
        let msg = TrackMessage::default();
        assert_eq!(msg.msg_id, JMessageId::J3_2);
        assert_eq!(msg.track, 0);
        assert_eq!(msg.identity, IffCode::Pending);
        assert_eq!(msg.lat, 0);
        assert_eq!(msg.lon, 0);
        assert_eq!(msg.alt, 0);
        assert_eq!(msg.speed, 0);
        assert_eq!(msg.heading, 0);
        assert_eq!(msg.quality, 0);
    }

    #[test]
    fn test_j_message_id_equality() {
        assert_eq!(JMessageId::J3_2, JMessageId::J3_2);
        assert_ne!(JMessageId::J3_2, JMessageId::J3_3);
    }

    #[test]
    fn test_link_position_range() {
        assert_eq!(LINK_POSITION_MIN, -8192);
        assert_eq!(LINK_POSITION_MAX, 8191);
    }

    #[test]
    fn test_link_velocity_range() {
        assert_eq!(LINK_VELOCITY_MIN, -1024);
        assert_eq!(LINK_VELOCITY_MAX, 1023);
    }

    #[test]
    fn test_max_messages() {
        assert_eq!(MAX_MESSAGES, 64);
    }

    #[test]
    fn test_track_message_custom_values() {
        let msg = TrackMessage {
            msg_id: JMessageId::J3_5,
            track: 100,
            identity: IffCode::Hostile,
            lat: 4000,
            lon: -3000,
            alt: 500,
            speed: 200,
            heading: -100,
            quality: 75,
        };
        assert_eq!(msg.msg_id, JMessageId::J3_5);
        assert_eq!(msg.track, 100);
        assert_eq!(msg.lat, 4000);
        assert_eq!(msg.quality, 75);
    }
}
