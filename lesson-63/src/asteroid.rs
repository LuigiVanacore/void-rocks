//! Asteroids: sizes, rock families, waves and splitting.

use std::f32::consts::TAU;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::assets::{GameAssets, RockTextures};
use crate::collision::{AsteroidDestroyed, Collider};
use crate::movement::{AngularVelocity, ScreenWrap, Velocity};
use crate::schedule::GameSet;
use crate::ship::Player;
use crate::state::GameState;

const ASTEROID_Z: f32 = 0.0;
const MAX_ASTEROIDS_PER_WAVE: u32 = 10;
const WAVE_PAUSE_SECS: f32 = 2.0;
/// Asteroids never spawn closer than this to the ship.
const SAFE_SPAWN_DISTANCE: f32 = 220.0;
/// Each child is pushed this far to its own side (perpendicular to the direction).
const SPLIT_OFFSET: f32 = 12.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsteroidSize {
    Large,
    Medium,
    Small,
}

impl AsteroidSize {
    /// Collision radius, a bit smaller than the visible rock (forgiving hitbox).
    /// Sprites are drawn at their original size: Large ~100 px,
    /// Medium ~44 px, Small ~28 px.
    pub fn radius(self) -> f32 {
        match self {
            AsteroidSize::Large => 40.0,
            AsteroidSize::Medium => 18.0,
            AsteroidSize::Small => 12.0,
        }
    }

    /// Minimum and maximum speed, in pixels per second.
    fn speed_range(self) -> (f32, f32) {
        match self {
            AsteroidSize::Large => (40.0, 80.0),
            AsteroidSize::Medium => (70.0, 115.0),
            AsteroidSize::Small => (115.0, 165.0),
        }
    }

    /// Maximum spin, in radians per second.
    fn max_spin(self) -> f32 {
        match self {
            AsteroidSize::Large => 0.5,
            AsteroidSize::Medium => 1.0,
            AsteroidSize::Small => 2.0,
        }
    }

    pub fn score(self) -> u32 {
        match self {
            AsteroidSize::Large => 20,
            AsteroidSize::Medium => 50,
            AsteroidSize::Small => 100,
        }
    }

    /// The size of the pieces this asteroid breaks into, if any.
    pub fn split(self) -> Option<AsteroidSize> {
        match self {
            AsteroidSize::Large => Some(AsteroidSize::Medium),
            AsteroidSize::Medium => Some(AsteroidSize::Small),
            AsteroidSize::Small => None,
        }
    }

    fn random_speed(self) -> f32 {
        let (min, max) = self.speed_range();
        rand::random_range(min..max)
    }
}

/// The two rock colors of the sprite pack. Pieces keep their parent's
/// family, so a grey rock always breaks into grey pieces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RockFamily {
    Grey,
    Brown,
}

impl RockFamily {
    fn random() -> Self {
        if rand::random_bool(0.5) {
            RockFamily::Grey
        } else {
            RockFamily::Brown
        }
    }

    /// The textures of this family, for every size.
    pub fn textures(self, assets: &GameAssets) -> &RockTextures {
        match self {
            RockFamily::Grey => &assets.rocks[0],
            RockFamily::Brown => &assets.rocks[1],
        }
    }
}

/// Picks a random element of a non-empty slice (for example a texture variant).
pub fn pick<T>(items: &[T]) -> &T {
    &items[rand::random_range(0..items.len())]
}

#[derive(Component, Debug, Clone, Copy)]
pub struct Asteroid {
    pub size: AsteroidSize,
    pub family: RockFamily,
}

/// The current wave, and the pause before the next one.
#[derive(Resource, Default)]
pub struct Wave {
    pub number: u32,
    /// `Some` while we wait to spawn the next wave (the "WAVE N" banner is shown).
    pub countdown: Option<Timer>,
}

/// Sent when a new wave is announced.
#[derive(Message)]
pub struct WaveStarted;

/// Sent when the last asteroid of a wave is destroyed.
#[derive(Message, Debug, Clone, Copy)]
pub struct WaveCleared {
    /// The number of the wave that was just cleared.
    pub number: u32,
}

pub struct AsteroidPlugin;

impl Plugin for AsteroidPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Wave>()
            .add_message::<WaveStarted>()
            .add_message::<WaveCleared>()
            .add_systems(OnEnter(GameState::Playing), reset_waves)
            .add_systems(
                Update,
                (
                    split_asteroids.in_set(GameSet::Response),
                    update_waves
                        .in_set(GameSet::Cleanup)
                        .run_if(in_state(GameState::Playing)),
                ),
            );
    }
}

pub fn spawn_asteroid(
    commands: &mut Commands,
    assets: &GameAssets,
    asteroid: Asteroid,
    position: Vec2,
    velocity: Vec2,
) {
    // Every size has a few shape variants: pick one at random.
    let textures = asteroid.family.textures(assets);
    let texture = match asteroid.size {
        AsteroidSize::Large => pick(&textures.large),
        AsteroidSize::Medium => pick(&textures.medium),
        AsteroidSize::Small => pick(&textures.small),
    };
    let max_spin = asteroid.size.max_spin();

    commands.spawn((
        asteroid,
        // The rock sprites are already colored: no tint needed.
        Sprite::from_image(texture.clone()),
        Transform::from_translation(position.extend(ASTEROID_Z))
            .with_rotation(Quat::from_rotation_z(rand::random_range(0.0..TAU))),
        Velocity(velocity),
        AngularVelocity(rand::random_range(-max_spin..max_spin)),
        Collider {
            radius: asteroid.size.radius(),
        },
        ScreenWrap,
        DespawnOnExit(GameState::Playing),
    ));
}

fn reset_waves(mut wave: ResMut<Wave>) {
    *wave = Wave::default();
}

/// When no asteroid is left, announce the next wave and spawn it after a pause.
fn update_waves(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut wave: ResMut<Wave>,
    asteroids: Query<(), With<Asteroid>>,
    ship: Query<&Transform, With<Player>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut wave_started: MessageWriter<WaveStarted>,
    mut wave_cleared: MessageWriter<WaveCleared>,
) {
    match wave.countdown.as_mut() {
        None => {
            if asteroids.is_empty() {
                // Wave 0 is the empty field before the first wave: no bonus.
                if wave.number > 0 {
                    wave_cleared.write(WaveCleared {
                        number: wave.number,
                    });
                }
                wave.number += 1;
                wave.countdown = Some(Timer::from_seconds(WAVE_PAUSE_SECS, TimerMode::Once));
                wave_started.write(WaveStarted);
            }
        }
        Some(countdown) => {
            countdown.tick(time.delta());
            if countdown.is_finished() {
                wave.countdown = None;
                let ship_position = ship.single().ok().map(|t| t.translation.truncate());
                spawn_wave(&mut commands, &assets, wave.number, &window, ship_position);
            }
        }
    }
}

fn spawn_wave(
    commands: &mut Commands,
    assets: &GameAssets,
    wave_number: u32,
    window: &Window,
    ship_position: Option<Vec2>,
) {
    let count = (3 + wave_number).min(MAX_ASTEROIDS_PER_WAVE);
    for _ in 0..count {
        let position = random_edge_position(window, ship_position);
        let direction = Vec2::from_angle(rand::random_range(0.0..TAU));
        let asteroid = Asteroid {
            size: AsteroidSize::Large,
            family: RockFamily::random(),
        };
        let velocity = direction * asteroid.size.random_speed();
        spawn_asteroid(commands, assets, asteroid, position, velocity);
    }
}

/// A random point on the screen border, away from the ship.
fn random_edge_position(window: &Window, ship_position: Option<Vec2>) -> Vec2 {
    let half_width = window.width() / 2.0;
    let half_height = window.height() / 2.0;

    loop {
        let position = if rand::random_bool(0.5) {
            // Left or right edge.
            let x = if rand::random_bool(0.5) {
                -half_width
            } else {
                half_width
            };
            Vec2::new(x, rand::random_range(-half_height..half_height))
        } else {
            // Top or bottom edge.
            let y = if rand::random_bool(0.5) {
                -half_height
            } else {
                half_height
            };
            Vec2::new(rand::random_range(-half_width..half_width), y)
        };

        let far_enough = ship_position
            .map(|ship| ship.distance(position) >= SAFE_SPAWN_DISTANCE)
            .unwrap_or(true);
        if far_enough {
            return position;
        }
    }
}

/// Each destroyed asteroid breaks into two smaller pieces of the same family.
fn split_asteroids(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut destroyed: MessageReader<AsteroidDestroyed>,
) {
    for message in destroyed.read() {
        let Some(child_size) = message.asteroid.size.split() else {
            continue;
        };

        let parent_direction = message.velocity.try_normalize().unwrap_or(Vec2::Y);
        for side in [-1.0, 1.0] {
            // Turn each piece 20 to 60 degrees away from the parent's direction.
            let angle = side * rand::random_range(20.0_f32..60.0).to_radians();
            let direction = Vec2::from_angle(angle).rotate(parent_direction);
            let offset = direction.perp() * side * SPLIT_OFFSET;

            let child = Asteroid {
                size: child_size,
                family: message.asteroid.family,
            };
            spawn_asteroid(
                &mut commands,
                &assets,
                child,
                message.position + offset,
                direction * child_size.random_speed(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asteroids_split_into_smaller_sizes() {
        assert_eq!(AsteroidSize::Large.split(), Some(AsteroidSize::Medium));
        assert_eq!(AsteroidSize::Medium.split(), Some(AsteroidSize::Small));
        assert_eq!(AsteroidSize::Small.split(), None);
    }

    #[test]
    fn smaller_asteroids_are_worth_more() {
        assert!(AsteroidSize::Small.score() > AsteroidSize::Medium.score());
        assert!(AsteroidSize::Medium.score() > AsteroidSize::Large.score());
    }

    #[test]
    fn smaller_asteroids_have_smaller_colliders() {
        assert!(AsteroidSize::Large.radius() > AsteroidSize::Medium.radius());
        assert!(AsteroidSize::Medium.radius() > AsteroidSize::Small.radius());
    }
}
