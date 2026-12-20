//! Visual effects: explosion particles, rock debris, laser impact flashes,
//! screen shake triggers and the space background.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::asteroid::{AsteroidSize, pick};
use crate::camera::ScreenShake;
use crate::collision::{AsteroidDestroyed, ShipDestroyed};
use crate::lifetime::Lifetime;
use crate::movement::{AngularVelocity, Velocity};
use crate::schedule::GameSet;

const PARTICLE_Z: f32 = 3.0;
const SPARK_START_COLOR: Color = Color::srgb(1.0, 0.82, 0.4); // #FFD166
const SPARK_END_COLOR: Color = Color::srgb(1.0, 0.549, 0.259); // #FF8C42

const IMPACT_FLASH_SCALE: f32 = 0.6;
const IMPACT_FLASH_SECS: f32 = 0.15;

const DEBRIS_SPEED: (f32, f32) = (40.0, 140.0);
const DEBRIS_LIFETIME: (f32, f32) = (0.6, 1.1);

/// The tiled background is bigger than the window (1280 x 720),
/// so the screen shake never shows an empty border.
const BACKGROUND_SIZE: Vec2 = Vec2::new(1400.0, 840.0);
const BACKGROUND_Z: f32 = -10.0;
const STAR_COUNT: usize = 60;
const STAR_Z: f32 = -9.0;

/// A short-lived effect sprite: it shrinks, changes color and fades out
/// during its `Lifetime`. Used for sparks, rock debris and impact flashes.
#[derive(Component)]
pub struct Particle {
    pub start_scale: f32,
    pub start_color: Color,
    pub end_color: Color,
}

/// Background star that slowly pulses.
#[derive(Component)]
pub struct Twinkle {
    pub base_alpha: f32,
    pub phase: f32,
    pub speed: f32,
}

/// Parameters of one explosion.
struct Burst {
    sparks: usize,
    debris: usize,
    speed: (f32, f32),
    lifetime: (f32, f32),
    trauma: f32,
}

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_background)
            .add_systems(
                Update,
                (asteroid_explosions, ship_explosions).in_set(GameSet::Response),
            )
            .add_systems(Update, (update_particles, twinkle_stars));
    }
}

/// Spawns the sparks of one burst, flying away from `position` in random directions.
fn spawn_sparks(commands: &mut Commands, assets: &GameAssets, position: Vec2, burst: &Burst) {
    for _ in 0..burst.sparks {
        let direction = Vec2::from_angle(rand::random_range(0.0..TAU));
        let speed = rand::random_range(burst.speed.0..burst.speed.1);
        let start_scale = rand::random_range(0.3..0.6);

        commands.spawn((
            Particle {
                start_scale,
                start_color: SPARK_START_COLOR,
                end_color: SPARK_END_COLOR,
            },
            Sprite {
                image: pick(&assets.sparks).clone(),
                color: SPARK_START_COLOR,
                ..default()
            },
            Transform::from_translation(position.extend(PARTICLE_Z))
                .with_scale(Vec3::splat(start_scale)),
            Velocity(direction * speed),
            Lifetime::from_seconds(rand::random_range(burst.lifetime.0..burst.lifetime.1)),
        ));
    }
}

/// Spawns small spinning rock pieces. They reuse the same `Velocity` and
/// `AngularVelocity` components as the asteroids: they move for free.
fn spawn_debris(
    commands: &mut Commands,
    debris_textures: &[Handle<Image>],
    position: Vec2,
    count: usize,
) {
    for _ in 0..count {
        let direction = Vec2::from_angle(rand::random_range(0.0..TAU));
        let speed = rand::random_range(DEBRIS_SPEED.0..DEBRIS_SPEED.1);
        let start_scale = rand::random_range(0.6..1.0);

        commands.spawn((
            Particle {
                start_scale,
                start_color: Color::WHITE,
                end_color: Color::WHITE,
            },
            Sprite::from_image(pick(debris_textures).clone()),
            Transform::from_translation(position.extend(PARTICLE_Z))
                .with_rotation(Quat::from_rotation_z(rand::random_range(0.0..TAU)))
                .with_scale(Vec3::splat(start_scale)),
            Velocity(direction * speed),
            AngularVelocity(rand::random_range(-4.0..4.0)),
            Lifetime::from_seconds(rand::random_range(DEBRIS_LIFETIME.0..DEBRIS_LIFETIME.1)),
        ));
    }
}

/// A quick flash where the laser hit the rock.
fn spawn_impact_flash(commands: &mut Commands, assets: &GameAssets, position: Vec2) {
    commands.spawn((
        Particle {
            start_scale: IMPACT_FLASH_SCALE,
            start_color: Color::WHITE,
            end_color: Color::WHITE,
        },
        Sprite::from_image(assets.laser_hit.clone()),
        Transform::from_translation(position.extend(PARTICLE_Z))
            .with_scale(Vec3::splat(IMPACT_FLASH_SCALE)),
        Lifetime::from_seconds(IMPACT_FLASH_SECS),
    ));
}

fn asteroid_explosions(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut shake: ResMut<ScreenShake>,
    mut messages: MessageReader<AsteroidDestroyed>,
) {
    for message in messages.read() {
        let burst = match message.asteroid.size {
            AsteroidSize::Large => Burst {
                sparks: 14,
                debris: 5,
                speed: (60.0, 200.0),
                lifetime: (0.5, 0.8),
                trauma: 0.3,
            },
            AsteroidSize::Medium | AsteroidSize::Small => Burst {
                sparks: 8,
                debris: 3,
                speed: (60.0, 180.0),
                lifetime: (0.4, 0.7),
                trauma: 0.1,
            },
        };
        shake.add_trauma(burst.trauma);

        // Debris has the same color as the rock it comes from.
        let debris_textures = &message.asteroid.family.textures(&assets).tiny;
        spawn_impact_flash(&mut commands, &assets, message.impact);
        spawn_sparks(&mut commands, &assets, message.position, &burst);
        spawn_debris(
            &mut commands,
            debris_textures,
            message.position,
            burst.debris,
        );
    }
}

fn ship_explosions(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut shake: ResMut<ScreenShake>,
    mut messages: MessageReader<ShipDestroyed>,
) {
    for message in messages.read() {
        let burst = Burst {
            sparks: 24,
            debris: 0,
            speed: (80.0, 260.0),
            lifetime: (0.6, 1.0),
            trauma: 0.8,
        };
        shake.add_trauma(burst.trauma);
        spawn_sparks(&mut commands, &assets, message.position, &burst);
    }
}

/// Particles shrink, change color and fade out as their lifetime runs out.
fn update_particles(mut query: Query<(&Particle, &Lifetime, &mut Transform, &mut Sprite)>) {
    for (particle, lifetime, mut transform, mut sprite) in &mut query {
        let progress = lifetime.0.fraction(); // 0.0 at spawn, 1.0 at the end
        transform.scale = Vec3::splat(particle.start_scale * (1.0 - progress));
        sprite.color = particle
            .start_color
            .mix(&particle.end_color, progress)
            .with_alpha(1.0 - progress);
    }
}

fn spawn_background(mut commands: Commands, assets: Res<GameAssets>) {
    // One sprite, bigger than its 256 x 256 texture: `Tiled` repeats the
    // texture instead of stretching it.
    commands.spawn((
        Sprite {
            image: assets.background.clone(),
            custom_size: Some(BACKGROUND_SIZE),
            image_mode: SpriteImageMode::Tiled {
                tile_x: true,
                tile_y: true,
                stretch_value: 1.0,
            },
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, BACKGROUND_Z),
    ));

    // A few twinkling sparkles on top of the static stars of the tile.
    let half_size = BACKGROUND_SIZE / 2.0;
    for _ in 0..STAR_COUNT {
        let base_alpha = rand::random_range(0.2..0.6);
        commands.spawn((
            Twinkle {
                base_alpha,
                phase: rand::random_range(0.0..TAU),
                speed: rand::random_range(0.5..2.0),
            },
            Sprite {
                image: pick(&assets.sparks).clone(),
                color: Color::WHITE.with_alpha(base_alpha),
                ..default()
            },
            Transform::from_xyz(
                rand::random_range(-half_size.x..half_size.x),
                rand::random_range(-half_size.y..half_size.y),
                STAR_Z,
            )
            .with_scale(Vec3::splat(rand::random_range(0.15..0.35))),
        ));
    }
}

fn twinkle_stars(time: Res<Time>, mut query: Query<(&Twinkle, &mut Sprite)>) {
    let t = time.elapsed_secs();
    for (twinkle, mut sprite) in &mut query {
        let wave = (t * twinkle.speed + twinkle.phase).sin() * 0.5 + 0.5; // 0.0..1.0
        sprite.color = Color::WHITE.with_alpha(twinkle.base_alpha * (0.5 + 0.5 * wave));
    }
}
