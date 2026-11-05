//! System sets: the order in which the game logic runs every frame.

use bevy::prelude::*;

use crate::state::PauseState;

/// Each frame runs: Input -> Movement -> Collision -> Response -> Cleanup.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameSet {
    /// Read the keyboard and act on the ship. Only while playing, not paused.
    Input,
    /// Move everything that has a velocity. Always runs, so particles and
    /// menu decorations keep moving outside of gameplay. During the pause
    /// the virtual clock is stopped, so nothing moves.
    Movement,
    /// Detect collisions and send messages. Only while playing, not paused.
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
        )
        // `PauseState` only exists while playing, so `Running` also means
        // "we are in GameState::Playing".
        .configure_sets(
            Update,
            (GameSet::Input, GameSet::Collision).run_if(in_state(PauseState::Running)),
        );
    }
}
