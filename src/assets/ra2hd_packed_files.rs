//! RA2 HD fork (tools/ra2hd/README.md, topic 50): HD art folders packed into
//! archives.
//!
//! The HD mod's folders of pictures (`hd_art/pack/terrain`, `sidebar`,
//! `voxels`, `shell`, `missions`, `result` and the `hd_art/ui` folders) hold
//! some eleven thousand small files. A release packs each folder into one
//! unencrypted MIX beside it, named after it (`hd_art/pack/terrain.mix`),
//! as `ra2hd/tools/phase1/pack_mix.py` writes it: the entries are keyed by
//! the MIX hash of the upper-cased file name. The readers of those folders
//! ask this module instead of the file system: a loose file wins, and a
//! folder that is not on disk is read from its archive.
//!
//! An archive's index is read once and kept; an entry is read by seeking in
//! the archive, so a large archive is never loaded whole.

use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// One archive's index: entry id -> (offset from the body start, size).
struct Index {
    body_start: u64,
    entries: HashMap<i32, (u32, u32)>,
}

type Indexes = Mutex<HashMap<PathBuf, Option<Arc<Index>>>>;

fn indexes() -> &'static Indexes {
    static INDEXES: OnceLock<Indexes> = OnceLock::new();
    INDEXES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// The archive standing in for folder `dir`: `<parent>/<name>.mix`.
fn archive_of(dir: &Path) -> Option<PathBuf> {
    let name = dir.file_name()?.to_str()?;
    Some(dir.with_file_name(format!("{name}.mix")))
}

/// Read an unencrypted MIX header: u32 flags (0), u16 count, u32 body size,
/// then `count` entries of (i32 id, u32 offset, u32 size).
fn read_index(path: &Path) -> Option<Index> {
    let mut file = std::fs::File::open(path).ok()?;
    let mut head = [0u8; 10];
    file.read_exact(&mut head).ok()?;
    let flags = u32::from_le_bytes(head[0..4].try_into().ok()?);
    if flags != 0 {
        log::warn!("RA2 HD: {} is not a plain MIX (flags {flags:#x})", path.display());
        return None;
    }
    let count = usize::from(u16::from_le_bytes(head[4..6].try_into().ok()?));
    let mut table = vec![0u8; count * 12];
    file.read_exact(&mut table).ok()?;
    let entries = table
        .chunks_exact(12)
        .map(|entry| {
            let id = i32::from_le_bytes(entry[0..4].try_into().unwrap());
            let offset = u32::from_le_bytes(entry[4..8].try_into().unwrap());
            let size = u32::from_le_bytes(entry[8..12].try_into().unwrap());
            (id, (offset, size))
        })
        .collect();
    Some(Index {
        body_start: 10 + 12 * count as u64,
        entries,
    })
}

fn index(archive: &Path) -> Option<Arc<Index>> {
    let mut indexes = indexes().lock().ok()?;
    if let Some(known) = indexes.get(archive) {
        return known.clone();
    }
    let index = archive.is_file().then(|| read_index(archive)).flatten().map(Arc::new);
    if let Some(index) = &index {
        log::info!(
            "RA2 HD: {} files packed in {}",
            index.entries.len(),
            archive.display()
        );
    }
    indexes.insert(archive.to_path_buf(), index.clone());
    index
}

/// Where `path` is packed: its folder's archive and the entry.
fn packed(path: &Path) -> Option<(PathBuf, Arc<Index>, (u32, u32))> {
    let archive = archive_of(path.parent()?)?;
    let index = index(&archive)?;
    let id = super::mix_hash::mix_hash(path.file_name()?.to_str()?);
    let entry = *index.entries.get(&id)?;
    Some((archive, index, entry))
}

/// The bytes of `path`: the loose file, else its entry in the archive of its
/// folder.
pub fn read(path: &Path) -> Option<Vec<u8>> {
    read_bounded(path, u64::MAX - 1)
}

/// [`read`], of at most `limit` bytes. A loose file may be an encrypted
/// mod's (`util::content_crypt`).
pub fn read_bounded(path: &Path, limit: u64) -> Option<Vec<u8>> {
    if let Ok(bytes) = crate::util::content_crypt::read_bounded(path, limit) {
        return Some(bytes);
    }
    let (archive, index, (offset, size)) = packed(path)?;
    if u64::from(size) > limit {
        return None;
    }
    let mut file = std::fs::File::open(&archive).ok()?;
    file.seek(SeekFrom::Start(index.body_start + u64::from(offset)))
        .ok()?;
    let mut bytes = vec![0u8; size as usize];
    file.read_exact(&mut bytes).ok()?;
    Some(bytes)
}

/// Whether `path` is a loose file or packed in its folder's archive.
pub fn is_file(path: &Path) -> bool {
    path.is_file() || packed(path).is_some()
}

/// Whether folder `dir` is on disk or packed into its archive.
pub fn is_dir(dir: &Path) -> bool {
    dir.is_dir() || archive_of(dir).is_some_and(|archive| index(&archive).is_some())
}

#[cfg(all(test, tests_assets))]
mod tests {
    use super::*;

    fn write_mix(path: &Path, files: &[(&str, &[u8])]) {
        let mut entries: Vec<(i32, &[u8])> = files
            .iter()
            .map(|(name, bytes)| (super::super::mix_hash::mix_hash(name), *bytes))
            .collect();
        entries.sort_by_key(|(id, _)| *id);
        let body: usize = entries.iter().map(|(_, b)| b.len()).sum();
        let mut out = Vec::new();
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        out.extend_from_slice(&(body as u32).to_le_bytes());
        let mut offset = 0u32;
        for (id, bytes) in &entries {
            out.extend_from_slice(&id.to_le_bytes());
            out.extend_from_slice(&offset.to_le_bytes());
            out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
            offset += bytes.len() as u32;
        }
        for (_, bytes) in &entries {
            out.extend_from_slice(bytes);
        }
        std::fs::write(path, out).unwrap();
    }

    #[test]
    fn a_packed_folder_reads_like_a_loose_one_and_loose_files_win() {
        let root = std::env::temp_dir().join(format!("ra2hd_packed_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        write_mix(
            &root.join("voxels.mix"),
            &[("00d1971f621c677c.png", b"first"), ("beef.mask.png", b"second")],
        );
        let dir = root.join("voxels");
        assert!(is_dir(&dir));
        assert!(!is_dir(&root.join("terrain")));
        assert_eq!(read(&dir.join("00d1971f621c677c.png")).as_deref(), Some(&b"first"[..]));
        assert_eq!(read(&dir.join("BEEF.MASK.PNG")).as_deref(), Some(&b"second"[..]));
        assert!(is_file(&dir.join("beef.mask.png")));
        assert!(!is_file(&dir.join("missing.png")));
        assert_eq!(read(&dir.join("missing.png")), None);

        // A loose file beside the archive wins.
        let loose = root.join("loose");
        std::fs::create_dir_all(&loose).unwrap();
        write_mix(&root.join("loose.mix"), &[("a.png", b"packed")]);
        std::fs::write(loose.join("a.png"), b"loose").unwrap();
        assert_eq!(read(&loose.join("a.png")).as_deref(), Some(&b"loose"[..]));
        let _ = std::fs::remove_dir_all(&root);
    }
}
