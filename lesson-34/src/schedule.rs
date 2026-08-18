//! System sets: the order in which the game logic runs every frame.

use bevy::prelude::*;

/// Each frame runs: Input -> Movement -> Cleanup.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameSet {
    /// Read the keyboard and act on the ship.
    Input,
    /// Move everything that has a velocity.
    Movement,
    /// Timers, despawning, waves.
    Cleanup,
}

pub struct SchedulePlugin;

impl Plugin for SchedulePlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            (GameSet::Input, GameSet::Movement, GameSet::Cleanup).chain(),
        );
    }
}
