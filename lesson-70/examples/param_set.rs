//! ParamSet: two queries that overlap, used one at a time.
//!
//! `drift` moves every entity, then reads the ship from the same
//! `Transform` component. The two queries overlap (the ship is in both),
//! so `Without` cannot separate them: they go in a `ParamSet`.
//! The app exits after three frames.
//!
//! Run with: `cargo run --example param_set`

// Long query types are normal in Bevy code (see `src/main.rs`).
#![allow(clippy::type_complexity)]

use bevy::log::LogPlugin;
use bevy::prelude::*;

#[derive(Component)]
struct Ship;

fn main() {
    App::new()
        .add_plugins((MinimalPlugins, LogPlugin::default()))
        .add_systems(Startup, spawn)
        .add_systems(Update, drift)
        .run();
}

fn spawn(mut commands: Commands) {
    commands.spawn((Ship, Transform::default()));
    commands.spawn(Transform::from_xyz(100.0, 0.0, 0.0));
}

/// Moves everything to the right, then logs where the ship is.
fn drift(
    mut set: ParamSet<(Query<&mut Transform>, Query<&Transform, With<Ship>>)>,
    mut frames: Local<u32>,
    mut exit: MessageWriter<AppExit>,
) {
    // First query: every transform, mutable.
    for mut transform in &mut set.p0() {
        transform.translation.x += 10.0;
    }

    // Second query: only the ship. The first one is no longer in use.
    let ships = set.p1();
    if let Ok(ship) = ships.single() {
        info!("The ship is at x = {}", ship.translation.x);
    }

    *frames += 1;
    if *frames == 3 {
        exit.write(AppExit::Success);
    }
}
