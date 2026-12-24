//! Debug-only transport timeline for the simulation.
//!
//! Recording keeps a small record (the post-tick game state and the active
//! tuning) for every fixed tick, plus periodic full fluid keyframes. Rewinding
//! restores the nearest keyframe at or before the target and replays the
//! recorded ticks from there, so history costs a keyframe every
//! [`KEYFRAME_INTERVAL`] ticks instead of a full fluid copy every tick.

use std::collections::VecDeque;

use bevy::prelude::*;

use crate::fire::{FireFluidSnapshot, FireTuning};
use crate::game::GameState;

use super::resources::{advance_tick, fire_input, FireSimulation};

const MAX_TIMELINE_TICKS: usize = 1024;
const KEYFRAME_INTERVAL: usize = 30;

#[derive(Clone)]
struct TickRecord {
    game: GameState,
    tuning: FireTuning,
}

#[derive(Clone)]
struct Keyframe {
    tick: usize,
    game: GameState,
    fluid: FireFluidSnapshot,
    warmed: bool,
}

/// The debug transport's recorded timeline.
#[derive(Resource, Default)]
pub(crate) struct DevPlayback {
    recording: bool,
    baseline: Option<Keyframe>,
    /// Transitions for ticks `base_tick + 1 ..= base_tick + records.len()`.
    records: VecDeque<TickRecord>,
    /// Keyframe at `base_tick`, plus one every [`KEYFRAME_INTERVAL`] ticks.
    keyframes: VecDeque<Keyframe>,
    base_tick: usize,
    cursor: usize,
}

impl DevPlayback {
    /// Start recording a fresh baseline when the dev window opens, and drop the
    /// timeline when it closes.
    pub(crate) fn sync_recording(
        &mut self,
        enabled: bool,
        game: &GameState,
        fire: &FireSimulation,
    ) {
        if self.recording == enabled {
            return;
        }
        self.recording = enabled;
        self.records.clear();
        self.keyframes.clear();
        self.baseline = None;
        self.base_tick = 0;
        self.cursor = 0;
        if enabled {
            let baseline = Keyframe {
                tick: 0,
                game: game.clone(),
                fluid: fire.fluid.snapshot(),
                warmed: fire.warmed(),
            };
            self.keyframes.push_back(baseline.clone());
            self.baseline = Some(baseline);
        }
    }

    /// Record the tick that just finished.
    pub(crate) fn record_tick(&mut self, game: &GameState, fire: &FireSimulation) {
        if !self.recording {
            return;
        }
        if self.cursor < self.end_tick() {
            self.truncate_future();
        }
        let tuning = fire.fluid.tuning();
        let tick = self.cursor + 1;
        self.records.push_back(TickRecord {
            game: game.clone(),
            tuning,
        });
        self.cursor = tick;
        if tick % KEYFRAME_INTERVAL == 0 {
            self.keyframes.push_back(Keyframe {
                tick,
                game: game.clone(),
                fluid: fire.fluid.snapshot(),
                warmed: fire.warmed(),
            });
        }
        self.trim();
    }

    /// Drop recorded ticks after the cursor, for example after a paused tuning
    /// change made the future branch stale.
    pub(crate) fn truncate_future(&mut self) {
        let keep = self.cursor.saturating_sub(self.base_tick);
        while self.records.len() > keep {
            self.records.pop_back();
        }
        while self
            .keyframes
            .back()
            .is_some_and(|keyframe| keyframe.tick > self.cursor)
        {
            self.keyframes.pop_back();
        }
    }

    /// Advance the transport by `ticks`, replaying recorded ticks when they
    /// exist and simulating new ones at the live edge.
    pub(crate) fn step_forward(
        &mut self,
        ticks: usize,
        game: &mut GameState,
        fire: &mut FireSimulation,
        images: &mut Assets<Image>,
    ) {
        if ticks == 0 || !self.recording {
            return;
        }
        let target = self.cursor.saturating_add(ticks);
        let end = self.end_tick();
        if target <= end {
            self.seek_to(target, game, fire);
        } else {
            if self.cursor < end {
                self.seek_to(end, game, fire);
            }
            while self.cursor < target {
                advance_tick(game, fire);
                self.record_tick(game, fire);
            }
        }
        fire.render(images);
    }

    /// Step the transport backwards, restoring a keyframe and replaying up to
    /// the requested tick.
    pub(crate) fn step_back(
        &mut self,
        ticks: usize,
        game: &mut GameState,
        fire: &mut FireSimulation,
        images: &mut Assets<Image>,
    ) {
        if ticks == 0 || !self.recording {
            return;
        }
        let target = self.cursor.saturating_sub(ticks).max(self.base_tick);
        if self.seek_to(target, game, fire) {
            fire.render(images);
        }
    }

    /// Restore the state captured when recording began and clear the timeline.
    pub(crate) fn reset_to_baseline(
        &mut self,
        game: &mut GameState,
        fire: &mut FireSimulation,
        images: &mut Assets<Image>,
    ) {
        let Some(baseline) = self.baseline.clone() else {
            return;
        };
        self.records.clear();
        self.keyframes.clear();
        self.keyframes.push_back(baseline.clone());
        self.base_tick = 0;
        self.cursor = 0;
        *game = baseline.game;
        fire.restore_state(&baseline.fluid, baseline.warmed);
        fire.render(images);
    }

    /// Number of recorded ticks available from the oldest retained state.
    pub(crate) fn recorded_ticks(&self) -> usize {
        self.records.len()
    }

    /// Current position relative to the oldest retained state.
    pub(crate) fn cursor(&self) -> usize {
        self.cursor.saturating_sub(self.base_tick)
    }

    fn end_tick(&self) -> usize {
        self.base_tick + self.records.len()
    }

    fn seek_to(&mut self, target: usize, game: &mut GameState, fire: &mut FireSimulation) -> bool {
        if target == self.cursor {
            return false;
        }
        let Some(keyframe) = self
            .keyframes
            .iter()
            .rev()
            .find(|keyframe| keyframe.tick <= target)
            .cloned()
        else {
            return false;
        };
        let live_tuning = fire.fluid.tuning();
        *game = keyframe.game;
        fire.restore_state(&keyframe.fluid, keyframe.warmed);
        self.cursor = keyframe.tick;
        while self.cursor < target {
            self.replay_next(game, fire);
        }
        fire.fluid.set_tuning(live_tuning);
        true
    }

    fn replay_next(&mut self, game: &mut GameState, fire: &mut FireSimulation) {
        let index = self.cursor - self.base_tick;
        let (state, tuning) = {
            let record = &self.records[index];
            (record.game.clone(), record.tuning)
        };
        fire.fluid.set_tuning(tuning);
        *game = state;
        let input = fire_input(game);
        fire.advance_fixed(input);
        self.cursor += 1;
    }

    fn trim(&mut self) {
        while self.records.len() > MAX_TIMELINE_TICKS {
            let Some(next_tick) = self.keyframes.get(1).map(|keyframe| keyframe.tick) else {
                break;
            };
            while self.base_tick < next_tick && !self.records.is_empty() {
                self.records.pop_front();
                self.base_tick += 1;
            }
            self.keyframes.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn warmed_fire(images: &mut Assets<Image>) -> FireSimulation {
        let mut fire = FireSimulation::new(images);
        let game = GameState {
            coal: 15.0,
            fire_heat: 0.6,
            ..Default::default()
        };
        fire.advance_fixed(fire_input(&game));
        fire
    }

    #[test]
    fn transport_replays_and_resets_the_whole_simulation() {
        let mut images = Assets::<Image>::default();
        let mut fire = warmed_fire(&mut images);
        let mut game = GameState {
            coal: 15.0,
            fire_heat: 0.6,
            ..Default::default()
        };
        let mut playback = DevPlayback::default();
        playback.sync_recording(true, &game, &fire);
        let baseline_fluid = fire.fluid.snapshot();
        let baseline_game = game.clone();

        playback.step_forward(10, &mut game, &mut fire, &mut images);
        assert_eq!(playback.recorded_ticks(), 10);
        assert_eq!(playback.cursor(), 10);
        let after_ten_fluid = fire.fluid.snapshot();
        let after_ten_game = game.clone();
        assert_ne!(after_ten_game, baseline_game);

        playback.step_back(4, &mut game, &mut fire, &mut images);
        assert_eq!(playback.cursor(), 6);
        assert_ne!(game, after_ten_game);

        playback.step_forward(4, &mut game, &mut fire, &mut images);
        assert_eq!(playback.cursor(), 10);
        assert_eq!(fire.fluid.snapshot(), after_ten_fluid);
        assert_eq!(game, after_ten_game);

        playback.reset_to_baseline(&mut game, &mut fire, &mut images);
        assert_eq!(fire.fluid.snapshot(), baseline_fluid);
        assert_eq!(game, baseline_game);
        assert_eq!(playback.recorded_ticks(), 0);
        assert_eq!(playback.cursor(), 0);
    }

    #[test]
    fn keyframe_replay_matches_full_snapshot_history() {
        let mut images = Assets::<Image>::default();
        let mut fire = warmed_fire(&mut images);
        let mut game = GameState {
            coal: 15.0,
            fire_heat: 0.6,
            ..Default::default()
        };
        let mut playback = DevPlayback::default();
        playback.sync_recording(true, &game, &fire);

        playback.step_forward(95, &mut game, &mut fire, &mut images);
        let end_fluid = fire.fluid.snapshot();
        let end_game = game.clone();

        // Jump back across the keyframe at tick 60, then replay forward.
        playback.step_back(35, &mut game, &mut fire, &mut images);
        assert_eq!(playback.cursor(), 60);
        playback.step_forward(35, &mut game, &mut fire, &mut images);
        assert_eq!(fire.fluid.snapshot(), end_fluid);
        assert_eq!(game, end_game);

        // Rewind into a partial keyframe interval and replay across a keyframe.
        playback.step_back(40, &mut game, &mut fire, &mut images);
        assert_eq!(playback.cursor(), 55);
        playback.step_forward(10, &mut game, &mut fire, &mut images);
        assert_eq!(playback.cursor(), 65);
        playback.step_forward(30, &mut game, &mut fire, &mut images);
        assert_eq!(fire.fluid.snapshot(), end_fluid);
        assert_eq!(game, end_game);
    }

    #[test]
    fn stepping_back_at_the_oldest_state_is_a_noop() {
        let mut images = Assets::<Image>::default();
        let mut fire = warmed_fire(&mut images);
        let mut game = GameState {
            coal: 15.0,
            fire_heat: 0.6,
            ..Default::default()
        };
        let mut playback = DevPlayback::default();
        playback.sync_recording(true, &game, &fire);
        let baseline_fluid = fire.fluid.snapshot();
        let baseline_game = game.clone();
        playback.step_forward(3, &mut game, &mut fire, &mut images);
        let end_fluid = fire.fluid.snapshot();
        let end_game = game.clone();
        playback.step_back(10, &mut game, &mut fire, &mut images);
        assert_eq!(playback.cursor(), 0);
        assert_eq!(playback.recorded_ticks(), 3);
        assert_eq!(fire.fluid.snapshot(), baseline_fluid);
        assert_eq!(game, baseline_game);
        // The future branch is retained and can be replayed forward again.
        playback.step_forward(3, &mut game, &mut fire, &mut images);
        assert_eq!(fire.fluid.snapshot(), end_fluid);
        assert_eq!(game, end_game);
    }
}
