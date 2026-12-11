use bevy::prelude::*;

/// Each screen is one comic panel. Transitions swap the whole panel; there are
/// no cross-panel tween animations.
#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Scene {
    #[default]
    Boot,
    AgeGate,
    Title,
    Journey,
    Arrival,
    Parlor,
    TalkReaction,
    Consent,
    Chemistry,
    Payout,
    Upgrade,
    Ending,
    Stranded,
    ColdShoulder,
}

/// Brief input dead-time whenever a panel opens. Prevents the Enter key that
/// advanced the last panel from immediately advancing the next one.
#[derive(Resource)]
pub struct InputLock(pub f32);

impl Default for InputLock {
    fn default() -> Self {
        Self(0.0)
    }
}

impl InputLock {
    pub fn ready(&self) -> bool {
        self.0 <= 0.0
    }
}

pub fn arm_input_lock(mut lock: ResMut<InputLock>) {
    lock.0 = 0.22;
}

pub fn tick_input_lock(time: Res<Time>, mut lock: ResMut<InputLock>) {
    lock.0 = (lock.0 - time.delta_secs()).max(0.0);
}
