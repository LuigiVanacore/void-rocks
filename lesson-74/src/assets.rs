//! All asset handles in one resource, loaded once when the app starts.
//!
//! Graphics, fonts and sounds come from Kenney's "Space Shooter Redux"
//! pack (CC0), see `CREDITS.md`.

use bevy::prelude::*;

/// The textures of one rock family (one color), for every size.
pub struct RockTextures {
    pub large: [Handle<Image>; 4],
    pub medium: [Handle<Image>; 2],
    pub small: [Handle<Image>; 2],
    /// Tiny pieces, used as debris when a rock explodes.
    pub tiny: [Handle<Image>; 2],
}

impl RockTextures {
    fn load(server: &AssetServer, family: &str) -> Self {
        let path = |size: &str, n: u32| format!("sprites/rock_{family}_{size}_{n}.png");
        Self {
            large: [1, 2, 3, 4].map(|n| server.load(path("large", n))),
            medium: [1, 2].map(|n| server.load(path("medium", n))),
            small: [1, 2].map(|n| server.load(path("small", n))),
            tiny: [1, 2].map(|n| server.load(path("tiny", n))),
        }
    }
}

#[derive(Resource)]
pub struct GameAssets {
    pub ship: Handle<Image>,
    /// Cracks drawn over the ship after losing 1, 2 or 3 lives.
    pub ship_damage: [Handle<Image>; 3],
    pub flame: Handle<Image>,
    pub shield: Handle<Image>,
    pub laser: Handle<Image>,
    pub laser_hit: Handle<Image>,
    /// One entry per rock family (see `asteroid::RockFamily`).
    pub rocks: [RockTextures; 2],
    /// Small white sparkles: explosion particles and background stars.
    pub sparks: [Handle<Image>; 3],
    pub background: Handle<Image>,
    pub life_icon: Handle<Image>,
    pub font: Handle<Font>,
    pub font_thin: Handle<Font>,
    pub sfx_laser: Handle<AudioSource>,
    pub sfx_explosion: Handle<AudioSource>,
    pub sfx_ship_explode: Handle<AudioSource>,
    pub sfx_shield_up: Handle<AudioSource>,
    pub sfx_wave_start: Handle<AudioSource>,
    pub sfx_game_over: Handle<AudioSource>,
    pub sfx_start: Handle<AudioSource>,
}

/// `FromWorld` lets Bevy build the resource using other resources,
/// here the `AssetServer`.
impl FromWorld for GameAssets {
    fn from_world(world: &mut World) -> Self {
        let server = world.resource::<AssetServer>();
        Self {
            ship: server.load("sprites/ship.png"),
            ship_damage: [1, 2, 3].map(|n| server.load(format!("sprites/ship_damage_{n}.png"))),
            flame: server.load("sprites/flame.png"),
            shield: server.load("sprites/shield.png"),
            laser: server.load("sprites/laser.png"),
            laser_hit: server.load("sprites/laser_hit.png"),
            rocks: [
                RockTextures::load(server, "grey"),
                RockTextures::load(server, "brown"),
            ],
            sparks: [1, 2, 3].map(|n| server.load(format!("sprites/spark_{n}.png"))),
            background: server.load("sprites/background.png"),
            life_icon: server.load("sprites/life_icon.png"),
            font: server.load("fonts/future.ttf"),
            font_thin: server.load("fonts/future_thin.ttf"),
            sfx_laser: server.load("audio/laser.ogg"),
            sfx_explosion: server.load("audio/explosion.ogg"),
            sfx_ship_explode: server.load("audio/ship_explode.ogg"),
            sfx_shield_up: server.load("audio/shield_up.ogg"),
            sfx_wave_start: server.load("audio/wave_start.ogg"),
            sfx_game_over: server.load("audio/game_over.ogg"),
            sfx_start: server.load("audio/start.ogg"),
        }
    }
}

pub struct AssetsPlugin;

impl Plugin for AssetsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameAssets>();
    }
}
