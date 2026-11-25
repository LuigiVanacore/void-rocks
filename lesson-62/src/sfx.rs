//! Sound effects. Every sound is a reaction to a message or a state change.
//!
//! Note: named `SfxPlugin` because Bevy already has an `AudioPlugin`.

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::asteroid::AsteroidSize;
use crate::collision::AsteroidDestroyed;
use crate::schedule::GameSet;

/// Large asteroids reuse the explosion sound, played slower (lower pitch).
const LARGE_EXPLOSION_SPEED: f32 = 0.6;

pub struct SfxPlugin;

impl Plugin for SfxPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, play_asteroid_explosion.in_set(GameSet::Response));
    }
}

/// Spawns a one-shot sound entity, removed when the sound ends.
/// `PlaybackSettings::DESPAWN` can be tuned with `.with_volume()` and
/// `.with_speed()`.
fn play(commands: &mut Commands, sound: &Handle<AudioSource>, settings: PlaybackSettings) {
    commands.spawn((AudioPlayer(sound.clone()), settings));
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
