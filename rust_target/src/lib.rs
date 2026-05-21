// Track Management Subsystem — Rust target crate
//
// Migrated from Ada 95 source in `ada_source/` to idiomatic Rust.

pub mod track_types;
pub mod coordinate_types;
pub mod coordinate_transform;
pub mod math_utils;
pub mod logger;
pub mod track_store;
pub mod track_correlator;
pub mod kalman_filter;
pub mod message_types;
pub mod message_encoder;
