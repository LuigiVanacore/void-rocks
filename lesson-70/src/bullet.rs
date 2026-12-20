//! Bullets (lasers): spawned by the ship, destroyed by time or by hitting
//! an asteroid.

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::collision::Collider;
use crate::lifetime::Lifetime;
use crate::movement::{ScreenWrap, Velocity};
use crate::state::GameState;

const BULLET_SPEED: f32 = 700.0;
const BULLET_LIFETIME: f32 = 0.9;
const BULLET_RADIUS: f32 = 4.0;
/// The laser sprite is 9 x 54 pixels: about 5 x 32 on screen.
const BULLET_SCALE: Vec3 = Vec3::splat(0.6);
const BULLET_Z: f32 = 1.0;

#[derive(Component)]
pub struct Bullet;

/// Sent every time the ship fires (used for the sound effect).
#[derive(Message)]
pub struct BulletFired;

pub struct BulletPlugin;

impl Plugin for BulletPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<BulletFired>();
    }
}

/// Spawns one bullet at `position`, flying in `direction`.
/// `inherited_velocity` is the ship velocity, added so that every bullet
/// leaves the ship at the same speed, as seen from the ship.
pub fn spawn_bullet(
    commands: &mut Commands,
    assets: &GameAssets,
    position: Vec2,
    rotation: Quat,
    direction: Vec2,
    inherited_velocity: Vec2,
) {
    commands.spawn((
        Bullet,
        Sprite::from_image(assets.laser.clone()),
        Transform {
            translation: position.extend(BULLET_Z),
            rotation,
            scale: BULLET_SCALE,
        },
        Velocity(direction * BULLET_SPEED + inherited_velocity),
        Collider {
            radius: BULLET_RADIUS,
        },
        Lifetime::from_seconds(BULLET_LIFETIME),
        ScreenWrap,
        DespawnOnExit(GameState::Playing),
    ));
}
