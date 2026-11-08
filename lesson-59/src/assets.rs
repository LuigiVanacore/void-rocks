//! All asset handles in one resource, loaded once when the app starts.

use bevy::prelude::*;

#[derive(Resource)]
pub struct GameAssets {
    pub ship: Handle<Image>,
    /// Cracks drawn over the ship after losing 1, 2 or 3 lives.
    pub ship_damage: [Handle<Image>; 3],
    pub flame: Handle<Image>,
    pub shield: Handle<Image>,
    pub laser: Handle<Image>,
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
        }
    }
}

pub struct AssetsPlugin;

impl Plugin for AssetsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameAssets>();
    }
}
