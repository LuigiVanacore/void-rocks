//! Game states: Menu -> Playing -> GameOver -> Menu.

use bevy::prelude::*;

use crate::score::Score;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Menu,
    Playing,
    GameOver,
}

pub struct StatePlugin;

impl Plugin for StatePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            // Temporary: no menu or game over screen yet.
            .add_systems(OnEnter(GameState::Menu), || {
                info!("Menu: press Enter to start")
            })
            .add_systems(OnEnter(GameState::GameOver), |score: Res<Score>| {
                info!("Game over! Score: {}. Press Enter", score.0)
            })
            .add_systems(
                Update,
                (
                    start_game.run_if(in_state(GameState::Menu)),
                    continue_after_game_over.run_if(in_state(GameState::GameOver)),
                    back_to_menu.run_if(not(in_state(GameState::Menu))),
                ),
            );
    }
}

/// Menu: press Enter to start a new game.
fn start_game(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>) {
    if keys.just_pressed(KeyCode::Enter) {
        next_state.set(GameState::Playing);
    }
}

/// Game over: press Enter to go back to the menu.
fn continue_after_game_over(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keys.just_pressed(KeyCode::Enter) {
        next_state.set(GameState::Menu);
    }
}

/// Escape always brings us back to the menu.
fn back_to_menu(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>) {
    if keys.just_pressed(KeyCode::Escape) {
        next_state.set(GameState::Menu);
    }
}
