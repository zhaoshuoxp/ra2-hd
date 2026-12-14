//! RA2 HD fork: the trainer's fast unit production (topic 29).
//!
//! The Electron trainer's rule: a unit takes at most the chosen seconds,
//! `min(native, seconds x 15)` frames. Each step is still charged
//! (`Factory::next_step_charge`) and paid by the house, through the caller's
//! `pay`, so a short wallet holds the build as a normal step would.
//!
//! Since upstream v0.5.0 this file is in the production crate, below the
//! houses, the session and the trainer's state: the caller in the runtime
//! crate (`production/factory_lifecycle.rs`) passes the limit, the unit
//! kinds and the payment in, and the busy-exit question that needs the
//! trainer's state is `sim/ra2hd_trainer.rs`'s `waits_for_exit`.
//!
//! A finished unit whose producer is still busy letting the last one out
//! (the exit's TryLater) stays held and asks to exit again next frame,
//! where retail abandons and refunds it: retail builds never finish that
//! close together, fast ones do every few frames.

use super::{FactoryEdit, FactoryHolder, PRODUCTION_STEPS, StepOutcome, factory_kind_bit};
use crate::sim::intern::InternedId;
use crate::sim::production::production_types::ProductionCategory;

impl FactoryEdit<'_> {
    /// After the FactoryAI sweep: cap the owner's running builds of
    /// `unit_kinds` (factory kind bits) at `limit_frames`. A rate of a frame
    /// or more per step only lowers the step rate; a faster limit takes the
    /// missing steps this frame, each charged to the owner through `pay`
    /// (true when the house had the credits and paid them).
    pub fn ra2hd_fast_units(
        &mut self,
        frame: u32,
        owner: InternedId,
        limit_frames: u32,
        unit_kinds: u8,
        mut pay: impl FnMut(i32) -> bool,
    ) {
        let limit = limit_frames.max(1) as i32;
        let steps = i32::from(PRODUCTION_STEPS);
        let now = frame as i32;
        let registry = &mut *self.registry;
        for (_, holder) in &registry.construction_order {
            let Some(factory) = registry.factories.get_mut(holder) else {
                continue;
            };
            if factory.owner != owner
                || unit_kinds & factory_kind_bit(factory.category) == 0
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
            // The sweep took one step; take the rest of this frame's share.
            let per_frame = (steps + limit - 1) / limit;
            for _ in 1..per_frame {
                factory.on_hold = false;
                let Some(charge) = factory.next_step_charge() else {
                    break;
                };
                let paid = pay(charge);
                match factory.apply_step_result(charge, paid) {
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

    /// Keep `owner`'s finished `category` unit held for another exit try:
    /// marked changed, so the sidebar's PLACE comes again next frame. False
    /// without a finished unit.
    pub fn ra2hd_hold_for_exit(
        &mut self,
        owner: InternedId,
        category: ProductionCategory,
    ) -> bool {
        let Some(factory) = self
            .registry
            .factories
            .get_mut(&FactoryHolder::House(owner, category))
        else {
            return false;
        };
        if factory.object.is_none() || factory.progress < PRODUCTION_STEPS {
            return false;
        }
        factory.changed = true;
        true
    }
}
