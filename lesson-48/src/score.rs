//! Score, high score and lives.

use bevy::prelude::*;

use crate::collision::AsteroidDestroyed;
use crate::schedule::GameSet;
use crate::state::GameState;

const STARTING_LIVES: u32 = 3;

#[derive(Resource, Default)]
pub struct Score(pub u32);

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
        app.init_resource::<Score>()
            .init_resource::<Lives>()
            .add_systems(OnEnter(GameState::Playing), reset_score)
            .add_systems(
                Update,
                (
                    add_score.in_set(GameSet::Response),
                    // Temporary: no HUD yet.
                    log_score.in_set(GameSet::Cleanup),
                ),
            );
    }
}

fn reset_score(mut score: ResMut<Score>, mut lives: ResMut<Lives>) {
    score.0 = 0;
    *lives = Lives::default();
}

fn add_score(mut destroyed: MessageReader<AsteroidDestroyed>, mut score: ResMut<Score>) {
    for message in destroyed.read() {
        score.0 += message.asteroid.size.score();
    }
}

fn log_score(score: Res<Score>) {
    if score.is_changed() {
        info!("Score: {}", score.0);
    }
}
