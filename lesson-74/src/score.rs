//! Score, high score and lives.

use bevy::prelude::*;

use crate::asteroid::WaveCleared;
use crate::collision::AsteroidDestroyed;
use crate::schedule::GameSet;
use crate::state::GameState;

const STARTING_LIVES: u32 = 3;
/// Clearing wave N gives N times this many points.
const WAVE_BONUS_PER_WAVE: u32 = 250;

/// Bonus points for clearing wave `number`.
pub fn wave_bonus(number: u32) -> u32 {
    WAVE_BONUS_PER_WAVE * number
}

#[derive(Resource, Default)]
pub struct Score(pub u32);

/// Best score of this session. Never reset.
#[derive(Resource, Default)]
pub struct HighScore(pub u32);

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
            .init_resource::<HighScore>()
            .init_resource::<Lives>()
            .add_systems(OnEnter(GameState::Playing), reset_score)
            .add_systems(OnEnter(GameState::GameOver), update_high_score)
            .add_systems(
                Update,
                (add_score, add_wave_bonus).in_set(GameSet::Response),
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

fn add_wave_bonus(mut cleared: MessageReader<WaveCleared>, mut score: ResMut<Score>) {
    for message in cleared.read() {
        score.0 += wave_bonus(message.number);
    }
}

pub fn update_high_score(score: Res<Score>, mut high_score: ResMut<HighScore>) {
    if score.0 > high_score.0 {
        high_score.0 = score.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave_bonus_grows_with_the_wave_number() {
        assert_eq!(wave_bonus(1), 250);
        assert_eq!(wave_bonus(4), 1000);
    }
}
