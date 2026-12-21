//! The player ship: spawning, input, thrust flame, firing, shield, lives
//! and respawn.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::assets::GameAssets;
use crate::bullet::{BulletFired, spawn_bullet};
use crate::collision::{Collider, ShipDestroyed};
use crate::movement::{ScreenWrap, Velocity};
use crate::schedule::GameSet;
use crate::score::Lives;
use crate::state::GameState;

/// Accent color of the player (shield bubble), matches the blue ship sprite.
pub const SHIP_COLOR: Color = Color::srgb(0.298, 0.788, 0.941); // #4CC9F0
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
/// The shield picture is not centered in its PNG: move it down a little.
const SHIELD_OFFSET_Y: f32 = -11.0;
const SHIELD_ALPHA_MIN: f32 = 0.25;
const SHIELD_ALPHA_MAX: f32 = 0.6;
/// Speed of the shield pulse, in radians per second.
const SHIELD_PULSE_SPEED: f32 = 8.0;

/// Bullets spawn on the tip of the ship, this far from its center.
const BULLET_SPAWN_OFFSET: f32 = 28.0;
const FIRE_COOLDOWN: f32 = 0.2;

const INVULNERABLE_SECS: f32 = 2.5;
const RESPAWN_DELAY: f32 = 1.5;

/// Marker for the player ship.
#[derive(Component)]
pub struct Player;

/// Marker for the engine flame, a child entity of the ship.
#[derive(Component)]
pub struct Flame;

/// Marker for the shield bubble, a child entity of the ship.
#[derive(Component)]
pub struct Shield;

/// Time left before the ship can fire again.
#[derive(Component)]
pub struct FireCooldown(pub Timer);

/// While present, asteroids cannot hurt the ship (and the shield is shown).
#[derive(Component)]
pub struct Invulnerable(pub Timer);

/// Sent when the ship gets its temporary shield (used for the sound effect).
#[derive(Message)]
pub struct ShieldRaised;

/// Running while the ship is destroyed and waiting to respawn.
#[derive(Resource, Default)]
pub struct RespawnTimer(pub Option<Timer>);

pub struct ShipPlugin;

impl Plugin for ShipPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RespawnTimer>()
            .add_message::<ShieldRaised>()
            .add_systems(OnEnter(GameState::Playing), start_ship)
            .add_systems(
                Update,
                (
                    (rotate_ship, thrust_ship, fire_bullets).in_set(GameSet::Input),
                    on_ship_destroyed.in_set(GameSet::Response),
                    (tick_invulnerability, tick_respawn)
                        .in_set(GameSet::Cleanup)
                        .run_if(in_state(GameState::Playing)),
                ),
            );
    }
}

/// Spawns the ship at the center of the screen, with its flame, its shield
/// and (after losing lives) some damage marks as children.
pub fn spawn_ship(commands: &mut Commands, assets: &GameAssets, lives: u32, invulnerable: bool) {
    // Start with a finished cooldown, so the first shot is immediate.
    let mut fire_cooldown = Timer::from_seconds(FIRE_COOLDOWN, TimerMode::Once);
    fire_cooldown.finish();

    let mut ship = commands.spawn((
        Player,
        // The sprite is already blue: no tint needed.
        Sprite::from_image(assets.ship.clone()),
        Transform::from_xyz(0.0, 0.0, SHIP_Z).with_scale(Vec3::splat(SHIP_SCALE)),
        Velocity::default(),
        ScreenWrap,
        Collider {
            radius: SHIP_RADIUS,
        },
        FireCooldown(fire_cooldown),
        DespawnOnExit(GameState::Playing),
        children![
            (
                Flame,
                Sprite::from_image(assets.flame.clone()),
                // Anchored at its top edge: when the flame gets longer,
                // it grows downwards and stays attached to the ship.
                Anchor::TOP_CENTER,
                // Slightly behind the ship (negative z).
                Transform::from_xyz(0.0, FLAME_OFFSET_Y, -0.1).with_scale(Vec3::splat(FLAME_SCALE)),
                Visibility::Hidden,
            ),
            (
                Shield,
                Sprite {
                    image: assets.shield.clone(),
                    color: SHIP_COLOR.with_alpha(SHIELD_ALPHA_MAX),
                    ..default()
                },
                Transform::from_xyz(0.0, SHIELD_OFFSET_Y, 0.1),
                if invulnerable {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
            ),
        ],
    ));

    if invulnerable {
        ship.insert(Invulnerable(Timer::from_seconds(
            INVULNERABLE_SECS,
            TimerMode::Once,
        )));
    }

    // Damage marks: the more lives lost, the more cracks on the hull.
    let lives_lost = Lives::default().0.saturating_sub(lives) as usize;
    if let Some(damage) = lives_lost
        .checked_sub(1)
        .and_then(|i| assets.ship_damage.get(i))
    {
        ship.with_child((
            Sprite::from_image(damage.clone()),
            Transform::from_xyz(0.0, 0.0, 0.05),
        ));
    }
}

fn start_ship(mut commands: Commands, assets: Res<GameAssets>, mut respawn: ResMut<RespawnTimer>) {
    respawn.0 = None;
    spawn_ship(&mut commands, &assets, Lives::default().0, false);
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
    assets: Res<GameAssets>,
    ship: Single<(&Transform, &Velocity, &mut FireCooldown), With<Player>>,
    mut bullet_fired: MessageWriter<BulletFired>,
) {
    let (transform, velocity, mut cooldown) = ship.into_inner();
    cooldown.0.tick(time.delta());

    if keys.pressed(KeyCode::Space) && cooldown.0.is_finished() {
        cooldown.0.reset();

        let forward = transform.up().truncate();
        let position = transform.translation.truncate() + forward * BULLET_SPAWN_OFFSET;
        spawn_bullet(
            &mut commands,
            &assets,
            position,
            transform.rotation,
            forward,
            velocity.0,
        );
        bullet_fired.write(BulletFired);
    }
}

/// When the ship is destroyed, lose a life and start the respawn timer.
fn on_ship_destroyed(
    mut messages: MessageReader<ShipDestroyed>,
    mut lives: ResMut<Lives>,
    mut respawn: ResMut<RespawnTimer>,
) {
    for _ in messages.read() {
        lives.0 = lives.0.saturating_sub(1);
        respawn.0 = Some(Timer::from_seconds(RESPAWN_DELAY, TimerMode::Once));
    }
}

/// After the respawn delay: bring the ship back with a shield, or end the game.
fn tick_respawn(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    lives: Res<Lives>,
    mut respawn: ResMut<RespawnTimer>,
    mut next_state: ResMut<NextState<GameState>>,
    mut shield_raised: MessageWriter<ShieldRaised>,
) {
    let Some(timer) = respawn.0.as_mut() else {
        return;
    };
    timer.tick(time.delta());
    if !timer.is_finished() {
        return;
    }

    respawn.0 = None;
    if lives.0 > 0 {
        spawn_ship(&mut commands, &assets, lives.0, true);
        shield_raised.write(ShieldRaised);
    } else {
        next_state.set(GameState::GameOver);
    }
}

/// Makes the shield pulse while the ship is invulnerable, then removes
/// the component and hides the shield.
fn tick_invulnerability(
    mut commands: Commands,
    time: Res<Time>,
    mut ships: Query<(Entity, &mut Invulnerable), With<Player>>,
    mut shield: Query<(&mut Sprite, &mut Visibility), With<Shield>>,
) {
    for (entity, mut invulnerable) in &mut ships {
        invulnerable.0.tick(time.delta());
        let Ok((mut sprite, mut visibility)) = shield.single_mut() else {
            continue;
        };

        if invulnerable.0.is_finished() {
            commands.entity(entity).remove::<Invulnerable>();
            *visibility = Visibility::Hidden;
        } else {
            let pulse = (invulnerable.0.elapsed_secs() * SHIELD_PULSE_SPEED).sin() * 0.5 + 0.5;
            let alpha = SHIELD_ALPHA_MIN + (SHIELD_ALPHA_MAX - SHIELD_ALPHA_MIN) * pulse;
            sprite.color = SHIP_COLOR.with_alpha(alpha);
            *visibility = Visibility::Inherited;
        }
    }
}
