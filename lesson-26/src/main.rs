// Bevy systems often take many parameters and long query types:
// these two Clippy lints are noise in Bevy code (Bevy's own template allows them).
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod camera;

use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::window::PrimaryWindow;

/// Same color as the tiled background (`sprites/background.png`),
/// so nothing flashes while that image is still loading.
const BACKGROUND_COLOR: Color = Color::srgb_u8(0x3A, 0x2E, 0x3F); // #3A2E3F

const SHIP_SCALE: f32 = 0.6;
const SHIP_Z: f32 = 2.0;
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

/// How far outside the screen an entity goes before wrapping around.
const WRAP_MARGIN: f32 = 30.0;

/// Linear velocity, in pixels per second.
#[derive(Component, Default, Debug, Clone, Copy)]
struct Velocity(Vec2);

/// Marker: entities with this component wrap around the screen edges.
#[derive(Component)]
struct ScreenWrap;

/// Marker for the player ship.
#[derive(Component)]
struct Player;

/// Marker for the engine flame, a child entity of the ship.
#[derive(Component)]
struct Flame;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Void Rocks".into(),
                resolution: (1280, 720).into(),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(BACKGROUND_COLOR))
        .add_plugins(camera::CameraPlugin)
        .add_systems(Startup, spawn_ship)
        .add_systems(
            Update,
            (rotate_ship, thrust_ship, apply_velocity, screen_wrap),
        )
        .run();
}

fn spawn_ship(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Player,
        // The sprite is already blue: no tint needed.
        Sprite::from_image(asset_server.load("sprites/ship.png")),
        Transform::from_xyz(0.0, 0.0, SHIP_Z).with_scale(Vec3::splat(SHIP_SCALE)),
        Velocity::default(),
        ScreenWrap,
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

fn apply_velocity(time: Res<Time>, mut query: Query<(&Velocity, &mut Transform)>) {
    let dt = time.delta_secs();
    for (velocity, mut transform) in &mut query {
        transform.translation += velocity.0.extend(0.0) * dt;
    }
}

fn screen_wrap(
    window: Single<&Window, With<PrimaryWindow>>,
    mut query: Query<&mut Transform, With<ScreenWrap>>,
) {
    let half_width = window.width() / 2.0 + WRAP_MARGIN;
    let half_height = window.height() / 2.0 + WRAP_MARGIN;

    for mut transform in &mut query {
        let position = &mut transform.translation;
        if position.x > half_width {
            position.x = -half_width;
        } else if position.x < -half_width {
            position.x = half_width;
        }
        if position.y > half_height {
            position.y = -half_height;
        } else if position.y < -half_height {
            position.y = half_height;
        }
    }
}
