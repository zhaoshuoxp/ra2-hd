//! RA2 HD fork: the offline trainer's state in a save (topic 29).
//!
//! VERA keeps the trainer out of the simulation's saved state. A save of a
//! game whose trainer has switches on, protected objects or queued work
//! carries that state in a trailer after the snapshot's bytes: the JSON of a
//! [`TrainerSave`], its length as a little-endian `u32`, then [`MAGIC`]. The
//! storage form (plain or compressed) wraps the trailer with the body, so
//! [`super::repository::SaveRepository::read`] strips it and the snapshot
//! decodes as before; the load then puts the state back
//! (`input::ra2hd_trainer`). A save without it is byte for byte what VERA
//! writes.
//!
//! Upstream moved the repository to `sim/snapshot` (v0.5.0), so this file
//! sits beside it in the snapshot crate and the client re-exports it from
//! `app::persistence`.

use crate::sim::cheats::ra2hd_trainer::TrainerSave;

const MAGIC: &[u8; 8] = b"RA2HDTRN";

/// `bytes` with `save` after them.
pub fn append(mut bytes: Vec<u8>, save: &TrainerSave) -> Vec<u8> {
    let Ok(json) = serde_json::to_vec(save) else {
        return bytes;
    };
    let Ok(len) = u32::try_from(json.len()) else {
        return bytes;
    };
    bytes.extend_from_slice(&json);
    bytes.extend_from_slice(&len.to_le_bytes());
    bytes.extend_from_slice(MAGIC);
    bytes
}

/// The snapshot's bytes and the trailer's state, if `bytes` end with one.
pub fn split(bytes: &[u8]) -> (&[u8], Option<TrainerSave>) {
    let Some(rest) = bytes.strip_suffix(MAGIC.as_slice()) else {
        return (bytes, None);
    };
    let Some(len_at) = rest.len().checked_sub(4) else {
        return (bytes, None);
    };
    let len = u32::from_le_bytes(rest[len_at..].try_into().expect("four bytes")) as usize;
    let Some(json_at) = len_at.checked_sub(len) else {
        return (bytes, None);
    };
    match serde_json::from_slice(&rest[json_at..len_at]) {
        Ok(save) => (&bytes[..json_at], Some(save)),
        Err(_) => (bytes, None),
    }
}

/// The trainer state the save at `path` carries.
pub fn read_trailer(path: &std::path::Path) -> Option<TrainerSave> {
    let bytes = crate::util::file_system::read(path).ok()?;
    let decoded = crate::sim::snapshot::storage::decode(&bytes).ok()?;
    split(&decoded).1
}

#[cfg(all(test, tests_sim_snapshot))]
mod tests {
    use super::*;

    #[test]
    fn a_trailer_round_trips_and_plain_bytes_pass_through() {
        let save = TrainerSave {
            protected: vec![3, 7],
            pending_actions: 1,
            ..Default::default()
        };
        let body = b"snapshot bytes".to_vec();
        let stored = append(body.clone(), &save);
        assert_eq!(split(&stored), (body.as_slice(), Some(save)));
        assert_eq!(split(&body), (body.as_slice(), None));
        assert_eq!(split(b"RA2HDTRN"), (b"RA2HDTRN".as_slice(), None));
    }
}
