//! User interface: the menu screen.

use bevy::prelude::*;

use crate::state::GameState;

const TEXT_COLOR: Color = Color::srgb(0.91, 0.925, 0.957); // #E8ECF4
const TEXT_ACCENT: Color = Color::srgb(1.0, 0.82, 0.4); // #FFD166

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Menu), spawn_menu);
    }
}

/// A text with the given font, size and color.
fn text(content: impl Into<String>, font: &Handle<Font>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(content),
        TextFont::from_font_size(size).with_font(font.clone()),
        TextColor(color),
    )
}

fn spawn_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/future.ttf");
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(16.0),
            ..default()
        },
        DespawnOnExit(GameState::Menu),
        children![
            text("VOID ROCKS", &font, 80.0, TEXT_COLOR),
            text("Press ENTER to start", &font, 32.0, TEXT_ACCENT),
        ],
    ));
}
