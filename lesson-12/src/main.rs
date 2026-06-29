use bevy::prelude::*;

/// Same color as the tiled background (`sprites/background.png`),
/// so nothing flashes while that image is still loading.
const BACKGROUND_COLOR: Color = Color::srgb_u8(0x3A, 0x2E, 0x3F); // #3A2E3F

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Void Rocks".into(),
                resolution: (1280, 720).into(),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(BACKGROUND_COLOR))
        .add_systems(Startup, hello)
        .add_systems(Update, frame_log)
        .run();
}

fn hello() {
    info!("Hello from a Startup system!");
}

/// Counts frames and logs every 60th one.
fn frame_log(mut frames: Local<u32>) {
    *frames += 1;
    if frames.is_multiple_of(60) {
        info!("Update has run {} times", *frames);
    }
}
