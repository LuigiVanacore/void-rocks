//! The player ship: spawning, input, thrust flame and firing.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::bullet::spawn_bullet;
use crate::collision::Collider;
use crate::movement::{ScreenWrap, Velocity};
use crate::schedule::GameSet;

const SHIP_SCALE: f32 = 0.6;
const SHIP_Z: f32 = 2.0;
const SHIP_RADIUS: f32 = 20.0;
const SHIP_ROTATION_SPEED: f32 = 4.0; // radians per second
const SHIP_THRUST: f32 = 450.0; // pixels per second squared
const SHIP_MAX_SPEED: f32 = 420.0; // pixels per second
const SHIP_DRAG: f32 = 0.8; // exponential decay rate, per second

/// Child positions are in the ship's local space, in pixels of the ship
/// sprite (99 x 75), before the ship scale is applied.
/// The flame hangs from the tail, at the bottom edge of the sprite.
const FLAME_OFFSET_Y: f32 = -34.0;
const FLAME_SCALE: f32 = 1.1;
/// How much the flame length changes while flickering (+/-).
const FLAME_FLICKER: f32 = 0.2;

/// Bullets spawn on the tip of the ship, this far from its center.
const BULLET_SPAWN_OFFSET: f32 = 28.0;
const FIRE_COOLDOWN: f32 = 0.2;

/// Marker for the player ship.
#[derive(Component)]
pub struct Player;

/// Marker for the engine flame, a child entity of the ship.
#[derive(Component)]
struct Flame;

/// Time left before the ship can fire again.
#[derive(Component)]
pub struct FireCooldown(pub Timer);

pub struct ShipPlugin;

impl Plugin for ShipPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_ship).add_systems(
            Update,
            (rotate_ship, thrust_ship, fire_bullets).in_set(GameSet::Input),
        );
    }
}

fn spawn_ship(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Start with a finished cooldown, so the first shot is immediate.
    let mut fire_cooldown = Timer::from_seconds(FIRE_COOLDOWN, TimerMode::Once);
    fire_cooldown.finish();

    commands.spawn((
        Player,
        // The sprite is already blue: no tint needed.
        Sprite::from_image(asset_server.load("sprites/ship.png")),
        Transform::from_xyz(0.0, 0.0, SHIP_Z).with_scale(Vec3::splat(SHIP_SCALE)),
        Velocity::default(),
        ScreenWrap,
        Collider {
            radius: SHIP_RADIUS,
        },
        FireCooldown(fire_cooldown),
        children![(
            Flame,
            Sprite::from_image(asset_server.load("sprites/flame.png")),
            // Anchored at its top edge: when the flame gets longer,
            // it grows downwards and stays attached to the ship.
            Anchor::TOP_CENTER,
            // Slightly behind the ship (negative z).
            Transform::from_xyz(0.0, FLAME_OFFSET_Y, -0.1).with_scale(Vec3::splat(FLAME_SCALE)),
            Visibility::Hidden,
        )],
    ));
}

fn rotate_ship(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut transform: Single<&mut Transform, With<Player>>,
) {
    let mut direction = 0.0;
    if keys.any_pressed([KeyCode::ArrowLeft, KeyCode::KeyA]) {
        direction += 1.0;
    }
    if keys.any_pressed([KeyCode::ArrowRight, KeyCode::KeyD]) {
        direction -= 1.0;
    }
    transform.rotate_z(direction * SHIP_ROTATION_SPEED * time.delta_secs());
}

fn thrust_ship(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    ship: Single<(&Transform, &mut Velocity), With<Player>>,
    flame: Single<(&mut Visibility, &mut Transform), (With<Flame>, Without<Player>)>,
) {
    let (transform, mut velocity) = ship.into_inner();
    let (mut flame_visibility, mut flame_transform) = flame.into_inner();
    let dt = time.delta_secs();
    let thrusting = keys.any_pressed([KeyCode::ArrowUp, KeyCode::KeyW]);

    if thrusting {
        // The ship sprite points up, so "forward" is the transform's up direction.
        let forward = transform.up().truncate();
        velocity.0 += forward * SHIP_THRUST * dt;
        velocity.0 = velocity.0.clamp_length_max(SHIP_MAX_SPEED);

        // A random length every frame makes the flame flicker.
        let flicker = rand::random_range(1.0 - FLAME_FLICKER..1.0 + FLAME_FLICKER);
        flame_transform.scale.y = FLAME_SCALE * flicker;
    }

    // Drag slows the ship down. Using exp() keeps it frame-rate independent.
    velocity.0 *= (-SHIP_DRAG * dt).exp();

    // Inherited: follow the parent's visibility.
    *flame_visibility = if thrusting {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
}

fn fire_bullets(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    ship: Single<(&Transform, &Velocity, &mut FireCooldown), With<Player>>,
) {
    let (transform, velocity, mut cooldown) = ship.into_inner();
    cooldown.0.tick(time.delta());

    if keys.pressed(KeyCode::Space) && cooldown.0.is_finished() {
        cooldown.0.reset();

        let forward = transform.up().truncate();
        let position = transform.translation.truncate() + forward * BULLET_SPAWN_OFFSET;
        spawn_bullet(
            &mut commands,
            &asset_server,
            position,
            transform.rotation,
            forward,
            velocity.0,
        );
    }
}
