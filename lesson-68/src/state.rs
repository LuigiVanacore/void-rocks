//! Game states: Menu -> Playing -> GameOver -> Menu, plus a pause sub-state
//! that only exists while playing.

use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Menu,
    Playing,
    GameOver,
}

/// Only exists while `GameState::Playing`: Bevy adds it when we enter
/// `Playing` (as `Running`) and removes it when we leave.
#[derive(SubStates, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[source(GameState = GameState::Playing)]
pub enum PauseState {
    #[default]
    Running,
    Paused,
}

pub struct StatePlugin;

impl Plugin for StatePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .add_sub_state::<PauseState>()
            // Pausing stops the virtual clock: every system that uses
            // `Res<Time>` sees a delta of zero, so everything freezes.
            .add_systems(OnEnter(PauseState::Paused), pause_time)
            // Also runs when we leave `Playing` while paused (Escape),
            // because the sub-state is removed.
            .add_systems(OnExit(PauseState::Paused), unpause_time)
            .add_systems(
                Update,
                (
                    start_game.run_if(in_state(GameState::Menu)),
                    toggle_pause.run_if(in_state(GameState::Playing)),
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

/// Playing: P pauses and resumes the game.
fn toggle_pause(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<PauseState>>,
    mut next_state: ResMut<NextState<PauseState>>,
) {
    if keys.just_pressed(KeyCode::KeyP) {
        next_state.set(match state.get() {
            PauseState::Running => PauseState::Paused,
            PauseState::Paused => PauseState::Running,
        });
    }
}

fn pause_time(mut time: ResMut<Time<Virtual>>) {
    time.pause();
}

fn unpause_time(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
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
