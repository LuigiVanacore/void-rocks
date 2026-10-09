//! Score, high score and lives.

use bevy::prelude::*;

use crate::state::GameState;

const STARTING_LIVES: u32 = 3;

#[derive(Resource)]
pub struct Lives(pub u32);

impl Default for Lives {
    fn default() -> Self {
        Self(STARTING_LIVES)
    }
}

pub struct ScorePlugin;

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Lives>()
            .add_systems(OnEnter(GameState::Playing), reset_score);
    }
}

fn reset_score(mut lives: ResMut<Lives>) {
    *lives = Lives::default();
}
