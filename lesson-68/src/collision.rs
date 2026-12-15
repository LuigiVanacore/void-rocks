//! Circle-circle collision detection. Collisions despawn what was hit and
//! send messages: other plugins decide what happens next.

use bevy::prelude::*;

use crate::asteroid::Asteroid;
use crate::bullet::Bullet;
use crate::movement::Velocity;
use crate::schedule::GameSet;
use crate::ship::{Invulnerable, Player};

/// Collision circle, in world pixels (already includes the sprite scale).
#[derive(Component, Debug, Clone, Copy)]
pub struct Collider {
    pub radius: f32,
}

/// A bullet destroyed an asteroid.
#[derive(Message, Debug, Clone, Copy)]
pub struct AsteroidDestroyed {
    pub asteroid: Asteroid,
    pub position: Vec2,
    pub velocity: Vec2,
    /// Where the bullet hit (used for the impact flash).
    pub impact: Vec2,
}

/// An asteroid hit the ship.
#[derive(Message, Debug, Clone, Copy)]
pub struct ShipDestroyed {
    pub position: Vec2,
}

/// Debug option: draw every collider as a circle (toggle with F1).
#[derive(Resource, Default)]
pub struct ShowColliders(pub bool);

pub struct CollisionPlugin;

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<AsteroidDestroyed>()
            .add_message::<ShipDestroyed>()
            .init_resource::<ShowColliders>()
            .add_systems(
                Update,
                (
                    (bullet_asteroid_collisions, ship_asteroid_collisions)
                        .in_set(GameSet::Collision),
                    toggle_show_colliders,
                    draw_colliders.run_if(|show: Res<ShowColliders>| show.0),
                ),
            );
    }
}

fn overlaps(a: &Transform, a_collider: &Collider, b: &Transform, b_collider: &Collider) -> bool {
    let distance = a.translation.truncate().distance(b.translation.truncate());
    distance < a_collider.radius + b_collider.radius
}

fn bullet_asteroid_collisions(
    mut commands: Commands,
    bullets: Query<(Entity, &Transform, &Collider), With<Bullet>>,
    asteroids: Query<(Entity, &Transform, &Collider, &Asteroid, &Velocity)>,
    mut destroyed: MessageWriter<AsteroidDestroyed>,
) {
    // Two bullets can hit the same asteroid in the same frame:
    // remember which asteroids are already gone.
    let mut hit_asteroids = Vec::new();

    for (bullet, bullet_transform, bullet_collider) in &bullets {
        for (asteroid, asteroid_transform, asteroid_collider, data, velocity) in &asteroids {
            if hit_asteroids.contains(&asteroid) {
                continue;
            }
            if overlaps(
                bullet_transform,
                bullet_collider,
                asteroid_transform,
                asteroid_collider,
            ) {
                commands.entity(bullet).despawn();
                commands.entity(asteroid).despawn();
                hit_asteroids.push(asteroid);
                destroyed.write(AsteroidDestroyed {
                    asteroid: *data,
                    position: asteroid_transform.translation.truncate(),
                    velocity: velocity.0,
                    impact: bullet_transform.translation.truncate(),
                });
                // This bullet is used up: move on to the next one.
                break;
            }
        }
    }
}

fn ship_asteroid_collisions(
    mut commands: Commands,
    ship: Single<(Entity, &Transform, &Collider), (With<Player>, Without<Invulnerable>)>,
    asteroids: Query<(&Transform, &Collider), With<Asteroid>>,
    mut ship_destroyed: MessageWriter<ShipDestroyed>,
) {
    let (ship_entity, ship_transform, ship_collider) = *ship;

    let hit = asteroids
        .iter()
        .any(|(transform, collider)| overlaps(ship_transform, ship_collider, transform, collider));

    if hit {
        commands.entity(ship_entity).despawn();
        ship_destroyed.write(ShipDestroyed {
            position: ship_transform.translation.truncate(),
        });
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
