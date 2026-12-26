//! Systems that persist the local run.

use bevy::prelude::*;

use crate::game::GameState;
#[cfg(debug_assertions)]
use crate::simulation::SimulationControl;

use super::SaveState;

const AUTOSAVE_SECONDS: f32 = 1.0;

/// Mark the save dirty when the simulation changes, then write at most once a
/// second.
pub fn autosave_system(
    time: Res<Time>,
    game: Res<GameState>,
    #[cfg(debug_assertions)] control: Res<SimulationControl>,
    mut save: ResMut<SaveState>,
) {
    if game.is_changed() {
        save.dirty = true;
    }
    #[cfg(debug_assertions)]
    let paused = control.is_paused();
    #[cfg(not(debug_assertions))]
    let paused = false;
    if paused || !save.dirty {
        save.elapsed = 0.0;
        return;
    }

    save.elapsed += time.delta_secs();
    if save.elapsed < AUTOSAVE_SECONDS {
        return;
    }
    save.elapsed = 0.0;

    match save.save_to_disk(&game) {
        Ok(()) => save.dirty = false,
        Err(err) => error!("could not write save at {}: {err}", save.path.display()),
    }
}

/// Ensure progress is flushed when the window closes or Escape is pressed.
pub fn save_on_exit_system(
    mut exits: MessageReader<AppExit>,
    game: Res<GameState>,
    save: Res<SaveState>,
) {
    if exits.read().next().is_none() {
        return;
    }
    if let Err(err) = save.save_to_disk(&game) {
        error!("could not write save at {}: {err}", save.path.display());
    }
}
