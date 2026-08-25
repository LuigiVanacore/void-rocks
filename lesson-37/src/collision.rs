//! Circle-circle collision detection.

use bevy::prelude::*;

/// Collision circle, in world pixels (already includes the sprite scale).
#[derive(Component, Debug, Clone, Copy)]
pub struct Collider {
    pub radius: f32,
}

/// Debug option: draw every collider as a circle (toggle with F1).
#[derive(Resource, Default)]
pub struct ShowColliders(pub bool);

pub struct CollisionPlugin;

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShowColliders>().add_systems(
            Update,
            (
                toggle_show_colliders,
                draw_colliders.run_if(|show: Res<ShowColliders>| show.0),
            ),
        );
    }
}

fn toggle_show_colliders(keys: Res<ButtonInput<KeyCode>>, mut show: ResMut<ShowColliders>) {
    if keys.just_pressed(KeyCode::F1) {
        show.0 = !show.0;
    }
}

fn draw_colliders(mut gizmos: Gizmos, query: Query<(&Transform, &Collider)>) {
    for (transform, collider) in &query {
        gizmos.circle_2d(
            Isometry2d::from_translation(transform.translation.truncate()),
            collider.radius,
            Color::srgb(0.024, 0.839, 0.627), // #06D6A0
        );
    }
}
