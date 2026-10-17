//! User interface: the menu screen.

use bevy::prelude::*;

use crate::state::GameState;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Menu), spawn_menu);
    }
}

fn spawn_menu(mut commands: Commands) {
    commands.spawn((Text::new("VOID ROCKS"), DespawnOnExit(GameState::Menu)));
}
