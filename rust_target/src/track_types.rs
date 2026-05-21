//! Core type definitions for the Track Management Subsystem.
//!
//! All track records, enumerations, and constants used across
//! the system are declared here.

/// Unique numeric identifier assigned by the track store.
/// Zero is reserved as "no track".
pub type TrackId = u16;

/// Sentinel value representing "no track".
pub const NULL_TRACK: TrackId = 0;

/// Each contributing sensor is numbered 1..=256.
pub type SensorId = u16;

/// Identification-Friend-or-Foe result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IffCode {
    Pending,
    Hostile,
    Friendly,
    Neutral,
    Unknown,
}

/// Tactical threat assessment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ThreatLevel {
    None,
    Low,
    Medium,
    High,
    Critical,
}

/// Percentage confidence in the track solution (0..=100).
pub type TrackQuality = u8;

/// Values below this trigger track drop.
pub const DROP_THRESHOLD: TrackQuality = 10;

/// Distance in meters.
pub type Meters = f64;

/// Velocity in meters per second.
pub type MetersPerSecond = f64;

/// Angle in radians.
pub type Radians = f64;

/// Time in seconds.
pub type Seconds = f64;

/// Kinematic state in the local ENU frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KinematicState {
    /// East (ENU) position
    pub x: Meters,
    /// North (ENU) position
    pub y: Meters,
    /// Up (ENU) position
    pub z: Meters,
    /// East velocity
    pub vx: MetersPerSecond,
    /// North velocity
    pub vy: MetersPerSecond,
    /// Up velocity
    pub vz: MetersPerSecond,
}

impl Default for KinematicState {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
        }
    }
}

/// Primary track record containing identification, classification,
/// and kinematic data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackRecord {
    pub id: TrackId,
    pub source: SensorId,
    pub identity: IffCode,
    pub threat: ThreatLevel,
    pub quality: TrackQuality,
    pub state: KinematicState,
    pub last_update: Seconds,
}

impl Default for TrackRecord {
    fn default() -> Self {
        Self {
            id: NULL_TRACK,
            source: 1,
            identity: IffCode::Pending,
            threat: ThreatLevel::None,
            quality: 0,
            state: KinematicState::default(),
            last_update: 0.0,
        }
    }
}

/// Maximum number of simultaneous tracks.
pub const MAX_TRACKS: usize = 1024;

/// 1-based track index into the track array.
pub type TrackIndex = usize;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_kinematic_state() {
        let ks = KinematicState::default();
        assert_eq!(ks.x, 0.0);
        assert_eq!(ks.y, 0.0);
        assert_eq!(ks.z, 0.0);
        assert_eq!(ks.vx, 0.0);
        assert_eq!(ks.vy, 0.0);
        assert_eq!(ks.vz, 0.0);
    }

    #[test]
    fn test_default_track_record() {
        let tr = TrackRecord::default();
        assert_eq!(tr.id, NULL_TRACK);
        assert_eq!(tr.source, 1);
        assert_eq!(tr.identity, IffCode::Pending);
        assert_eq!(tr.threat, ThreatLevel::None);
        assert_eq!(tr.quality, 0);
        assert_eq!(tr.last_update, 0.0);
    }

    #[test]
    fn test_iff_code_equality() {
        assert_eq!(IffCode::Hostile, IffCode::Hostile);
        assert_ne!(IffCode::Hostile, IffCode::Friendly);
    }

    #[test]
    fn test_threat_level_ordering() {
        assert!(ThreatLevel::None < ThreatLevel::Low);
        assert!(ThreatLevel::Low < ThreatLevel::Medium);
        assert!(ThreatLevel::Medium < ThreatLevel::High);
        assert!(ThreatLevel::High < ThreatLevel::Critical);
    }

    #[test]
    fn test_drop_threshold() {
        assert_eq!(DROP_THRESHOLD, 10);
    }

    #[test]
    fn test_null_track_constant() {
        assert_eq!(NULL_TRACK, 0);
    }

    #[test]
    fn test_max_tracks() {
        assert_eq!(MAX_TRACKS, 1024);
    }

    #[test]
    fn test_track_record_with_custom_values() {
        let tr = TrackRecord {
            id: 42,
            source: 7,
            identity: IffCode::Friendly,
            threat: ThreatLevel::Low,
            quality: 85,
            state: KinematicState {
                x: 100.0,
                y: 200.0,
                z: 300.0,
                vx: 10.0,
                vy: 20.0,
                vz: 5.0,
            },
            last_update: 1.5,
        };
        assert_eq!(tr.id, 42);
        assert_eq!(tr.source, 7);
        assert_eq!(tr.identity, IffCode::Friendly);
        assert_eq!(tr.quality, 85);
        assert_eq!(tr.state.x, 100.0);
        assert_eq!(tr.last_update, 1.5);
    }
}
