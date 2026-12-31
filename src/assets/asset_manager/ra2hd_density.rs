//! RA2 HD fork, phase 1: a mod's 4x art beside its 2x pictures, for
//! [`AssetStore`].

use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

use crate::assets::error::AssetError;
use crate::assets::mix_archive::MixArchive;

use super::loose::LooseAsset;
use super::{AssetStore, NamedArchive, RoomIniSources};

/// RA2 HD fork, phase 1: the folder of a mod that holds 4x art for its 2x
/// pictures, under the same names ([`AssetStore::set_hd_density`]).
pub const HD_DENSE_FOLDER: &str = "4x";

/// The 4x art of the mod in `mod_dir`, whose own loose files are `own`.
pub(super) fn dense_art<Room: RoomIniSources>(
    mod_dir: &Path,
    own: &HashMap<String, LooseAsset>,
) -> Result<(HashMap<String, LooseAsset>, Vec<NamedArchive>), AssetError> {
    let mut dense_archives = Vec::new();
    let dense_dir = mod_dir.join(HD_DENSE_FOLDER);
    if !crate::util::file_system::is_dir(&dense_dir) {
        return Ok((HashMap::new(), dense_archives));
    }
    let mut found = AssetStore::<Room>::open_loose_root(&dense_dir)?;
    // Packed 4x art: memory-mapped, read only as asked for.
    let mut packed: Vec<_> = found
        .keys()
        .filter(|name| name.ends_with(".mix"))
        .cloned()
        .collect();
    packed.sort();
    for name in packed {
        let Some(asset) = found.remove(&name) else {
            continue;
        };
        match MixArchive::load(&asset.path) {
            Ok(archive) => dense_archives.push(NamedArchive {
                name: format!("{HD_DENSE_FOLDER}/{name}"),
                archive,
            }),
            Err(error) => log::warn!(
                "HD art: {} cannot be read: {error}",
                asset.path.display()
            ),
        }
    }
    let dense_files: HashMap<_, _> = found
        .into_iter()
        .filter(|(name, _)| own.contains_key(name))
        .collect();
    log::info!(
        "HD art: {} 4x pictures and {} 4x archives in {}",
        dense_files.len(),
        dense_archives.len(),
        dense_dir.display()
    );
    Ok((dense_files, dense_archives))
}

impl<Room: RoomIniSources> AssetStore<Room> {
    /// RA2 HD fork, phase 1: read the selected mod's pictures at HD art
    /// `density` 2 or 4: at 4 each file of its [`HD_DENSE_FOLDER`] stands in
    /// for the mod's file of the same name, at 2 the mod's own. Files read
    /// before are read again at their next request. Set before a match
    /// loads its art (the Options page's HD art list, `[VERA] HdArtDensity=`).
    pub fn set_hd_density(&mut self, density: u32) {
        let dense = density >= 4 && self.has_dense_art();
        if dense == self.hd_dense {
            return;
        }
        self.hd_dense = dense;
        for (name, waiting) in &mut self.dense_files {
            let Some(current) = self.loose_files.get_mut(name) else {
                continue;
            };
            std::mem::swap(&mut current.path, &mut waiting.path);
            std::mem::swap(&mut current.source_name, &mut waiting.source_name);
            std::mem::swap(&mut current.case_collision, &mut waiting.case_collision);
            current.bytes = OnceLock::new();
            waiting.bytes = OnceLock::new();
        }
        log::info!(
            "HD art: the mod's pictures at {}x",
            if dense { 4 } else { 2 }
        );
    }

    /// RA2 HD fork, phase 1: whether the selected mod has 4x art
    /// ([`HD_DENSE_FOLDER`]).
    pub fn has_dense_art(&self) -> bool {
        !self.dense_files.is_empty() || !self.dense_archives.is_empty()
    }

    /// RA2 HD fork (review D1): the picture pixels per game pixel of the copy
    /// of picture `name` a lookup reads ([`Self::get_shared`]): 4 when it is
    /// 4x art from the mod's [`HD_DENSE_FOLDER`] (a loose file there or an
    /// entry of its archives), else 2: the mod's own pictures, also those the
    /// 4x art lacks while 4x is chosen.
    pub fn picture_density(&self, name: &str) -> u32 {
        if !self.hd_dense {
            return 2;
        }
        let dense = match self.loose_asset(name) {
            Some(loose) => self.mod_dir().is_some_and(|folder| {
                loose.path.parent() == Some(folder.join(HD_DENSE_FOLDER).as_path())
            }),
            None => self.lookup_asset_entry(name).is_some_and(|(named, _)| {
                self.dense_archives
                    .iter()
                    .any(|dense| std::ptr::eq(dense, named))
            }),
        };
        if dense { 4 } else { 2 }
    }

    /// The 4x archive that holds `name`, while 4x art is chosen.
    pub(super) fn dense_entry(&self, id: i32) -> Option<(&NamedArchive, i32)> {
        if !self.hd_dense {
            return None;
        }
        self.dense_archives
            .iter()
            .find(|named| named.archive.contains_id(id))
            .map(|named| (named, id))
    }
}
