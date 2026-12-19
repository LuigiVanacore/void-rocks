//! The 2D camera and the screen shake effect.

use bevy::prelude::*;

/// Maximum camera offset, in pixels, at full trauma.
const MAX_SHAKE_OFFSET: f32 = 16.0;
/// How much trauma is removed per second.
const TRAUMA_DECAY: f32 = 2.5;

/// Screen shake intensity, from 0.0 (still) to 1.0 (maximum).
#[derive(Resource, Default)]
pub struct ScreenShake {
    pub trauma: f32,
}

impl ScreenShake {
    pub fn add_trauma(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount).min(1.0);
    }
}

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ScreenShake>()
            .add_systems(Startup, spawn_camera)
            .add_systems(Update, apply_screen_shake);
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn apply_screen_shake(
    time: Res<Time>,
    mut shake: ResMut<ScreenShake>,
    mut camera: Single<&mut Transform, With<Camera2d>>,
) {
    // Paused game (virtual clock stopped): keep the camera still.
    if time.delta_secs() == 0.0 {
        return;
    }

    // Squaring the trauma makes small shakes subtle and big ones strong.
    let strength = shake.trauma * shake.trauma * MAX_SHAKE_OFFSET;
    camera.translation.x = rand::random_range(-1.0..=1.0) * strength;
    camera.translation.y = rand::random_range(-1.0..=1.0) * strength;

    shake.trauma = (shake.trauma - TRAUMA_DECAY * time.delta_secs()).max(0.0);
}
