//! RA2 HD fork (tools/ra2hd/README.md, topic 50): `image::open` for the HD
//! art folders a release packs into archives
//! (`assets::ra2hd_packed_files`): a loose file, else its folder's archive.

use std::path::Path;

/// The picture at `path`, as `image::open` gives it, read through
/// [`crate::assets::ra2hd_packed_files::read`].
pub(crate) fn open(path: &Path) -> image::ImageResult<image::DynamicImage> {
    match crate::assets::ra2hd_packed_files::read(path) {
        Some(bytes) => image::load_from_memory(&bytes),
        None => Err(image::ImageError::IoError(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            path.display().to_string(),
        ))),
    }
}
