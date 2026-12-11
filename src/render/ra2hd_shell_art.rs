//! RA2 HD fork, phase 2 (W1.3): RA2 HD's interface art in the menu atlases.
//!
//! Every menu, dialog and loading atlas is packed from 1x pieces by
//! [`crate::render::chrome_atlas::pack_chrome_atlas`]. With the HD menus on
//! (`BatchRenderer::hd_menus`), a piece the HD pack has a picture for
//! (`hd_art/pack/shell/<hash>.png`, a whole multiple 2 to 8 of the piece, the
//! hash being `hd_art::frame_hash` of the piece's size and RGBA, as the HD
//! sidebar names its pictures) is packed from that picture instead. The entry
//! keeps the piece's own pixel size, so every layout, hit test and draw stays
//! as it was; only the texels under the quad are denser, and the smooth menu
//! sampler shows them. Pieces without a picture keep their own pixels.
//!
//! `VERA20K_HD_DUMP_SHELL=<folder>` writes each piece the pack lacks as
//! `<hash>.rgba` (u16 width, u16 height, RGBA), which
//! `phase2/tools/convert_ui.py` matches to RA2 HD's pictures.
//! Presentation only.

use std::path::PathBuf;

/// The pack folder of menu pictures.
const FOLDER: &str = "shell";

/// A piece's HD picture: `scale` times its size, straight RGBA.
pub(crate) struct HdPiece {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgba: Vec<u8>,
}

/// The HD picture for each of `pieces` (`width`, `height`, RGBA), or None,
/// when `hd_menus` is on; nothing otherwise. Writes the dump first when one
/// is asked for.
pub(crate) fn hd_pieces<'a>(
    hd_menus: bool,
    pieces: impl Iterator<Item = (u32, u32, &'a [u8])>,
) -> Vec<Option<HdPiece>> {
    let dump = std::env::var_os("VERA20K_HD_DUMP_SHELL").map(PathBuf::from);
    let folder = crate::render::hd_art::pack_subdir(FOLDER)
        .filter(|dir| crate::assets::ra2hd_packed_files::is_dir(dir));
    if !hd_menus && dump.is_none() {
        return Vec::new();
    }
    let mut found = Vec::new();
    for (width, height, rgba) in pieces {
        if width == 0 || height == 0 {
            found.push(None);
            continue;
        }
        let hash = crate::render::hd_art::frame_hash(width, height, rgba);
        // Phase 3: the pieces the fork draws itself have their dense copy
        // in memory (`render/ra2hd_campaign_slider.rs`).
        if let Some((width, height, rgba)) = crate::render::ra2hd_campaign_slider::hd_picture(hash)
        {
            found.push(
                Some(HdPiece {
                    width,
                    height,
                    rgba,
                })
                .filter(|_| hd_menus),
            );
            continue;
        }
        let picture = folder.as_ref().and_then(|folder| {
            read_picture(&folder.join(format!("{hash:016x}.png")), width, height)
        });
        if picture.is_none()
            && let Some(dump) = dump.as_ref()
        {
            write_dump(dump, hash, width, height, rgba);
        }
        found.push(picture.filter(|_| hd_menus));
    }
    found
}

/// The picture at `path` when it is a whole multiple 2 to 8 of the piece.
fn read_picture(path: &std::path::Path, width: u32, height: u32) -> Option<HdPiece> {
    let picture = crate::render::ra2hd_packed_image::open(path).ok()?.into_rgba8();
    let (w, h) = picture.dimensions();
    let scale = w / width;
    if !(2..=8).contains(&scale) || w != width * scale || h != height * scale {
        log::warn!(
            "HD menu picture {} is not a whole multiple of {width}x{height}",
            path.display()
        );
        return None;
    }
    Some(HdPiece {
        width: w,
        height: h,
        rgba: picture.into_raw(),
    })
}

fn write_dump(dump: &std::path::Path, hash: u64, width: u32, height: u32, rgba: &[u8]) {
    let _ = std::fs::create_dir_all(dump);
    let mut bytes = Vec::with_capacity(4 + rgba.len());
    bytes.extend_from_slice(&(width as u16).to_le_bytes());
    bytes.extend_from_slice(&(height as u16).to_le_bytes());
    bytes.extend_from_slice(rgba);
    let _ = std::fs::write(dump.join(format!("{hash:016x}.rgba")), bytes);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_and_without_a_dump_nothing_is_looked_up() {
        if std::env::var_os("VERA20K_HD_DUMP_SHELL").is_some() {
            return;
        }
        let rgba = [255u8; 16];
        let pieces = [(2u32, 2u32, &rgba[..])];
        assert!(hd_pieces(false, pieces.into_iter()).is_empty());
    }

    #[test]
    fn a_picture_must_be_a_whole_multiple_of_its_piece() {
        let dir = std::env::temp_dir().join(format!("ra2hd_shell_art_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("p.png");
        image::RgbaImage::from_pixel(8, 6, image::Rgba([1, 2, 3, 255]))
            .save(&path)
            .unwrap();
        assert_eq!(
            read_picture(&path, 4, 3).map(|p| (p.width, p.height)),
            Some((8, 6))
        );
        assert!(read_picture(&path, 8, 6).is_none(), "1x is not HD");
        assert!(
            read_picture(&path, 3, 2).is_none(),
            "8x6 is not a multiple of 3x2 on both axes"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
