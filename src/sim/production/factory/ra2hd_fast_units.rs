//! RA2 HD fork: the trainer's fast unit production (topic 29).
//!
//! The Electron trainer's rule: a unit takes at most the chosen seconds,
//! `min(native, seconds x 15)` frames. Each step is still paid through
//! [`Factory::advance_one_step`], so a short wallet holds the build as a
//! normal step would.

use super::{FactoryEdit, PRODUCTION_STEPS, StepOutcome, factory_kind_bit};
use crate::sim::cheats::ra2hd_trainer::{UNIT_FACTORY_KINDS, fast_unit_frames};
use crate::sim::intern::InternedId;

impl FactoryEdit<'_> {
    /// After the FactoryAI sweep: cap the owner's running unit builds at
    /// `seconds`. A rate of a frame or more per step only lowers the step
    /// rate; a faster limit takes the missing steps this frame.
    pub(in crate::sim::production) fn ra2hd_fast_units(
        &mut self,
        houses: &mut crate::sim::houses::Houses,
        frame: u32,
        owner: InternedId,
        seconds: u8,
    ) {
        let limit = fast_unit_frames(seconds).max(1) as i32;
        let steps = i32::from(PRODUCTION_STEPS);
        let now = frame as i32;
        let registry = &mut *self.registry;
        for (_, holder) in &registry.construction_order {
            let Some(factory) = registry.factories.get_mut(holder) else {
                continue;
            };
            if factory.owner != owner
                || UNIT_FACTORY_KINDS & factory_kind_bit(factory.category) == 0
                || factory.object.is_none()
                || factory.suspended
                || factory.progress >= PRODUCTION_STEPS
                || factory.step_rate_frames == 0
            {
                continue;
            }
            if limit >= steps {
                let rate = (limit / steps) as u16;
                if factory.step_rate_frames > rate {
                    factory.step_rate_frames = rate;
                }
                if factory.step_timer.remaining(now) > i32::from(rate) {
                    factory.step_timer.start(now, i32::from(rate));
                }
                continue;
            }
            factory.step_rate_frames = 1;
            if factory.step_timer.remaining(now) > 1 {
                factory.step_timer.start(now, 1);
            }
            let Some(house) = houses.get_mut(&owner) else {
                continue;
            };
            // The sweep took one step; take the rest of this frame's share.
            let per_frame = (steps + limit - 1) / limit;
            for _ in 1..per_frame {
                factory.on_hold = false;
                match factory.advance_one_step(house.economy_mut()) {
                    StepOutcome::Stepped => {}
                    StepOutcome::Completed => {
                        factory.step_rate_frames = 0;
                        factory.step_timer.start(now, 0);
                        break;
                    }
                    _ => break,
                }
            }
        }
    }
}
