//! RA2 HD fork, phase 4 (topic 43): the HD mod's art as additions to retail.
//!
//! The HD mod's `art.ini` / `artmd.ini` were the retail INIs with
//! `Picture=` / `PictureSize=` lines right after section headers. The
//! public edition ships no retail bytes: the mod holds only those lines,
//! `hd_art/ini/<name>` (a section header per block, then its lines;
//! written by `ra2hd/tools/phase4/make_art_additions.py`), and they go
//! back after the same headers of the player's own INI when the game reads
//! it, which gives the mod's former file byte for byte. A mod that ships
//! the INI itself keeps it. Only VERA's drawing keys are added, which no
//! agreement compares (`retail_sources::vera_drawing_keys`).

use crate::assets::asset_manager::AssetManager;

/// The bytes of the INI `name` the game reads, `retail`, with the selected
/// mod's additions for it, when the mod has additions for `name` and does
/// not supply `name` itself.
pub fn with_additions(assets: &AssetManager, name: &str, retail: &[u8]) -> Option<Vec<u8>> {
    let dir = assets.mod_dir()?;
    let path = dir
        .join("hd_art")
        .join("ini")
        .join(name.to_ascii_lowercase());
    if !path.is_file() || assets.mod_supplies(name) {
        return None;
    }
    let additions = match std::fs::read(&path) {
        Ok(additions) => additions,
        Err(error) => {
            log::warn!("Could not read {}: {error}", path.display());
            return None;
        }
    };
    let (bytes, placed, missing) = apply(retail, &additions);
    log::info!(
        "{name}: {placed} sections take the HD mod's pictures ({}){}",
        path.display(),
        if missing.is_empty() {
            String::new()
        } else {
            format!(
                "; {} sections are not in the game's {name}, such as {}",
                missing.len(),
                missing[..missing.len().min(8)].join(", ")
            )
        }
    );
    Some(bytes)
}

/// The section a header line names (between `[` and `]`), else None.
fn header(line: &[u8]) -> Option<&[u8]> {
    let text = line.trim_ascii();
    let rest = text.strip_prefix(b"[")?;
    let end = rest.iter().position(|&byte| byte == b']')?;
    Some(&rest[..end])
}

/// `retail` with each block of `additions` after the first header of its
/// section, as the tool that wrote them checks; the sections placed, and
/// those `retail` lacks.
fn apply(retail: &[u8], additions: &[u8]) -> (Vec<u8>, usize, Vec<String>) {
    let mut blocks: Vec<(&[u8], Vec<u8>, bool)> = Vec::new();
    for line in additions.split_inclusive(|&byte| byte == b'\n') {
        match (header(line), blocks.last_mut()) {
            (Some(section), _) => blocks.push((section, Vec::new(), false)),
            (None, Some((_, lines, _))) => lines.extend_from_slice(line),
            (None, None) => {}
        }
    }
    let mut out = Vec::with_capacity(retail.len() + additions.len());
    let mut placed = 0;
    for line in retail.split_inclusive(|&byte| byte == b'\n') {
        out.extend_from_slice(line);
        let Some(section) = header(line) else {
            continue;
        };
        if let Some((_, lines, used)) = blocks
            .iter_mut()
            .find(|(name, _, used)| !*used && *name == section)
        {
            out.extend_from_slice(lines);
            *used = true;
            placed += 1;
        }
    }
    let missing = blocks
        .iter()
        .filter(|(_, _, used)| !used)
        .map(|(name, _, _)| String::from_utf8_lossy(name).into_owned())
        .collect();
    (out, placed, missing)
}

#[cfg(all(test, tests_rules_o_z))]
mod ra2hd_art_additions_tests {
    use super::apply;

    #[test]
    fn each_block_follows_the_first_header_of_its_section() {
        let retail = b"; art\r\n[A]\r\nImage=X\r\n\r\n[B]\r\nRate=1\r\n[A]\r\nImage=Y\r\n";
        let additions = b"[A]\r\nPicture=A.png\r\nPictureSize=10,20\r\n[C]\r\nPicture=C.png\r\n";
        let (bytes, placed, missing) = apply(retail, additions);
        assert_eq!(
            bytes,
            b"; art\r\n[A]\r\nPicture=A.png\r\nPictureSize=10,20\r\nImage=X\r\n\r\n[B]\r\nRate=1\r\n[A]\r\nImage=Y\r\n"
        );
        assert_eq!(placed, 1);
        assert_eq!(missing, ["C"]);
    }
}
