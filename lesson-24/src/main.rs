use bevy::prelude::*;
use bevy::sprite::Anchor;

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

/// Linear velocity, in pixels per second.
#[derive(Component, Default, Debug, Clone, Copy)]
struct Velocity(Vec2);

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
        .add_systems(Startup, (spawn_camera, spawn_ship))
        .add_systems(Update, (rotate_ship, thrust_ship, apply_velocity))
        .run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn spawn_ship(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Player,
        // The sprite is already blue: no tint needed.
        Sprite::from_image(asset_server.load("sprites/ship.png")),
        Transform::from_xyz(0.0, 0.0, SHIP_Z).with_scale(Vec3::splat(SHIP_SCALE)),
        Velocity::default(),
        children![(
            Flame,
            Sprite::from_image(asset_server.load("sprites/flame.png")),
            // Anchored at its top edge: when the flame gets longer,
            // it grows downwards and stays attached to the ship.
            Anchor::TOP_CENTER,
            // Slightly behind the ship (negative z).
            Transform::from_xyz(0.0, FLAME_OFFSET_Y, -0.1).with_scale(Vec3::splat(FLAME_SCALE)),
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
) {
    let (transform, mut velocity) = ship.into_inner();
    let dt = time.delta_secs();

    if keys.any_pressed([KeyCode::ArrowUp, KeyCode::KeyW]) {
        // The ship sprite points up, so "forward" is the transform's up direction.
        let forward = transform.up().truncate();
        velocity.0 += forward * SHIP_THRUST * dt;
        velocity.0 = velocity.0.clamp_length_max(SHIP_MAX_SPEED);
    }

    // Drag slows the ship down. Using exp() keeps it frame-rate independent.
    velocity.0 *= (-SHIP_DRAG * dt).exp();
}

fn apply_velocity(time: Res<Time>, mut query: Query<(&Velocity, &mut Transform)>) {
    let dt = time.delta_secs();
    for (velocity, mut transform) in &mut query {
        transform.translation += velocity.0.extend(0.0) * dt;
    }
}
