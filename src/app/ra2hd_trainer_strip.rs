//! RA2 HD fork (tools/ra2hd/README.md, topic 37): with the offline
//! trainer's All Technology on, the sidebar leaves out the types that have
//! no cameo of their own (they would show the stock placeholder): the
//! civilian buildings and vehicles some side's factory reaches, and side
//! types never on a retail strip, such as the construction yards. Owner,
//! 2026-12-10. Presentation only: the types stay buildable by command.

use std::sync::Arc;

use crate::render::sidebar_cameo_atlas::SidebarCameoAtlas;
use crate::sim::world::Simulation;
use crate::ui::sidebar::cameo_order::{Cameo, CameoId};

/// `cameos` without the object cameos `atlas` has no picture for, while
/// All Technology is on; otherwise `cameos` as they are.
pub fn without_iconless(
    cameos: Arc<Vec<Cameo>>,
    sim: &Simulation,
    atlas: Option<&SidebarCameoAtlas>,
) -> Arc<Vec<Cameo>> {
    let Some(atlas) = atlas.filter(|_| sim.cheat_flags().tech_all) else {
        return cameos;
    };
    let iconless = |cameo: &Cameo| match cameo.id {
        CameoId::Object(build) => atlas.ra2hd_iconless(sim.interner().resolve(build.id)),
        CameoId::SuperWeapon(_) => false,
    };
    if !cameos.iter().any(iconless) {
        return cameos;
    }
    Arc::new(
        cameos
            .iter()
            .filter(|cameo| !iconless(cameo))
            .cloned()
            .collect(),
    )
}
