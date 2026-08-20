//! Asteroids: sizes, rock families, waves and splitting.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::movement::{AngularVelocity, ScreenWrap, Velocity};

const ASTEROID_Z: f32 = 0.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsteroidSize {
    Large,
}

impl AsteroidSize {
    /// Minimum and maximum speed, in pixels per second.
    fn speed_range(self) -> (f32, f32) {
        match self {
            AsteroidSize::Large => (40.0, 80.0),
        }
    }

    /// Maximum spin, in radians per second.
    fn max_spin(self) -> f32 {
        match self {
            AsteroidSize::Large => 0.5,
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

    /// The family name, as used in the sprite file names.
    fn name(self) -> &'static str {
        match self {
            RockFamily::Grey => "grey",
            RockFamily::Brown => "brown",
        }
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct Asteroid {
    pub size: AsteroidSize,
    pub family: RockFamily,
}

pub struct AsteroidPlugin;

impl Plugin for AsteroidPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_test_asteroid);
    }
}

pub fn spawn_asteroid(
    commands: &mut Commands,
    asset_server: &AssetServer,
    asteroid: Asteroid,
    position: Vec2,
    velocity: Vec2,
) {
    let variant = rand::random_range(1..=4);
    let path = format!(
        "sprites/rock_{}_large_{variant}.png",
        asteroid.family.name()
    );
    let max_spin = asteroid.size.max_spin();

    commands.spawn((
        asteroid,
        // The rock sprites are already colored: no tint needed.
        Sprite::from_image(asset_server.load(path)),
        Transform::from_translation(position.extend(ASTEROID_Z))
            .with_rotation(Quat::from_rotation_z(rand::random_range(0.0..TAU))),
        Velocity(velocity),
        AngularVelocity(rand::random_range(-max_spin..max_spin)),
        ScreenWrap,
    ));
}

/// A single asteroid, just to see one on screen.
fn spawn_test_asteroid(mut commands: Commands, asset_server: Res<AssetServer>) {
    let asteroid = Asteroid {
        size: AsteroidSize::Large,
        family: RockFamily::random(),
    };
    let direction = Vec2::from_angle(rand::random_range(0.0..TAU));
    spawn_asteroid(
        &mut commands,
        &asset_server,
        asteroid,
        Vec2::new(300.0, 200.0),
        direction * asteroid.size.random_speed(),
    );
}
