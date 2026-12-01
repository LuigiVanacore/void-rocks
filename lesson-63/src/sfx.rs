//! Sound effects. Every sound is a reaction to a message or a state change:
//! gameplay code never plays sounds directly.
//!
//! Note: named `SfxPlugin` because Bevy already has an `AudioPlugin`.

use bevy::audio::Volume;
use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::asteroid::{AsteroidSize, WaveStarted};
use crate::bullet::BulletFired;
use crate::collision::{AsteroidDestroyed, ShipDestroyed};
use crate::schedule::GameSet;
use crate::ship::ShieldRaised;
use crate::state::GameState;

/// The laser plays several times per second: keep it quiet.
const LASER_VOLUME: f32 = 0.4;
/// Large asteroids reuse the explosion sound, played slower (lower pitch).
const LARGE_EXPLOSION_SPEED: f32 = 0.6;

pub struct SfxPlugin;

impl Plugin for SfxPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnExit(GameState::Menu), play_start)
            .add_systems(OnEnter(GameState::GameOver), play_game_over)
            .add_systems(
                Update,
                (
                    play_laser,
                    play_asteroid_explosion,
                    play_ship_explosion,
                    play_shield_up,
                    play_wave_start,
                )
                    .in_set(GameSet::Response),
            );
    }
}

/// Spawns a one-shot sound entity, removed when the sound ends.
/// `PlaybackSettings::DESPAWN` can be tuned with `.with_volume()` and
/// `.with_speed()`.
fn play(commands: &mut Commands, sound: &Handle<AudioSource>, settings: PlaybackSettings) {
    commands.spawn((AudioPlayer(sound.clone()), settings));
}

fn play_laser(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut messages: MessageReader<BulletFired>,
) {
    for _ in messages.read() {
        let settings = PlaybackSettings::DESPAWN.with_volume(Volume::Linear(LASER_VOLUME));
        play(&mut commands, &assets.sfx_laser, settings);
    }
}

fn play_asteroid_explosion(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut messages: MessageReader<AsteroidDestroyed>,
) {
    for message in messages.read() {
        let settings = match message.asteroid.size {
            AsteroidSize::Large => PlaybackSettings::DESPAWN.with_speed(LARGE_EXPLOSION_SPEED),
            AsteroidSize::Medium | AsteroidSize::Small => PlaybackSettings::DESPAWN,
        };
        play(&mut commands, &assets.sfx_explosion, settings);
    }
}

fn play_ship_explosion(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut messages: MessageReader<ShipDestroyed>,
) {
    for _ in messages.read() {
        play(
            &mut commands,
            &assets.sfx_ship_explode,
            PlaybackSettings::DESPAWN,
        );
    }
}

fn play_shield_up(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut messages: MessageReader<ShieldRaised>,
) {
    for _ in messages.read() {
        play(
            &mut commands,
            &assets.sfx_shield_up,
            PlaybackSettings::DESPAWN,
        );
    }
}

fn play_wave_start(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut messages: MessageReader<WaveStarted>,
) {
    for _ in messages.read() {
        play(
            &mut commands,
            &assets.sfx_wave_start,
            PlaybackSettings::DESPAWN,
        );
    }
}

fn play_start(mut commands: Commands, assets: Res<GameAssets>) {
    play(&mut commands, &assets.sfx_start, PlaybackSettings::DESPAWN);
}

fn play_game_over(mut commands: Commands, assets: Res<GameAssets>) {
    play(
        &mut commands,
        &assets.sfx_game_over,
        PlaybackSettings::DESPAWN,
    );
}
