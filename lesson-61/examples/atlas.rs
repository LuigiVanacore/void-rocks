//! Texture atlas: several sprites cut out of one big image.
//!
//! `sprites/atlas.png` is Kenney's full sprite sheet (1024 x 1024). The
//! layout lists the rectangles we need: for now, only the ship.
//!
//! Run with: `cargo run --example atlas`

use bevy::prelude::*;

/// A rectangle from its top-left corner and its size, as `sheet.xml` lists it.
const fn rect(x: u32, y: u32, width: u32, height: u32) -> URect {
    URect {
        min: UVec2::new(x, y),
        max: UVec2::new(x + width, y + height),
    }
}

/// The player ship (`playerShip1_blue`).
const SHIP_RECT: URect = rect(211, 941, 99, 75);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let mut layout = TextureAtlasLayout::new_empty(UVec2::splat(1024));
    let ship_index = layout.add_texture(SHIP_RECT);
    let layout = layouts.add(layout);
    let image = asset_server.load("sprites/atlas.png");

    commands.spawn(Camera2d);
    commands.spawn((
        Sprite::from_atlas_image(
            image,
            TextureAtlas {
                layout,
                index: ship_index,
            },
        ),
        Transform::from_xyz(0.0, 120.0, 0.0).with_scale(Vec3::splat(2.0)),
    ));
}
