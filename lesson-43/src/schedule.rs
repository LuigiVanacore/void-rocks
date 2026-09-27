//! System sets: the order in which the game logic runs every frame.

use bevy::prelude::*;

/// Each frame runs: Input -> Movement -> Collision -> Response -> Cleanup.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameSet {
    /// Read the keyboard and act on the ship.
    Input,
    /// Move everything that has a velocity.
    Movement,
    /// Detect collisions.
    Collision,
    /// React to messages: split asteroids, score, effects, sounds.
    Response,
    /// Timers, despawning, waves.
    Cleanup,
}

pub struct SchedulePlugin;

impl Plugin for SchedulePlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            (
                GameSet::Input,
                GameSet::Movement,
                GameSet::Collision,
                GameSet::Response,
                GameSet::Cleanup,
            )
                .chain(),
        );
    }
}
