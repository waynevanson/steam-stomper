//! Local save file.
//!
//! The run is simulated on the client, so this file makes the game playable
//! offline and keeps the SpacetimeDB access token between launches. One
//! snapshot is written per second while things change and once more on exit.

use std::fs;
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::game::GameState;

pub const DEFAULT_CALLSIGN: &str = "ENGINEER";

const SAVE_VERSION: u32 = 1;
const AUTOSAVE_SECONDS: f32 = 1.0;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveFile {
    pub version: u32,
    pub callsign: String,
    pub token: Option<String>,
    pub game: GameState,
}

impl Default for SaveFile {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            callsign: DEFAULT_CALLSIGN.to_string(),
            token: None,
            game: GameState::default(),
        }
    }
}

/// Runtime save bookkeeping, kept beside the [`GameState`] resource.
#[derive(Resource, Debug)]
pub struct SaveState {
    pub path: PathBuf,
    pub callsign: String,
    pub token: Option<String>,
    pub dirty: bool,
    elapsed: f32,
}

impl SaveState {
    /// Load the save file (or start fresh) and return the initial run state.
    pub fn load() -> (Self, GameState) {
        let path = save_path();
        let mut file = match fs::read_to_string(&path) {
            Ok(text) => match serde_json::from_str::<SaveFile>(&text) {
                Ok(mut file) => {
                    file.game.sanitize();
                    file
                }
                Err(err) => {
                    warn!("ignoring unreadable save at {}: {err}", path.display());
                    SaveFile::default()
                }
            },
            Err(_) => SaveFile::default(),
        };

        if file.callsign.trim().is_empty() {
            file.callsign = DEFAULT_CALLSIGN.to_string();
        }
        if let Ok(callsign) = std::env::var("CLEVELAND_STEAMER_CALLSIGN") {
            let callsign = callsign.trim();
            if !callsign.is_empty() {
                file.callsign = callsign.to_string();
            }
        }
        file.token = file.token.filter(|token| !token.trim().is_empty());

        let game = file.game;
        let state = Self {
            path,
            callsign: file.callsign,
            token: file.token,
            dirty: false,
            elapsed: 0.0,
        };
        (state, game)
    }

    fn snapshot(&self, game: &GameState) -> SaveFile {
        SaveFile {
            version: SAVE_VERSION,
            callsign: self.callsign.clone(),
            token: self.token.clone(),
            game: game.clone(),
        }
    }

    fn save_to_disk(&self, game: &GameState) -> std::io::Result<()> {
        write_save(&self.path, &self.snapshot(game))
    }
}

fn write_save(path: &Path, save: &SaveFile) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let json = serde_json::to_string_pretty(save)
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Where the save lives. `CLEVELAND_STEAMER_SAVE` overrides the platform path.
pub fn save_path() -> PathBuf {
    if let Some(path) = std::env::var_os("CLEVELAND_STEAMER_SAVE") {
        return PathBuf::from(path);
    }

    #[cfg(target_os = "windows")]
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata)
            .join("ClevelandSteamer")
            .join("save.json");
    }

    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("ClevelandSteamer")
            .join("save.json");
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
            return PathBuf::from(xdg)
                .join("cleveland-steamer")
                .join("save.json");
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("cleveland-steamer")
                .join("save.json");
        }
    }

    PathBuf::from("cleveland-steamer-save.json")
}

/// Mark the save dirty when the simulation changes, then write at most once a
/// second.
pub fn autosave_system(time: Res<Time>, game: Res<GameState>, mut save: ResMut<SaveState>) {
    if game.is_changed() {
        save.dirty = true;
    }
    if !save.dirty {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_file_round_trips_through_json() {
        let file = SaveFile {
            callsign: "ADA".to_string(),
            token: Some("token".to_string()),
            game: GameState {
                distance: 12_345.5,
                shovel_level: 4,
                ..Default::default()
            },
            ..Default::default()
        };

        let json = serde_json::to_string(&file).unwrap();
        let parsed: SaveFile = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.callsign, "ADA");
        assert_eq!(parsed.token.as_deref(), Some("token"));
        assert_eq!(parsed.game.distance, 12_345.5);
        assert_eq!(parsed.game.shovel_level, 4);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let parsed: SaveFile = serde_json::from_str("{}").unwrap();
        assert_eq!(parsed.callsign, DEFAULT_CALLSIGN);
        assert_eq!(parsed.game, GameState::default());
        assert!(parsed.token.is_none());
    }
}
