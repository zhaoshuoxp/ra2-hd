//! RA2 HD fork: the offline trainer's simulation side (fork topic 29).
//!
//! It is the union of the RA2 HD Electron trainer and VERA's own debug
//! trainer ([`super`]), built on VERA's state and hooks: every sustained
//! switch the two share is a [`CheatFlags`] field, every shared one-shot a
//! [`TrainerAction`]. What only the Electron trainer had (credits, targeted
//! heal and protection, capture, fast unit production, fast recharge) and
//! the instant win live here.
//!
//! Every change arrives as one [`TrainerCommand`] between frames. As with
//! VERA's own cheats, no replay records it: the log ends before the first
//! one. A save carries the sustained state in a trailer. Admission is
//! VERA's: an offline match's living local human house.

use std::collections::BTreeSet;

use super::{CheatFlags, DebugSessionContext, DebugToolsError, TrainerAction, trainer_write_owner};
use crate::rules::ruleset::RuleSet;
use crate::sim::intern::InternedId;
use crate::sim::world::{FrameEffects, Simulation};

/// The Electron trainer's limits.
pub const MAX_CREDITS: i32 = 10_000_000;
pub const MAX_FAST_UNIT_SECONDS: u8 = 120;
pub const MAX_TARGETS: usize = 512;
pub const MAX_PENDING_CAPTURES: usize = 64;
/// Protection holds at most this many objects at once.
pub const MAX_PROTECTED: usize = 4_096;
/// The production clock the Electron trainer counted seconds in.
const LOGIC_FRAMES_PER_SECOND: u32 = 15;

/// Instant build covers buildings and defenses; units use fast production.
pub const INSTANT_BUILD_KINDS: u8 = 0b11;
/// Infantry, vehicles, ships and aircraft.
pub const UNIT_FACTORY_KINDS: u8 = 0b11_1100;

/// The trainer's sustained switches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TrainerSettings {
    /// VERA's switches. `infinite_money` keeps at least `money_target`.
    pub flags: CheatFlags,
    /// Unit production takes at most this many seconds; 0 is off.
    pub fast_units_seconds: u8,
    /// Ready the house's charging superweapons every frame.
    pub fast_recharge: bool,
}

impl TrainerSettings {
    /// The Electron trainer's bounds on top of VERA's own.
    fn normalized(mut self) -> Self {
        self.flags.money_target = self.flags.money_target.clamp(0, super::MAX_MONEY_TARGET);
        self.flags.damage_scale = self.flags.damage_scale.min(super::MAX_DAMAGE_SCALE);
        self.fast_units_seconds = self.fast_units_seconds.min(MAX_FAST_UNIT_SECONDS);
        self
    }
}

/// One trainer input, applied between frames.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrainerCommand {
    /// Add credits; refused when the balance would pass [`MAX_CREDITS`].
    AddCredits(i32),
    /// Set the balance, `0..=MAX_CREDITS`.
    SetCredits(i32),
    /// Replace every sustained switch.
    Settings(TrainerSettings),
    /// VERA's one-shots: heal all, elite all, ready superweapons.
    Action(TrainerAction),
    Heal {
        targets: Vec<u64>,
    },
    Protect {
        targets: Vec<u64>,
    },
    Unprotect {
        targets: Vec<u64>,
    },
    ClearProtection,
    /// Take an enemy or neutral object with its passengers and occupants.
    Capture {
        target: u64,
    },
    Reveal,
    /// End the mission or skirmish as a win through the normal outcome path.
    Win,
    /// Clear the sustained switches and protection; one-shots stay.
    Reset,
    /// A loaded save's trainer state.
    Restore(TrainerSave),
}

/// What a save carries for the trainer: the sustained state and the work
/// queued for the next frame.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TrainerSave {
    pub settings: TrainerSettings,
    pub protected: Vec<u64>,
    pub pending_actions: u8,
    pub pending_captures: Vec<u64>,
    /// The trainer changed this game (VERA's `modified`), kept across saves.
    pub modified: bool,
}

impl TrainerSave {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// The fork's part of [`super::DebugToolsState`].
#[derive(Debug, Clone, Default)]
pub struct TrainerExtra {
    fast_units_seconds: u8,
    fast_recharge: bool,
    protected: BTreeSet<u64>,
    captures: Vec<u64>,
}

/// The sustained switches for the app's display.
pub fn trainer_settings(
    debug_tools: &crate::sim::world::gated::DebugTools,
) -> TrainerSettings {
    TrainerSettings {
        flags: debug_tools.flags,
        fast_units_seconds: debug_tools.ra2hd.fast_units_seconds,
        fast_recharge: debug_tools.ra2hd.fast_recharge,
    }
}

/// The save trailer's contents; empty for an untouched match.
pub fn trainer_save(debug_tools: &crate::sim::world::gated::DebugTools) -> TrainerSave {
    TrainerSave {
        settings: trainer_settings(debug_tools),
        protected: debug_tools.ra2hd.protected.iter().copied().collect(),
        pending_actions: debug_tools.pending,
        pending_captures: debug_tools.ra2hd.captures.clone(),
        modified: debug_tools.modified,
    }
}

pub fn protected_count(debug_tools: &crate::sim::world::gated::DebugTools) -> usize {
    debug_tools.ra2hd.protected.len()
}

/// Fast unit production's limit for `owner`, 0 when off.
pub fn fast_units_for(
    session: &crate::sim::scenario_session::ScenarioSession,
    debug_tools: &crate::sim::world::gated::DebugTools,
    houses: &crate::sim::houses::Houses,
    owner: InternedId,
) -> u8 {
    if super::trainer_available(session, debug_tools, houses) && debug_tools.owner == Some(owner) {
        debug_tools.ra2hd.fast_units_seconds
    } else {
        0
    }
}

/// Whether the trainer's fast production keeps a unit the exit put off
/// (TryLater) instead of the refund that follows.
pub fn waits_for_exit(
    session: &crate::sim::scenario_session::ScenarioSession,
    debug_tools: &crate::sim::world::gated::DebugTools,
    houses: &crate::sim::houses::Houses,
    production: &mut crate::sim::production::ProductionState,
    owner: InternedId,
    category: crate::sim::production::ProductionCategory,
    try_later: bool,
) -> bool {
    if !try_later || fast_units_for(session, debug_tools, houses, owner) == 0 {
        return false;
    }
    production
        .edit_factories()
        .ra2hd_hold_for_exit(owner, category)
}

/// The frames a fast-produced unit may take at most.
pub fn fast_unit_frames(seconds: u8) -> u32 {
    u32::from(seconds) * LOGIC_FRAMES_PER_SECOND
}

/// Whether the trainer reaches `house`'s objects: its owner's, and in a
/// campaign those of every other house the map puts in the player's
/// control, whose units the player commands as their own (ALL02S: Tanya is
/// the Germans', the rocketeers the Alliance's).
pub fn commands_house(
    session: &crate::sim::scenario_session::ScenarioSession,
    debug_tools: &crate::sim::world::gated::DebugTools,
    houses: &crate::sim::houses::Houses,
    house: InternedId,
) -> bool {
    debug_tools.owner == Some(house)
        || (debug_tools.owner.is_some() && Simulation::is_human_player(session, houses, house))
}

/// The trainer's sustained switches as they act on `house`'s objects:
/// invincibility on what it owns, the damage boost on what it fires.
pub fn flags_for_house(
    session: &crate::sim::scenario_session::ScenarioSession,
    debug_tools: &crate::sim::world::gated::DebugTools,
    houses: &crate::sim::houses::Houses,
    house: InternedId,
) -> CheatFlags {
    if super::trainer_available(session, debug_tools, houses)
        && commands_house(session, debug_tools, houses, house)
    {
        debug_tools.flags
    } else {
        CheatFlags::default()
    }
}

/// Under All Technology, whether some side's factory of `obj`'s kind builds
/// it (`ownable` is its `Get_Ownable` mask). The trainer's CanBuild answers
/// No for the rest, the civilian buildings: they have no factory, so the
/// strip would drop them anyway, but first the hundreds of them would fill
/// the building strip's 75 records and keep Yuri's buildings, last in the
/// type list, off it.
pub fn tech_all_reaches(
    rules: &RuleSet,
    obj: &crate::rules::object_type::ObjectType,
    ownable: u32,
) -> bool {
    let kind = Some(crate::rules::object_type::FactoryType::for_category(
        obj.category,
    ));
    let owners = rules
        .building_ids
        .iter()
        .filter_map(|id| rules.object(id))
        .filter(|factory| factory.factory_type() == kind)
        .fold(0, |mask, factory| mask | factory.owner_mask(rules));
    ownable & owners != 0
}

/// Under All Technology, the owner mask `factory` also answers for: every
/// side's mask among the factories of its kind (same `Factory=`, same
/// `Naval=`). An Allied barracks then trains Yuri infantry, as the Electron
/// trainer did, while a type no side's factory builds (a civilian building)
/// stays off the strip. Only asked while the switch is on.
pub fn tech_all_factory_mask(
    rules: &RuleSet,
    factory: &crate::rules::object_type::ObjectType,
) -> u32 {
    let kind = factory.factory_type();
    rules
        .building_ids
        .iter()
        .filter_map(|id| rules.object(id))
        .filter(|other| other.factory_type() == kind && other.naval == factory.naval)
        .fold(0, |mask, other| mask | other.owner_mask(rules))
}

/// Whether a positive hit on `target` is dropped: it is one of the
/// trainer's protected objects.
pub fn protected_target(
    session: &crate::sim::scenario_session::ScenarioSession,
    debug_tools: &crate::sim::world::gated::DebugTools,
    houses: &crate::sim::houses::Houses,
    target: &crate::sim::game_entity::GameEntity,
) -> bool {
    !debug_tools.ra2hd.protected.is_empty()
        && debug_tools.ra2hd.protected.contains(&target.stable_id())
        && commands_house(session, debug_tools, houses, target.owner())
        && super::trainer_available(session, debug_tools, houses)
}

/// Whether a crush of `victim` is skipped: crushing kills outright, outside
/// the damage filter, so invincibility and per-object protection are checked
/// here too.
pub fn spared_from_crush(
    session: &crate::sim::scenario_session::ScenarioSession,
    debug_tools: &crate::sim::world::gated::DebugTools,
    houses: &crate::sim::houses::Houses,
    victim: &crate::sim::game_entity::GameEntity,
) -> bool {
    flags_for_house(session, debug_tools, houses, victim.owner()).invincible
        || protected_target(session, debug_tools, houses, victim)
}

impl Simulation {
    /// The trainer's admission context.
    pub fn ra2hd_trainer_context(&self) -> DebugSessionContext {
        self.debug_tools.context
    }

    /// The sustained switches, for the bar's toggles.
    pub fn ra2hd_trainer_settings(&self) -> TrainerSettings {
        trainer_settings(&self.debug_tools)
    }

    /// What a save of this world carries for the trainer.
    pub fn ra2hd_trainer_save(&self) -> TrainerSave {
        trainer_save(&self.debug_tools)
    }

    pub fn ra2hd_protected_count(&self) -> usize {
        protected_count(&self.debug_tools)
    }

    /// Whether capture would take `id` now.
    pub fn ra2hd_capturable(&self, id: u64, rules: &RuleSet) -> bool {
        trainer_write_owner(&self.session, &self.debug_tools, &self.houses)
            .is_ok_and(|owner| self.capturable(owner, id, rules))
    }

    /// What the trainer changes, read for a test run's log; None without a
    /// living local human house.
    pub fn ra2hd_trainer_probe(&self) -> Option<TrainerProbe> {
        let owner = super::debug_local_owner(&self.session, &self.houses)?;
        let mut probe = TrainerProbe {
            credits: self.houses.get(&owner)?.economy().credits(),
            ..TrainerProbe::default()
        };
        for (id, entity, status) in self.substrate.entities.iter_with_status() {
            if entity.owner() != owner || !status.is_object_alive() || status.is_dying() {
                continue;
            }
            probe.objects += 1;
            probe.health += self
                .substrate
                .entities
                .health(id)
                .map_or(0, |health| i64::from(health.current()));
            if entity.veterancy.rank_kind() == crate::sim::combat::veterancy::VeterancyRank::Elite {
                probe.elite += 1;
            }
            if self
                .debug_tools
                .ra2hd
                .protected
                .contains(&entity.stable_id())
            {
                probe.protected_alive += 1;
            }
        }
        if let Some(supers) = self.super_weapons.get(&owner) {
            probe.superweapons = supers.len() as u32;
            probe.superweapons_ready = supers.values().filter(|sw| sw.is_ready()).count() as u32;
        }
        Some(probe)
    }

    /// A test run's targets: the living objects the player commands (the
    /// local house's, and in a campaign those of every house the map puts
    /// in the player's control) and the first object capture would take,
    /// structures first, in stable-id order.
    pub fn ra2hd_trainer_test_targets(&self, rules: &RuleSet) -> (Vec<u64>, Option<u64>) {
        let Some(owner) = super::debug_local_owner(&self.session, &self.houses) else {
            return (Vec::new(), None);
        };
        let ids = self.substrate.entities.keys_sorted();
        let own = ids
            .iter()
            .copied()
            .filter(|&id| self.commanded_live(owner, id))
            .collect();
        let structure = |id: &u64| {
            self.substrate.entities.get(*id).is_some_and(|entity| {
                entity.category() == crate::map::entities::EntityCategory::Structure
            })
        };
        let capturable: Vec<u64> = ids
            .into_iter()
            .filter(|&id| self.capturable(owner, id, rules))
            .collect();
        let target = capturable
            .iter()
            .copied()
            .find(structure)
            .or_else(|| capturable.first().copied());
        (own, target)
    }

    /// A test run's deploy scan: the cells within `radius` of the unit `id`
    /// where it could deploy, centred as its own deploy centres them (the
    /// origin one up and left), tested as the deploy tests them.
    pub fn ra2hd_trainer_test_deploy_cells(
        &self,
        rules: &RuleSet,
        id: u64,
        radius: i32,
    ) -> Vec<(i32, i32)> {
        let Some(entity) = self.substrate.entities.get(id) else {
            return Vec::new();
        };
        let Some(yard) = rules
            .object(self.interner.resolve(entity.type_ref()))
            .and_then(|unit| rules.object(unit.deploys_into.as_deref()?))
        else {
            return Vec::new();
        };
        let at = (
            i32::from(entity.position.rx()),
            i32::from(entity.position.ry()),
        );
        let lifted = crate::sim::build_site::LiftedUnit::read(
            &self.substrate,
            self.map.path_grid.as_deref(),
            self.map.resolved_terrain.as_ref(),
            id,
        );
        let mut cells = Vec::new();
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let (x, y) = (at.0 + dx, at.1 + dy);
                if crate::sim::build_site::can_place_building_at(
                    self.playfield_bounds(),
                    self.object_placement_scope_depth(),
                    &self.substrate.occupancy,
                    &self.substrate.raw_cell_occupation,
                    &self.substrate.entities,
                    &self.interner,
                    &self.terrain_objects,
                    &self.session,
                    &self.debug_tools,
                    &self.houses,
                    self.map.resolved_terrain.as_ref(),
                    self.map.overlay_grid.as_ref(),
                    rules,
                    Some(rules.overlay_registry()),
                    yard,
                    ((x - 1) as i16, (y - 1) as i16),
                    None,
                    None,
                    Some(&lifted),
                ) {
                    cells.push((x, y));
                }
            }
        }
        cells
    }
}

/// [`Simulation::ra2hd_trainer_probe`]: the local house's state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrainerProbe {
    pub credits: i32,
    pub objects: u32,
    pub health: i64,
    pub elite: u32,
    pub protected_alive: u32,
    pub superweapons: u32,
    pub superweapons_ready: u32,
}

impl Simulation {
    /// End the fork's own switches, protection and queued captures; VERA's
    /// Reset All ends its own beside it.
    pub fn clear_ra2hd_trainer(&mut self) {
        self.note_revision();
        self.debug_tools.ra2hd = TrainerExtra::default();
    }

    /// Apply one trainer command for the local player. Like VERA's cheats it
    /// is not recorded: the caller closes an untouched world's replay log
    /// first.
    pub fn apply_ra2hd_trainer(
        &mut self,
        command: &TrainerCommand,
        rules: &RuleSet,
    ) -> Result<(), DebugToolsError> {
        if !self.ra2hd_trainer_acts(command, rules)? {
            return Ok(());
        }
        let owner = trainer_write_owner(&self.session, &self.debug_tools, &self.houses)?;
        self.note_revision();
        match command {
            TrainerCommand::AddCredits(amount) => {
                crate::sim::credit_income::add_credits(&mut self.houses, owner, *amount);
            }
            TrainerCommand::SetCredits(amount) => {
                let target = (*amount).clamp(0, MAX_CREDITS);
                if let Some(house) = self.houses.get_mut(&owner) {
                    let credits = house.economy().credits();
                    // Add_Credits stays the balance owner, as for VERA's
                    // money target.
                    house
                        .economy_mut()
                        .add_credits(target.wrapping_sub(credits));
                }
            }
            TrainerCommand::Settings(settings) => self.set_ra2hd_settings(owner, *settings)?,
            TrainerCommand::Action(action) => self.request_trainer_action(*action)?,
            TrainerCommand::Heal { targets } => self.heal_targets(owner, targets, rules),
            TrainerCommand::Protect { targets } => {
                for &id in targets.iter().take(MAX_TARGETS) {
                    if self.debug_tools.ra2hd.protected.len() >= MAX_PROTECTED {
                        break;
                    }
                    if self.commanded_live(owner, id) {
                        self.debug_tools.ra2hd.protected.insert(id);
                    }
                }
            }
            TrainerCommand::Unprotect { targets } => {
                for id in targets.iter().take(MAX_TARGETS) {
                    self.debug_tools.ra2hd.protected.remove(id);
                }
            }
            TrainerCommand::ClearProtection => self.debug_tools.ra2hd.protected.clear(),
            TrainerCommand::Capture { target } => {
                if !self.debug_tools.ra2hd.captures.contains(target) {
                    self.debug_tools.ra2hd.captures.push(*target);
                }
            }
            TrainerCommand::Reveal => {
                // The Spy Satellite's MapClass::Reveal, as VERA's skirmish
                // SpySat cheat.
                self.house_maps().set_explored(owner, true, rules);
            }
            // The win is VERA's TAction 67 producer, which only builds with
            // `dev-overlays` (the RA2 HD client always has it).
            #[cfg(feature = "dev-overlays")]
            TrainerCommand::Win => {
                if !self.dev_trigger_current_house_outcome(
                    rules,
                    crate::sim::house_state::HouseOutcomeKind::Victory,
                ) {
                    return Err(DebugToolsError::Refused);
                }
            }
            #[cfg(not(feature = "dev-overlays"))]
            TrainerCommand::Win => return Err(DebugToolsError::Refused),
            TrainerCommand::Reset => {
                self.set_ra2hd_settings(owner, TrainerSettings::default())?;
                self.clear_ra2hd_trainer();
            }
            TrainerCommand::Restore(save) => {
                self.set_ra2hd_settings(owner, save.settings)?;
                self.debug_tools.ra2hd.protected = save
                    .protected
                    .iter()
                    .copied()
                    .filter(|&id| self.commanded_live(owner, id))
                    .take(MAX_PROTECTED)
                    .collect();
                self.debug_tools.pending |= save.pending_actions & 0b111;
                self.debug_tools.ra2hd.captures = save
                    .pending_captures
                    .iter()
                    .copied()
                    .take(MAX_PENDING_CAPTURES)
                    .collect();
            }
        }
        self.debug_tools.owner = Some(owner);
        self.debug_tools.modified = true;
        Ok(())
    }

    /// Whether `command` would change the game now: false for one with
    /// nothing to do (healing whole units, a reset with nothing on), which
    /// neither marks the game as changed nor ends its recording, and an
    /// error for a refused one.
    pub fn ra2hd_trainer_acts(
        &self,
        command: &TrainerCommand,
        rules: &RuleSet,
    ) -> Result<bool, DebugToolsError> {
        let owner = trainer_write_owner(&self.session, &self.debug_tools, &self.houses)?;
        let tools = &self.debug_tools;
        let targets_any = |targets: &[u64], acts: &dyn Fn(u64) -> bool| {
            targets.iter().take(MAX_TARGETS).any(|&id| acts(id))
        };
        Ok(match command {
            TrainerCommand::AddCredits(amount) => {
                let credits = self
                    .houses
                    .get(&owner)
                    .map_or(0, |house| house.economy().credits());
                if *amount <= 0
                    || credits
                        .checked_add(*amount)
                        .is_none_or(|total| total > MAX_CREDITS)
                {
                    return Err(DebugToolsError::Refused);
                }
                true
            }
            TrainerCommand::Settings(settings) => {
                settings.normalized() != self.ra2hd_trainer_settings()
            }
            TrainerCommand::Heal { targets } => targets_any(targets, &|id| {
                self.commanded_live(owner, id) && self.healed_strength(id, rules).is_some()
            }),
            TrainerCommand::Protect { targets } => targets_any(targets, &|id| {
                self.commanded_live(owner, id) && !tools.ra2hd.protected.contains(&id)
            }),
            TrainerCommand::Unprotect { targets } => {
                targets_any(targets, &|id| tools.ra2hd.protected.contains(&id))
            }
            TrainerCommand::ClearProtection => !tools.ra2hd.protected.is_empty(),
            TrainerCommand::Capture { target } => {
                if !self.capturable(owner, *target, rules)
                    || tools.ra2hd.captures.len() >= MAX_PENDING_CAPTURES
                {
                    return Err(DebugToolsError::Refused);
                }
                true
            }
            TrainerCommand::Reset => {
                self.ra2hd_trainer_settings() != TrainerSettings::default()
                    || !tools.ra2hd.protected.is_empty()
                    || !tools.ra2hd.captures.is_empty()
                    || tools.pending != 0
            }
            TrainerCommand::SetCredits(_)
            | TrainerCommand::Action(_)
            | TrainerCommand::Reveal
            | TrainerCommand::Win
            | TrainerCommand::Restore(_) => true,
        })
    }

    /// The full strength healing gives object `id`; None when it has it.
    fn healed_strength(&self, id: u64, rules: &RuleSet) -> Option<i32> {
        let entity = self.substrate.entities.get(id)?;
        let strength = self
            .interner
            .object_type(entity.type_ref(), rules)?
            .strength;
        let health = self.substrate.entities.health(id)?;
        (strength > health.current()).then_some(strength)
    }

    fn set_ra2hd_settings(
        &mut self,
        owner: InternedId,
        settings: TrainerSettings,
    ) -> Result<(), DebugToolsError> {
        let settings = settings.normalized();
        self.set_cheat_flags(settings.flags)?;
        self.debug_tools.owner = Some(owner);
        self.debug_tools.ra2hd.fast_units_seconds = settings.fast_units_seconds;
        self.debug_tools.ra2hd.fast_recharge = settings.fast_recharge;
        Ok(())
    }

    /// A living object of `owner`'s or of another house the player
    /// commands (see [`commands_house`]).
    fn commanded_live(&self, owner: InternedId, id: u64) -> bool {
        let entities = &self.substrate.entities;
        entities.get_with_status(id).is_some_and(|(entity, status)| {
            (entity.owner() == owner
                || Self::is_human_player(&self.session, &self.houses, entity.owner()))
                && status.is_object_alive()
                && !status.is_dying()
                && entities.health(id).is_some_and(|health| health.current() > 0)
        })
    }

    /// An enemy or neutral object: alive, not the local player's, and not
    /// another human's.
    fn capturable(&self, owner: InternedId, id: u64, rules: &RuleSet) -> bool {
        let entities = &self.substrate.entities;
        entities.get_with_status(id).is_some_and(|(entity, status)| {
            let house = entity.owner();
            house != owner
                && status.is_object_alive()
                && !status.is_dying()
                && entities.health(id).is_some_and(|health| health.current() > 0)
                && self
                    .houses
                    .get(&house)
                    .is_none_or(|state| !state.is_controlled_by_human(self.session.rule_policy()))
                // An empty map garrison goes straight back to the civilian
                // house (CheckAutoSellOrCivilian 0x00458200), so it cannot
                // be held; an occupied one is taken with its occupants.
                && !(entity.passenger_role().occupants().is_empty()
                    && self.object_type(entity.type_ref(), rules).is_some_and(|object| {
                        crate::sim::passenger::uses_civilian_garrison_ownership(
                            &self.type_tech_levels,
                            entity,
                            object,
                        )
                    }))
        })
    }

    /// Heal the selected objects to full, as VERA's heal-all does for every
    /// object.
    fn heal_targets(&mut self, owner: InternedId, targets: &[u64], rules: &RuleSet) {
        let mut healed_structures = Vec::new();
        for &id in targets.iter().take(MAX_TARGETS) {
            if !self.commanded_live(owner, id) {
                continue;
            }
            let Some(entity) = self.substrate.entities.get(id) else {
                continue;
            };
            let structure = entity.category() == crate::map::entities::EntityCategory::Structure;
            let Some(strength) = self.healed_strength(id, rules) else {
                continue;
            };
            if let Some(health) = self.substrate.entities.health_mut(id) {
                health.set(strength);
                if structure {
                    healed_structures.push((id, strength));
                }
            }
        }
        if !healed_structures.is_empty() {
            Self::invalidate_house_power(&self.houses, &mut self.power_states, owner, true);
        }
        self.show_structures_healed(&healed_structures, rules);
    }

    /// Structures a cheat set to full health lose their damaged art and
    /// smoke, as repaired ones do; health alone leaves both.
    pub(super) fn show_structures_healed(&mut self, healed: &[(u64, i32)], rules: &RuleSet) {
        for &(id, strength) in healed {
            if let Some(estimate) = self.substrate.entities.estimated_health_mut(id) {
                estimate.reset(strength);
            }
            self.refresh_building_damage_state(id, rules);
            Self::retire_damage_smoke_after_heal(&self.interner, &mut self.substrate, id, rules);
        }
    }

    /// At the master-frame boundary, before VERA's [`Self::apply_debug_tools`]:
    /// queue fast recharge, drop protection that no longer applies, and take
    /// the queued captures through the owner-change path.
    pub fn apply_ra2hd_trainer_at_frame(
        &mut self,
        rules: &RuleSet,
        registry: Option<&crate::rules::overlay_types::OverlayTypeRegistry>,
        effects: &mut FrameEffects<'_>,
    ) {
        let Ok(owner) = trainer_write_owner(&self.session, &self.debug_tools, &self.houses) else {
            return;
        };
        if self.debug_tools.owner != Some(owner) {
            return;
        }
        if self.debug_tools.ra2hd.fast_recharge {
            self.debug_tools.pending |= 4;
        }
        if !self.debug_tools.ra2hd.protected.is_empty() {
            let (entities, session, debug_tools, houses) = (
                &self.substrate.entities,
                &self.session,
                &self.debug_tools,
                &self.houses,
            );
            // An object that leaves the houses the player commands loses
            // its protection.
            let kept: BTreeSet<u64> = debug_tools
                .ra2hd
                .protected
                .iter()
                .copied()
                .filter(|&id| {
                    entities.get_with_status(id).is_some_and(|(entity, status)| {
                        commands_house(session, debug_tools, houses, entity.owner())
                            && !status.is_dying()
                    })
                })
                .collect();
            self.debug_tools.ra2hd.protected = kept;
        }
        let captures = std::mem::take(&mut self.debug_tools.ra2hd.captures);
        for target in captures {
            if !self.capturable(owner, target, rules) {
                continue;
            }
            let Some(entity) = self.substrate.entities.get(target) else {
                continue;
            };
            let role = entity.passenger_role();
            let mut carried: Vec<u64> = role
                .cargo()
                .map(|cargo| cargo.passengers().to_vec())
                .unwrap_or_default();
            carried.extend_from_slice(role.occupants().ids());
            self.note_revision();
            self.change_owner_with_rules(target, owner, rules, registry, effects);
            for id in carried {
                if self
                    .substrate
                    .entities
                    .get(id)
                    .is_some_and(|entity| entity.owner() != owner)
                {
                    self.change_owner_with_rules(id, owner, rules, registry, effects);
                }
            }
        }
    }
}

#[cfg(all(test, tests_sim_p_s))]
mod tests {
    use super::*;

    /// Under All Technology a type is reached when some side's factory of
    /// its kind builds it: Yuri's power plant is, a civilian building is not.
    #[test]
    fn all_technology_reaches_only_what_some_factory_builds() {
        let rules = RuleSet::from_ini(&crate::rules::ini_parser::IniFile::from_str(
            "[Countries]\n0=Americans\n1=YuriCountry\n2=Neutral\n\
             [InfantryTypes]\n0=INIT\n\
             [BuildingTypes]\n0=GACNST\n1=YACNST\n2=YAPOWR\n3=GAPILE\n4=CAHOSP\n\
             [INIT]\nOwner=YuriCountry\n\
             [GACNST]\nOwner=Americans\nFactory=BuildingType\n\
             [YACNST]\nOwner=YuriCountry\nFactory=BuildingType\n\
             [YAPOWR]\nOwner=YuriCountry\n\
             [GAPILE]\nOwner=Americans\nFactory=InfantryType\n\
             [CAHOSP]\nOwner=Neutral\n",
        ))
        .unwrap();
        let reaches = |name: &str| {
            let obj = rules.object(name).unwrap();
            tech_all_reaches(&rules, obj, obj.owner_mask(&rules))
        };
        assert!(reaches("YAPOWR"));
        assert!(reaches("GACNST"));
        assert!(!reaches("CAHOSP"));
        // These rules have no Yuri barracks, so no factory trains INIT.
        assert!(!reaches("INIT"));
    }
    use crate::sim::game_entity::GameEntity;
    use crate::sim::house_state::HouseState;

    fn offline() -> (Simulation, InternedId, InternedId) {
        let mut sim = Simulation::new();
        let owner = sim.interner.intern("Allies");
        let enemy = sim.interner.intern("Enemy");
        sim.houses
            .register(HouseState::new(owner, 0, None, true, 500, 10));
        sim.houses
            .register(HouseState::new(enemy, 1, None, false, 0, 10));
        sim.session.set_current_house_for_test(Some(owner));
        sim.set_debug_session_context(DebugSessionContext::Offline);
        let ty = sim.interner.intern("E1");
        for (id, house) in [(1, owner), (2, owner), (3, enemy)] {
            sim.substrate
                .entities
                .insert_pair(GameEntity::new_at_frame_zero_for_test(
                    id,
                    1,
                    1,
                    0,
                    0,
                    house,
                    crate::sim::combat::Health::new(10),
                    ty,
                    crate::map::entities::EntityCategory::Infantry,
                    0,
                    1,
                    false,
                ));
        }
        (sim, owner, enemy)
    }

    fn rules() -> RuleSet {
        RuleSet::from_ini(&crate::rules::ini_parser::IniFile::from_str(
            "[InfantryTypes]\n0=E1\n[E1]\nStrength=100\n",
        ))
        .unwrap()
    }

    #[test]
    fn credits_follow_the_electron_limits() {
        let (mut sim, owner, _) = offline();
        let rules = rules();
        sim.apply_ra2hd_trainer(&TrainerCommand::AddCredits(1000), &rules)
            .unwrap();
        assert_eq!(sim.houses[&owner].economy().credits(), 1500);
        assert_eq!(
            sim.apply_ra2hd_trainer(&TrainerCommand::AddCredits(MAX_CREDITS), &rules),
            Err(DebugToolsError::Refused)
        );
        sim.apply_ra2hd_trainer(&TrainerCommand::SetCredits(i32::MAX), &rules)
            .unwrap();
        assert_eq!(sim.houses[&owner].economy().credits(), MAX_CREDITS);
        sim.apply_ra2hd_trainer(&TrainerCommand::SetCredits(-5), &rules)
            .unwrap();
        assert_eq!(sim.houses[&owner].economy().credits(), 0);
        assert!(sim.trainer_modified());
    }

    /// A command with nothing to do, or a refused one, leaves the game as it
    /// was: not marked as changed, so its recording goes on.
    #[test]
    fn a_command_with_nothing_to_do_does_not_change_the_game() {
        let (mut sim, _, _) = offline();
        let rules = rules();
        for command in [
            TrainerCommand::Reset,
            TrainerCommand::ClearProtection,
            TrainerCommand::Unprotect { targets: vec![1] },
            TrainerCommand::Heal { targets: vec![3] },
            TrainerCommand::Settings(TrainerSettings::default()),
        ] {
            assert_eq!(sim.ra2hd_trainer_acts(&command, &rules), Ok(false));
            sim.apply_ra2hd_trainer(&command, &rules).unwrap();
        }
        assert_eq!(
            sim.ra2hd_trainer_acts(&TrainerCommand::AddCredits(MAX_CREDITS), &rules),
            Err(DebugToolsError::Refused)
        );
        assert!(!sim.trainer_modified());
        let heal = TrainerCommand::Heal { targets: vec![1] };
        assert_eq!(sim.ra2hd_trainer_acts(&heal, &rules), Ok(true));
        sim.apply_ra2hd_trainer(&heal, &rules).unwrap();
        assert!(sim.trainer_modified());
        assert_eq!(sim.ra2hd_trainer_acts(&heal, &rules), Ok(false), "healed");
    }

    #[test]
    fn heal_and_protect_take_only_the_local_players_targets() {
        let (mut sim, owner, _) = offline();
        let rules = rules();
        sim.apply_ra2hd_trainer(
            &TrainerCommand::Heal {
                targets: vec![1, 3],
            },
            &rules,
        )
        .unwrap();
        assert_eq!(sim.entities().health(1).unwrap().current(), 100);
        assert_eq!(sim.entities().health(2).unwrap().current(), 10);
        assert_eq!(sim.entities().health(3).unwrap().current(), 10);
        sim.apply_ra2hd_trainer(
            &TrainerCommand::Protect {
                targets: vec![1, 2, 3],
            },
            &rules,
        )
        .unwrap();
        assert_eq!(protected_count(&sim.debug_tools), 2);
        let target = sim.entities().get(1).unwrap();
        assert!(protected_target(
            &sim.session,
            &sim.debug_tools,
            &sim.houses,
            target
        ));
        sim.apply_ra2hd_trainer(&TrainerCommand::Unprotect { targets: vec![1] }, &rules)
            .unwrap();
        assert_eq!(protected_count(&sim.debug_tools), 1);
        // An owner change clears protection at the next frame boundary.
        sim.substrate
            .entities
            .get_mut(2)
            .unwrap()
            .set_owner_for_test(sim.interner.intern("Enemy"));
        sim.apply_ra2hd_trainer_at_frame(&rules, None, &mut FrameEffects::default());
        assert_eq!(protected_count(&sim.debug_tools), 0);
        let _ = owner;
    }

    #[test]
    fn crushing_spares_only_protected_or_invincible_objects() {
        let (mut sim, _, _) = offline();
        let rules = rules();
        sim.apply_ra2hd_trainer(&TrainerCommand::Protect { targets: vec![1] }, &rules)
            .unwrap();
        let spared = |sim: &Simulation, id| {
            spared_from_crush(
                &sim.session,
                &sim.debug_tools,
                &sim.houses,
                sim.entities().get(id).unwrap(),
            )
        };
        assert!(spared(&sim, 1));
        assert!(!spared(&sim, 2));
        assert!(!spared(&sim, 3));
        sim.debug_tools.flags.invincible = true;
        assert!(spared(&sim, 2));
        assert!(!spared(&sim, 3));
    }

    #[test]
    fn a_house_the_player_commands_takes_the_trainer_too() {
        let (mut sim, owner, _) = offline();
        let rules = rules();
        // ALL02S: Tanya is the Germans', a house the map gives the player.
        let germans = sim.interner.intern("Germans");
        let mut house = HouseState::new(germans, 2, None, false, 0, 10);
        house.set_player_control_for_test(true);
        sim.houses.register(house);
        sim.session.set_game_mode(
            crate::sim::scenario_session::ScenarioGameMode::from_legacy_nonzero(false),
        );
        sim.substrate
            .entities
            .get_mut(2)
            .unwrap()
            .set_owner_for_test(germans);
        sim.apply_ra2hd_trainer(
            &TrainerCommand::Heal {
                targets: vec![2, 3],
            },
            &rules,
        )
        .unwrap();
        assert_eq!(sim.entities().health(2).unwrap().current(), 100);
        assert_eq!(sim.entities().health(3).unwrap().current(), 10);
        sim.apply_ra2hd_trainer(
            &TrainerCommand::Protect {
                targets: vec![2, 3],
            },
            &rules,
        )
        .unwrap();
        assert_eq!(protected_count(&sim.debug_tools), 1);
        sim.apply_ra2hd_trainer_at_frame(&rules, None, &mut FrameEffects::default());
        assert_eq!(protected_count(&sim.debug_tools), 1);
        let target = sim.entities().get(2).unwrap();
        assert!(protected_target(
            &sim.session,
            &sim.debug_tools,
            &sim.houses,
            target
        ));
        assert!(commands_house(
            &sim.session,
            &sim.debug_tools,
            &sim.houses,
            germans
        ));
        assert!(commands_house(
            &sim.session,
            &sim.debug_tools,
            &sim.houses,
            owner
        ));
    }

    #[test]
    fn settings_reset_and_save_round_trip() {
        let (mut sim, _, _) = offline();
        let rules = rules();
        let settings = TrainerSettings {
            flags: CheatFlags {
                infinite_money: true,
                money_target: i32::MAX,
                instant_build: true,
                ..Default::default()
            },
            fast_units_seconds: 200,
            fast_recharge: true,
        };
        sim.apply_ra2hd_trainer(&TrainerCommand::Settings(settings), &rules)
            .unwrap();
        sim.apply_ra2hd_trainer(&TrainerCommand::Protect { targets: vec![1] }, &rules)
            .unwrap();
        let saved = trainer_save(&sim.debug_tools);
        assert_eq!(
            saved.settings.flags.money_target,
            super::super::MAX_MONEY_TARGET
        );
        assert_eq!(saved.settings.fast_units_seconds, MAX_FAST_UNIT_SECONDS);
        let json = serde_json::to_string(&saved).unwrap();
        let restored = TrainerCommand::Restore(serde_json::from_str(&json).unwrap());
        sim.apply_ra2hd_trainer(&TrainerCommand::Reset, &rules)
            .unwrap();
        // Reset ends every effect; the game stays marked as changed, so its
        // saves still carry the trainer's record.
        let after_reset = trainer_save(&sim.debug_tools);
        assert!(after_reset.modified);
        assert!(
            TrainerSave {
                modified: false,
                ..after_reset
            }
            .is_empty()
        );
        sim.apply_ra2hd_trainer(&restored, &rules).unwrap();
        assert_eq!(trainer_save(&sim.debug_tools), saved);
    }

    #[test]
    fn replays_and_network_games_refuse_every_command() {
        let (mut sim, _, _) = offline();
        let rules = rules();
        sim.set_debug_session_context(DebugSessionContext::Replay);
        assert_eq!(
            sim.apply_ra2hd_trainer(&TrainerCommand::AddCredits(10), &rules),
            Err(DebugToolsError::Unavailable)
        );
        // Network sessions refuse it outright.
        let (mut sim, _, _) = offline();
        sim.set_debug_session_context(DebugSessionContext::Network);
        assert_eq!(
            sim.apply_ra2hd_trainer(&TrainerCommand::AddCredits(10), &rules),
            Err(DebugToolsError::Unavailable)
        );
    }

    #[test]
    fn capture_takes_only_enemy_objects_and_applies_at_the_frame() {
        let (mut sim, owner, _) = offline();
        let rules = rules();
        assert_eq!(
            sim.apply_ra2hd_trainer(&TrainerCommand::Capture { target: 1 }, &rules),
            Err(DebugToolsError::Refused)
        );
        sim.apply_ra2hd_trainer(&TrainerCommand::Capture { target: 3 }, &rules)
            .unwrap();
        assert_ne!(sim.entities().get(3).unwrap().owner(), owner);
        sim.apply_ra2hd_trainer_at_frame(&rules, None, &mut FrameEffects::default());
        assert_eq!(sim.entities().get(3).unwrap().owner(), owner);
    }

    #[test]
    fn full_power_adds_the_electron_supply() {
        let (mut sim, owner, _) = offline();
        let mut power = crate::sim::power_system::PowerState::settled_for_test();
        power.set_total_output_for_test(300);
        power.set_total_drain_for_test(200);
        sim.power_states.map_mut_for_test().insert(owner, power);
        let flags = |on| CheatFlags {
            infinite_power: on,
            ..CheatFlags::default()
        };
        sim.set_cheat_flags(flags(true)).unwrap();
        assert_eq!(
            sim.power_states[&owner].effective_totals(),
            (300 + crate::sim::power_system::TRAINER_POWER_SUPPLY, 200)
        );
        // The retained native totals stay as assessed.
        assert_eq!(sim.power_states[&owner].total_output(), 300);
        sim.set_cheat_flags(flags(false)).unwrap();
        assert_eq!(sim.power_states[&owner].effective_totals(), (300, 200));
    }

    #[test]
    fn capture_refuses_an_empty_map_garrison() {
        let (mut sim, _, enemy) = offline();
        let rules = RuleSet::from_ini(&crate::rules::ini_parser::IniFile::from_str(
            "[InfantryTypes]\n0=E1\n[E1]\nStrength=100\n\
             [BuildingTypes]\n0=CAGARR\n1=CABUNK\n\
             [CAGARR]\nStrength=100\nCanBeOccupied=yes\nTechLevel=-1\n\
             [CABUNK]\nStrength=100\nCanBeOccupied=yes\nTechLevel=1\n",
        ))
        .unwrap();
        for (id, name) in [(4, "CAGARR"), (5, "CABUNK")] {
            let ty = sim.interner.intern(name);
            sim.substrate
                .entities
                .insert_pair(GameEntity::new_at_frame_zero_for_test(
                    id,
                    1,
                    1,
                    0,
                    0,
                    enemy,
                    crate::sim::combat::Health::new(10),
                    ty,
                    crate::map::entities::EntityCategory::Structure,
                    0,
                    1,
                    false,
                ));
        }
        // The empty map garrison would go back to the civilians at once.
        assert!(!sim.ra2hd_capturable(4, &rules));
        assert_eq!(
            sim.apply_ra2hd_trainer(&TrainerCommand::Capture { target: 4 }, &rules),
            Err(DebugToolsError::Refused)
        );
        // A buildable garrisonable building keeps its new owner.
        assert!(sim.ra2hd_capturable(5, &rules));
    }
}
