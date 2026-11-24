//! Texture atlas: several sprites cut out of one big image.
//!
//! `sprites/atlas.png` is Kenney's full sprite sheet (1024 x 1024). The
//! layout lists the rectangles we need: three flame frames and the ship.
//! The ship uses a fixed index; the flame cycles through its three frames.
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

/// The blue flame frames in `atlas.png` (from Kenney's `sheet.xml`).
const FLAME_FRAMES: [URect; 3] = [
    rect(827, 867, 16, 40), // fire08
    rect(811, 663, 16, 40), // fire09
    rect(812, 206, 16, 40), // fire10
];
/// The player ship (`playerShip1_blue`).
const SHIP_RECT: URect = rect(211, 941, 99, 75);

#[derive(Component)]
struct FrameTimer(Timer);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, animate)
        .run();
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    // Indices 0, 1, 2: the flame frames. Index 3: the ship.
    let mut layout = TextureAtlasLayout::new_empty(UVec2::splat(1024));
    for rect in FLAME_FRAMES {
        layout.add_texture(rect);
    }
    let ship_index = layout.add_texture(SHIP_RECT);
    let layout = layouts.add(layout);
    let image = asset_server.load("sprites/atlas.png");

    commands.spawn(Camera2d);
    commands.spawn((
        Sprite::from_atlas_image(
            image.clone(),
            TextureAtlas {
                layout: layout.clone(),
                index: ship_index,
            },
        ),
        Transform::from_xyz(0.0, 120.0, 0.0).with_scale(Vec3::splat(2.0)),
    ));
    commands.spawn((
        Sprite::from_atlas_image(image, TextureAtlas { layout, index: 0 }),
        Transform::from_xyz(0.0, -80.0, 0.0).with_scale(Vec3::splat(4.0)),
        FrameTimer(Timer::from_seconds(0.08, TimerMode::Repeating)),
    ));
}

/// Moves each animated sprite to its next frame when its timer fires.
fn animate(time: Res<Time>, mut query: Query<(&mut FrameTimer, &mut Sprite)>) {
    for (mut timer, mut sprite) in &mut query {
        timer.0.tick(time.delta());
        if timer.0.just_finished()
            && let Some(atlas) = sprite.texture_atlas.as_mut()
        {
            atlas.index = (atlas.index + 1) % FLAME_FRAMES.len();
        }
    }
}
