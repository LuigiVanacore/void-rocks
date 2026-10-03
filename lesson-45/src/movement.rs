//! Generic movement shared by every moving entity: ship, bullets,
//! asteroids and particles.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::schedule::GameSet;

/// How far outside the screen an entity goes before wrapping around.
const WRAP_MARGIN: f32 = 30.0;

/// Linear velocity, in pixels per second.
#[derive(Component, Default, Debug, Clone, Copy)]
pub struct Velocity(pub Vec2);

/// Rotation speed, in radians per second.
#[derive(Component, Default, Debug, Clone, Copy)]
pub struct AngularVelocity(pub f32);

/// Marker: entities with this component wrap around the screen edges.
#[derive(Component)]
pub struct ScreenWrap;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (apply_velocity, apply_angular_velocity, screen_wrap)
                .chain()
                .in_set(GameSet::Movement),
        );
    }
}

fn apply_velocity(time: Res<Time>, mut query: Query<(&Velocity, &mut Transform)>) {
    let dt = time.delta_secs();
    for (velocity, mut transform) in &mut query {
        transform.translation += velocity.0.extend(0.0) * dt;
    }
}

fn apply_angular_velocity(time: Res<Time>, mut query: Query<(&AngularVelocity, &mut Transform)>) {
    let dt = time.delta_secs();
    for (angular_velocity, mut transform) in &mut query {
        transform.rotate_z(angular_velocity.0 * dt);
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
