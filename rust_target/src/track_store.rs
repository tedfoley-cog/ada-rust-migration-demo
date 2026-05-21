/// Fixed-size track database.
///
/// Maintains up to `MAX_TRACKS` simultaneous tracks in a pre-allocated
/// array. Slots are reused after a track is dropped.

use crate::track_types::{TrackIndex, TrackRecord, MAX_TRACKS, NULL_TRACK};

/// Fixed-capacity track store backed by a pre-allocated array.
pub struct TrackStore {
    tracks: Vec<TrackRecord>,
    occupied: Vec<bool>,
    count: usize,
}

impl TrackStore {
    /// Create a new, empty track store with all slots zeroed.
    pub fn new() -> Self {
        Self {
            tracks: vec![TrackRecord::default(); MAX_TRACKS],
            occupied: vec![false; MAX_TRACKS],
            count: 0,
        }
    }

    /// Zero all slots and reset the active count.
    pub fn initialize(&mut self) {
        for i in 0..MAX_TRACKS {
            self.tracks[i] = TrackRecord::default();
            self.occupied[i] = false;
        }
        self.count = 0;
    }

    /// Insert a new track. Returns `Some(slot_index)` on success,
    /// or `None` if the store is full.
    pub fn insert(&mut self, track: TrackRecord) -> Option<TrackIndex> {
        for i in 0..MAX_TRACKS {
            if !self.occupied[i] {
                self.tracks[i] = track;
                self.occupied[i] = true;
                self.count += 1;
                return Some(i);
            }
        }
        None
    }

    /// Overwrite the track at the given slot (only if occupied).
    pub fn update(&mut self, slot: TrackIndex, track: TrackRecord) {
        if slot < MAX_TRACKS && self.occupied[slot] {
            self.tracks[slot] = track;
        }
    }

    /// Mark the slot as empty, decrement active count.
    pub fn drop_track(&mut self, slot: TrackIndex) {
        if slot < MAX_TRACKS && self.occupied[slot] {
            self.tracks[slot].id = NULL_TRACK;
            self.occupied[slot] = false;
            self.count -= 1;
        }
    }

    /// Return the track at the given slot.
    pub fn get(&self, slot: TrackIndex) -> TrackRecord {
        self.tracks[slot]
    }

    /// Number of currently occupied slots.
    pub fn active_count(&self) -> usize {
        self.count
    }

    /// True if the slot holds a live track.
    pub fn is_occupied(&self, slot: TrackIndex) -> bool {
        slot < MAX_TRACKS && self.occupied[slot]
    }
}

impl Default for TrackStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track_types::{IffCode, KinematicState, ThreatLevel};

    fn make_track(id: u16) -> TrackRecord {
        TrackRecord {
            id,
            source: 1,
            identity: IffCode::Pending,
            threat: ThreatLevel::None,
            quality: 50,
            state: KinematicState::default(),
            last_update: 0.0,
        }
    }

    #[test]
    fn test_new_store_is_empty() {
        let store = TrackStore::new();
        assert_eq!(store.active_count(), 0);
    }

    #[test]
    fn test_insert_and_get() {
        let mut store = TrackStore::new();
        let track = make_track(42);
        let slot = store.insert(track).unwrap();
        assert_eq!(store.active_count(), 1);
        assert!(store.is_occupied(slot));
        assert_eq!(store.get(slot).id, 42);
    }

    #[test]
    fn test_update_track() {
        let mut store = TrackStore::new();
        let slot = store.insert(make_track(1)).unwrap();
        let mut updated = make_track(1);
        updated.quality = 99;
        store.update(slot, updated);
        assert_eq!(store.get(slot).quality, 99);
    }

    #[test]
    fn test_drop_track() {
        let mut store = TrackStore::new();
        let slot = store.insert(make_track(10)).unwrap();
        assert_eq!(store.active_count(), 1);
        store.drop_track(slot);
        assert_eq!(store.active_count(), 0);
        assert!(!store.is_occupied(slot));
    }

    #[test]
    fn test_initialize_clears_all() {
        let mut store = TrackStore::new();
        store.insert(make_track(1)).unwrap();
        store.insert(make_track(2)).unwrap();
        assert_eq!(store.active_count(), 2);
        store.initialize();
        assert_eq!(store.active_count(), 0);
    }

    #[test]
    fn test_insert_reuses_dropped_slot() {
        let mut store = TrackStore::new();
        let slot = store.insert(make_track(1)).unwrap();
        store.drop_track(slot);
        let new_slot = store.insert(make_track(2)).unwrap();
        assert_eq!(new_slot, slot);
        assert_eq!(store.get(new_slot).id, 2);
    }

    #[test]
    fn test_multiple_inserts() {
        let mut store = TrackStore::new();
        for i in 1..=10 {
            let slot = store.insert(make_track(i)).unwrap();
            assert_eq!(store.get(slot).id, i);
        }
        assert_eq!(store.active_count(), 10);
    }

    #[test]
    fn test_is_occupied_out_of_range() {
        let store = TrackStore::new();
        assert!(!store.is_occupied(MAX_TRACKS + 1));
    }
}
