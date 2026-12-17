//! RA2 HD fork, phase 2 (W2.2): pictures a theater lacks draw the SHP.
//!
//! The RA2HD mod declares `Picture=` once for every theater, in one
//! `artmd.ini`, and ships pictures only for the art RA2 HD authored: the
//! temperate and snow buildings, every theater's tiles and trees, the
//! theater-free infantry and vehicles. Upstream draws nothing for a declared
//! picture it cannot find (docs/en/picture-model-art.md), and a theater
//! substitution can find another theater's art: a snow Tesla coil
//! (`NATSLA.SHP`, which RA2 HD never drew) would find the generic HD
//! `NGTSLA.png`.
//!
//! A section with neither `Theater=` nor `NewTheater=` keeps its picture
//! name as written while its SHP name changes by theater: an object loads
//! the name, else its generic twin (`GAPOWR_A.SHP` in snow, `GGPOWR_A.SHP`
//! elsewhere), a building its body and `Buildup=` by the building names
//! (theater letter, then generic: the Allied shipyard is `GAYARD.SHP` in
//! snow, `GGYARD.SHP` elsewhere). When the name as written is not there,
//! such a picture, and a building's buildup and bib, are first pointed at
//! the name of the SHP this theater loads (`GGPOWR_A.png`, `GGYARD.png`,
//! `Buildup=GTYARDMK`, which loads the same SHPs as `GAYARDMK`).
//!
//! Then, once the theater is known and before the art is installed, a
//! section drops its `Picture=` (and `PictureSize=`), and loads its SHP as
//! the original game does, when in this theater:
//!
//! - none of its picture names is found;
//! - the picture found is not the first name, while the SHP of that first
//!   name (the theater's own art: `NATSLA.SHP`, `TREE01.DES`) is there;
//! - a building's `Buildup=`, `BibShape=` or factory door SHP is there but
//!   its picture is not, by the same two rules: a building whose buildup
//!   picture is missing would otherwise lose its buildup (build and sell
//!   time, `CanSell`).
//!
//! A section that keeps its picture forgets a `Buildup=` the theater has
//! neither the SHP nor the picture of, as the game has no buildup then.
//!
//! The pictures kept are the same art the SHP draws, frame for frame, so the
//! simulation reads the original facts either way.
//!
//! A section declares one `PictureSize=`, but a theater's SHP can have
//! another canvas (the snow tank bunker is 128 wide, the temperate 138), and
//! its picture is that canvas at the mod's 2x (or 4x, from the mod's `4x`
//! art). A picture this theater draws whose size is no whole multiple of
//! `PictureSize=` takes its own canvas, its size over the density it was read
//! at (half a 2x file, a quarter of a 4x one), so it draws centred as that
//! theater's SHP does ([`ArtRegistry::fit_theater_picture_sizes`],
//! [`own_canvas_at`]). Presentation only.

use super::{ArtEntry, ArtRegistry, PictureDecl, building_shp_names};

impl ArtRegistry {
    /// Drop the `Picture=` of every section whose picture this theater
    /// lacks (module docs); `found` says whether the game's files hold a
    /// name. Returns the sections dropped.
    pub fn drop_pictures_the_theater_lacks(
        &mut self,
        theater_name: &str,
        found: impl Fn(&str) -> bool,
    ) -> Vec<String> {
        let mut dropped = Vec::new();
        for entries in [&mut self.entries, &mut self.vera_entries] {
            for entry in entries.values_mut() {
                follow_loaded_names(entry, theater_name, &found);
            }
            let lacking: Vec<String> = entries
                .iter()
                .filter(|(section, entry)| lacks_picture(section, entry, theater_name, &found))
                .map(|(section, _)| section.clone())
                .collect();
            for section in lacking {
                let entry = entries.get_mut(&section).expect("section listed above");
                entry.picture = None;
                entry.picture_size = None;
                dropped.push(section);
            }
            for (section, entry) in entries.iter_mut() {
                forget_absent_buildup(section, entry, theater_name, &found);
            }
        }
        dropped.sort();
        dropped
    }
}

impl ArtRegistry {
    /// Give each section whose picture in this theater is no whole multiple
    /// of its `PictureSize=` that picture's own canvas (module docs);
    /// `found` says whether the game's files hold a name, `size` a picture's
    /// size in pixels and the density it is read at (2 for the mod's 2x
    /// file, 4 for its 4x art). Returns the sections changed.
    pub fn fit_theater_picture_sizes(
        &mut self,
        theater_name: &str,
        found: impl Fn(&str) -> bool,
        size: impl Fn(&str) -> Option<([u32; 2], u32)>,
    ) -> Vec<String> {
        let mut fitted = Vec::new();
        for entries in [&mut self.entries, &mut self.vera_entries] {
            for (section, entry) in entries.iter_mut() {
                let (Some(decl), Some(declared)) = (&entry.picture, entry.picture_size) else {
                    continue;
                };
                let names = candidates(entry, decl, theater_name);
                let Some((picture, density)) = names.iter().find_map(|name| {
                    crate::assets::picture_file::find_picture(name, |name| {
                        found(name).then(|| size(name)).flatten()
                    })
                    .map(|(_, size)| size)
                }) else {
                    continue;
                };
                // RA2 HD fork (review D1): over the density the picture was
                // read at, not always 2.
                let Some([width, height]) = fitted_canvas(picture, declared, density) else {
                    continue;
                };
                let canvas = Some([width as i32, height as i32]);
                entry.picture_size = canvas;
                if let Some(decl) = &mut entry.picture {
                    decl.size = canvas;
                }
                fitted.push(section.clone());
            }
        }
        fitted.sort();
        fitted
    }
}

/// The canvas a picture of `size` pixels is drawn on, for a section that
/// declares `canvas`: `canvas` when `size` is a whole multiple of it; else,
/// for an even-sized picture, half its size, the canvas of the theater SHP it
/// is the mod's 2x of (module docs). [`ArtRegistry::fit_theater_picture_sizes`]
/// does this for a section's own picture before the art is installed; this
/// covers the pictures that share its `PictureSize=` (a buildup, a bib, a
/// damaged state: the new-urban tank bunker's `NNTBNKMK` is 128x126 at 2x
/// while the section declares 138x126). Presentation only.
///
/// This is [`own_canvas_at`] density 2: a reader that does not know where
/// the bytes came from takes them as the mod's 2x file, as before 4x art.
pub fn own_canvas(size: [u32; 2], canvas: [u32; 2]) -> [u32; 2] {
    own_canvas_at(size, canvas, 2)
}

/// RA2 HD fork (review D1): [`own_canvas`] for a picture read at `density`
/// picture pixels per game pixel (2 for the mod's 2x file, 4 for its `4x`
/// art, `AssetManager::picture_density`): a picture of `size` that is no
/// whole multiple of `canvas` takes `size` over `density`, when that
/// divides; else `canvas`. The 4x `NNTBNKMK` (512x504 under 138x126) takes
/// 128x126, as its 2x does.
pub fn own_canvas_at(size: [u32; 2], canvas: [u32; 2], density: u32) -> [u32; 2] {
    let declared = canvas.map(|side| side as i32);
    if size[0] == 0 {
        return canvas;
    }
    fitted_canvas(size, declared, density).unwrap_or(canvas)
}

/// The own canvas of a picture of `size` read at `density`, for a section
/// that declares `declared`: None when `size` is a whole multiple of
/// `declared` or `density` does not divide it.
fn fitted_canvas(size: [u32; 2], declared: [i32; 2], density: u32) -> Option<[u32; 2]> {
    if density == 0
        || whole_multiple(size, declared)
        || size[0] % density != 0
        || size[1] % density != 0
    {
        return None;
    }
    Some([size[0] / density, size[1] / density])
}

/// Whether `size` is `canvas` times one whole scale, 1 to 8.
fn whole_multiple(size: [u32; 2], canvas: [i32; 2]) -> bool {
    (1..=8).any(|k: i32| {
        canvas[0] > 0 && canvas[1] > 0 && size == [(canvas[0] * k) as u32, (canvas[1] * k) as u32]
    })
}

/// Point a picture, and a building's buildup and bib, named without theater rules,
/// at the SHP names this theater loads (module docs).
fn follow_loaded_names(entry: &mut ArtEntry, theater_name: &str, found: &impl Fn(&str) -> bool) {
    if entry.picture.is_none() || entry.theater || entry.new_theater {
        return;
    }
    let building = entry.foundation.is_some() || entry.buildup.is_some();
    if let Some(decl) = &mut entry.picture
        && let Some((stem, extension)) = decl.file.rsplit_once('.')
        && let Some(loaded) = loaded_name(stem, building, theater_name, found)
    {
        decl.file = format!("{loaded}.{extension}");
    }
    for shape in [&mut entry.buildup, &mut entry.bib_shape] {
        if let Some(name) = shape.as_deref()
            && let Some(loaded) = loaded_name(name, true, theater_name, found)
        {
            *shape = Some(loaded);
        }
    }
}

/// The name of the SHP this theater loads for `name` when `name.SHP` is not
/// there: a building's by the building names, anything else's generic twin.
fn loaded_name(
    name: &str,
    building: bool,
    theater_name: &str,
    found: &impl Fn(&str) -> bool,
) -> Option<String> {
    let upper = name.to_ascii_uppercase();
    if found(&format!("{upper}.SHP")) {
        return None;
    }
    let [substituted, generic] = building_shp_names(&upper, theater_name);
    let names = if building {
        vec![substituted, generic]
    } else {
        vec![generic]
    };
    let loaded = names.into_iter().find(|candidate| found(candidate))?;
    let stem = loaded.strip_suffix(".SHP").unwrap_or(&loaded).to_owned();
    (stem != upper).then_some(stem)
}

/// Forget the `Buildup=` of a section that keeps its picture when this
/// theater has neither the buildup's SHP nor its picture (YR's lunar
/// `YACOMD`): the game then has no buildup, as a missing SHP binds, but a
/// declared picture would still be looked up and reported missing.
fn forget_absent_buildup(
    section: &str,
    entry: &mut ArtEntry,
    theater_name: &str,
    found: &impl Fn(&str) -> bool,
) {
    let Some(buildup) = entry.buildup.as_deref() else {
        return;
    };
    if entry.picture.is_none() {
        return;
    }
    let shp_there = found(&format!("{}.SHP", buildup.to_ascii_uppercase()))
        || building_shp_names(buildup, theater_name)
            .iter()
            .any(|name| found(name));
    if !shp_there && !matches(entry, &format!("{buildup}.png"), theater_name, found) {
        log::debug!("{section}: no {buildup} in {theater_name}, so no buildup");
        entry.buildup = None;
    }
}

/// Whether `entry`, declared in `section`, lacks its picture in this theater.
fn lacks_picture(
    section: &str,
    entry: &ArtEntry,
    theater_name: &str,
    found: &impl Fn(&str) -> bool,
) -> bool {
    let Some(decl) = &entry.picture else {
        return false;
    };
    if !matches(entry, &decl.file, theater_name, found) {
        return true;
    }
    // A building's own shapes take the section's picture rule; their SHPs
    // load by their own name or the building names (theater letter, then
    // generic).
    let shapes = [&entry.buildup, &entry.bib_shape]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .chain(entry.factory_door.names());
    for shape in shapes {
        let shp_there = found(&format!("{}.SHP", shape.to_ascii_uppercase()))
            || building_shp_names(shape, theater_name)
                .iter()
                .any(|name| found(name));
        if shp_there && !matches(entry, &format!("{shape}.png"), theater_name, found) {
            log::debug!("{section}: {shape}.png missing in {theater_name}");
            return true;
        }
    }
    false
}

/// Whether picture `file`, under `entry`'s theater rules, finds this
/// theater's art: some name is found, and a name past the first only when
/// the first name's SHP is not there either.
fn matches(
    entry: &ArtEntry,
    file: &str,
    theater_name: &str,
    found: &impl Fn(&str) -> bool,
) -> bool {
    let decl = PictureDecl {
        file: file.to_owned(),
        size: None,
    };
    let names = candidates(entry, &decl, theater_name);
    let hit = names.iter().position(|name| {
        crate::assets::picture_file::find_picture(name, |name| found(name).then_some(())).is_some()
    });
    match hit {
        None => false,
        Some(0) => true,
        Some(_) => !found(&shp_of(&names[0])),
    }
}

/// [`ArtRegistry::picture_candidates`] for an entry not yet installed.
fn candidates(entry: &ArtEntry, decl: &PictureDecl, theater_name: &str) -> Vec<String> {
    let (stem, extension) = decl
        .file
        .rsplit_once('.')
        .map_or((decl.file.as_str(), None), |(stem, ext)| (stem, Some(ext)));
    let with = |name: String| match extension {
        Some(extension) => format!("{name}.{extension}"),
        None => name,
    };
    if entry.theater && !entry.new_theater {
        return crate::rules::theater::theater_extension(theater_name)
            .map(|theater| with(format!("{stem}.{theater}")))
            .into_iter()
            .chain([decl.file.clone()])
            .collect();
    }
    if !entry.new_theater {
        return vec![decl.file.clone()];
    }
    super::theater_shp_names(&stem.to_ascii_uppercase(), theater_name)
        .into_iter()
        .map(with)
        .collect()
}

/// The SHP a picture name stands for: `TREE01.des.png` is `TREE01.des`,
/// `NATSLA.png` is `NATSLA.SHP`.
fn shp_of(picture: &str) -> String {
    let stem = picture.rsplit_once('.').map_or(picture, |(stem, _)| stem);
    let theater_extension = stem.rsplit_once('.').is_some_and(|(_, ext)| {
        crate::rules::theater::theater_names_and_extensions()
            .any(|(_, theater)| theater.eq_ignore_ascii_case(ext))
    });
    if theater_extension {
        stem.to_owned()
    } else {
        format!("{stem}.SHP")
    }
}

#[cfg(all(test, tests_rules_o_z))]
mod ra2hd_theater_pictures_tests {
    use super::*;
    use crate::rules::ini_parser::IniFile;

    #[test]
    fn a_picture_off_the_declared_canvas_takes_its_own_half_size() {
        // The new-urban tank bunker's buildup in a 138x126 section.
        assert_eq!(own_canvas([256, 252], [138, 126]), [128, 126]);
        assert_eq!(own_canvas([276, 252], [138, 126]), [138, 126]);
        assert_eq!(own_canvas([138, 126], [138, 126]), [138, 126]);
        assert_eq!(own_canvas([255, 252], [138, 126]), [138, 126]);
    }

    #[test]
    fn a_picture_off_the_declared_canvas_takes_its_size_over_its_density() {
        // RA2 HD fork (review D1): the same buildup from the 4x art.
        assert_eq!(own_canvas_at([512, 504], [138, 126], 4), [128, 126]);
        assert_eq!(own_canvas_at([552, 504], [138, 126], 4), [138, 126]);
        assert_eq!(own_canvas_at([514, 504], [138, 126], 4), [138, 126]);
        // A 2x file read while 4x is chosen (the 4x art lacks it).
        assert_eq!(own_canvas_at([256, 252], [138, 126], 2), [128, 126]);
        // Density 2 is the rule as it was.
        for size in [[256, 252], [276, 252], [138, 126], [255, 252], [0, 4]] {
            assert_eq!(
                own_canvas_at(size, [138, 126], 2),
                own_canvas(size, [138, 126])
            );
        }
    }

    fn registry(text: &str) -> ArtRegistry {
        ArtRegistry::from_ini(&IniFile::from_str(text))
    }

    fn picture(art: &ArtRegistry, section: &str) -> Option<String> {
        art.get(section)?
            .picture
            .as_ref()
            .map(|decl| decl.file.clone())
    }

    #[test]
    fn a_theater_picture_of_another_canvas_takes_its_own() {
        let mut art = registry(
            "[NATBNK]\nPicture=NATBNK.png\nPictureSize=138,126\nRate=200\n\
             [GAPOWR]\nPicture=GAPOWR.png\nPictureSize=100,80\nRate=200\n",
        );
        let found = |name: &str| ["NATBNK.png", "GAPOWR.png"].contains(&name);
        let size = |name: &str| match name {
            "NATBNK.png" => Some(([256, 252], 2)),
            _ => Some(([400, 320], 2)),
        };
        let fitted = art.fit_theater_picture_sizes("SNOW", found, size);
        assert_eq!(fitted, vec!["NATBNK".to_owned()]);
        assert_eq!(art.get("NATBNK").unwrap().picture_size, Some([128, 126]));
        let bunker = art.get("NATBNK").unwrap();
        assert_eq!(bunker.picture.as_ref().unwrap().size, Some([128, 126]));
        assert_eq!(art.get("GAPOWR").unwrap().picture_size, Some([100, 80]));
    }

    #[test]
    fn a_theater_picture_read_from_the_4x_art_takes_the_same_canvas() {
        // RA2 HD fork (review D1): a packed mod's size comes from the 4x
        // archive while 4x is chosen.
        let mut art = registry(
            "[NATBNK]\nPicture=NATBNK.png\nPictureSize=138,126\nRate=200\n\
             [GAPOWR]\nPicture=GAPOWR.png\nPictureSize=100,80\nRate=200\n",
        );
        let found = |name: &str| ["NATBNK.png", "GAPOWR.png"].contains(&name);
        let size = |name: &str| match name {
            "NATBNK.png" => Some(([512, 504], 4)),
            _ => Some(([800, 640], 4)),
        };
        let fitted = art.fit_theater_picture_sizes("SNOW", found, size);
        assert_eq!(fitted, vec!["NATBNK".to_owned()]);
        assert_eq!(art.get("NATBNK").unwrap().picture_size, Some([128, 126]));
        assert_eq!(art.get("GAPOWR").unwrap().picture_size, Some([100, 80]));
    }

    #[test]
    fn a_theater_variant_without_its_picture_draws_its_shp() {
        let files = [
            "NGTSLA.png",
            "NATSLA.SHP",
            "NGTSLA.SHP",
            "GGPOWR.png",
            "GGPOWR.SHP",
        ];
        let found = |name: &str| files.iter().any(|file| file.eq_ignore_ascii_case(name));
        let ini = "[NATSLA]\nPicture=NATSLA.png\nNewTheater=yes\n\
                   [GAPOWR]\nPicture=GAPOWR.png\nNewTheater=yes\n";
        let mut art = registry(ini);
        // Snow: the Tesla coil's own SHP is there, the generic picture is
        // not its art. The power plant has only generic art: it keeps it.
        assert_eq!(
            art.drop_pictures_the_theater_lacks("SNOW", found),
            vec!["NATSLA"]
        );
        assert_eq!(picture(&art, "NATSLA"), None);
        assert_eq!(picture(&art, "GAPOWR").as_deref(), Some("GAPOWR.png"));
        // Temperate: no NTTSLA.SHP, so the generic picture is the art.
        let mut art = registry(ini);
        assert!(
            art.drop_pictures_the_theater_lacks("TEMPERATE", found)
                .is_empty()
        );
    }

    #[test]
    fn a_theater_object_without_its_picture_and_a_missing_buildup_draw_shps() {
        let files = [
            "TREE01.tem.png",
            "TREE01.TEM",
            "TREE01.DES",
            "GGPOWR.png",
            "GTPOWRMK.png",
            "GDPOWRMK.SHP",
            "GTPOWRMK.SHP",
        ];
        let found = |name: &str| files.iter().any(|file| file.eq_ignore_ascii_case(name));
        let ini = "[TREE01]\nPicture=TREE01.png\nTheater=yes\n\
                   [GAPOWR]\nPicture=GAPOWR.png\nNewTheater=yes\nBuildup=GAPOWRMK\n";
        let mut art = registry(ini);
        assert!(
            art.drop_pictures_the_theater_lacks("TEMPERATE", found)
                .is_empty()
        );
        let mut art = registry(ini);
        assert_eq!(
            art.drop_pictures_the_theater_lacks("DESERT", found),
            vec!["GAPOWR", "TREE01"]
        );
        // Snow has neither a tree nor a buildup SHP: nothing to draw instead.
        let mut art = registry(ini);
        assert_eq!(
            art.drop_pictures_the_theater_lacks("SNOW", found),
            vec!["TREE01"]
        );
    }

    #[test]
    fn a_buildup_with_neither_shp_nor_picture_is_forgotten() {
        let files = [
            "YLCOMD.png",
            "YLCOMD.SHP",
            "GLPOWR.png",
            "GLPOWRMK.png",
            "GLPOWRMK.SHP",
        ];
        let found = |name: &str| files.iter().any(|file| file.eq_ignore_ascii_case(name));
        let ini = "[YACOMD]\nPicture=YACOMD.png\nNewTheater=yes\nBuildup=YACOMDMK\n\
                   [GAPOWR]\nPicture=GAPOWR.png\nNewTheater=yes\nBuildup=GAPOWRMK\n";
        let mut art = registry(ini);
        assert!(
            art.drop_pictures_the_theater_lacks("LUNAR", found)
                .is_empty()
        );
        assert_eq!(art.get("YACOMD").unwrap().buildup, None);
        assert_eq!(
            art.get("GAPOWR").unwrap().buildup.as_deref(),
            Some("GAPOWRMK")
        );
        assert_eq!(picture(&art, "YACOMD").as_deref(), Some("YACOMD.png"));
    }

    #[test]
    fn a_building_named_without_theater_rules_follows_the_shp_it_loads() {
        // Snow mounts the snow shipyard; temperate reaches only the generic
        // body and its own buildup.
        let snow = ["GAYARD.png", "GAYARD.SHP", "GAYARDMK.png", "GAYARDMK.SHP"];
        let temperate = [
            "GAYARD.png",
            "GAYARDMK.png",
            "GGYARD.png",
            "GGYARD.SHP",
            "GTYARDMK.png",
            "GTYARDMK.SHP",
        ];
        let ini = "[GAYARD]\nPicture=GAYARD.png\nBuildup=GAYARDMK\nFoundation=4x4\n";
        let mut art = registry(ini);
        let found = |name: &str| snow.iter().any(|file| file.eq_ignore_ascii_case(name));
        assert!(
            art.drop_pictures_the_theater_lacks("SNOW", found)
                .is_empty()
        );
        assert_eq!(picture(&art, "GAYARD").as_deref(), Some("GAYARD.png"));
        assert_eq!(
            art.get("GAYARD").unwrap().buildup.as_deref(),
            Some("GAYARDMK")
        );
        let mut art = registry(ini);
        let found = |name: &str| temperate.iter().any(|file| file.eq_ignore_ascii_case(name));
        assert!(
            art.drop_pictures_the_theater_lacks("TEMPERATE", found)
                .is_empty()
        );
        assert_eq!(picture(&art, "GAYARD").as_deref(), Some("GGYARD.png"));
        assert_eq!(
            art.get("GAYARD").unwrap().buildup.as_deref(),
            Some("GTYARDMK")
        );
    }

    #[test]
    fn an_object_named_without_theater_rules_takes_its_generic_twin() {
        let temperate = ["GAPOWR_A.png", "GGPOWR_A.png", "GGPOWR_A.SHP"];
        let found = |name: &str| temperate.iter().any(|file| file.eq_ignore_ascii_case(name));
        let mut art = registry("[GAPOWR_A]\nPicture=GAPOWR_A.png\nRate=200\n");
        assert!(
            art.drop_pictures_the_theater_lacks("TEMPERATE", found)
                .is_empty()
        );
        assert_eq!(picture(&art, "GAPOWR_A").as_deref(), Some("GGPOWR_A.png"));
    }
}
