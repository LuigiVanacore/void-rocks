//! Void Rocks: a small 2D space shooter built with Bevy.
//!
//! Every gameplay feature lives in its own plugin. `main` only configures
//! the window and adds the plugins.

// Bevy systems often take many parameters and long query types:
// these two Clippy lints are noise in Bevy code (Bevy's own template allows them).
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod assets;
mod asteroid;
mod bullet;
mod camera;
mod collision;
mod effects;
mod lifetime;
mod movement;
mod schedule;
mod score;
mod sfx;
mod ship;
mod state;
mod ui;

use bevy::prelude::*;

/// Same color as the tiled background (`sprites/background.png`),
/// so nothing flashes while that image is still loading.
const BACKGROUND_COLOR: Color = Color::srgb_u8(0x3A, 0x2E, 0x3F); // #3A2E3F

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
        // Core plugins: states, system ordering, assets, camera.
        .add_plugins((
            state::StatePlugin,
            schedule::SchedulePlugin,
            assets::AssetsPlugin,
            camera::CameraPlugin,
        ))
        // Gameplay plugins.
        .add_plugins((
            movement::MovementPlugin,
            lifetime::LifetimePlugin,
            ship::ShipPlugin,
            bullet::BulletPlugin,
            asteroid::AsteroidPlugin,
            collision::CollisionPlugin,
            score::ScorePlugin,
        ))
        // Presentation plugins.
        .add_plugins((ui::UiPlugin, sfx::SfxPlugin, effects::EffectsPlugin))
        .run();
}
