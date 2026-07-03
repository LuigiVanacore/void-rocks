use bevy::prelude::*;

/// Same color as the tiled background (`sprites/background.png`),
/// so nothing flashes while that image is still loading.
const BACKGROUND_COLOR: Color = Color::srgb_u8(0x3A, 0x2E, 0x3F); // #3A2E3F

/// Marker for the player ship.
#[derive(Component)]
struct Player;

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
        .run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn spawn_ship(mut commands: Commands) {
    let ship = commands.spawn((Player, Transform::default())).id();
    info!("Spawned the ship: {ship}");
}
