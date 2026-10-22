//! User interface: menu and HUD (score, lives, wave banner).

use bevy::prelude::*;

use crate::movement::AngularVelocity;
use crate::score::Score;
use crate::state::GameState;

const TEXT_COLOR: Color = Color::srgb(0.91, 0.925, 0.957); // #E8ECF4
const TEXT_SECONDARY: Color = Color::srgb(0.541, 0.58, 0.659); // #8A94A8
const TEXT_ACCENT: Color = Color::srgb(1.0, 0.82, 0.4); // #FFD166
const HUD_MARGIN: f32 = 24.0;
/// The menu ship is drawn bigger than in game.
const MENU_SHIP_SCALE: f32 = 1.6;

#[derive(Component)]
struct HudScore;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Menu), spawn_menu)
            .add_systems(OnEnter(GameState::Playing), spawn_hud)
            .add_systems(
                Update,
                update_score_text
                    .run_if(resource_changed::<Score>)
                    .run_if(in_state(GameState::Playing)),
            );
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

/// A full-screen column that centers its children.
fn centered_column(state: GameState) -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(16.0),
            ..default()
        },
        DespawnOnExit(state),
    )
}

fn spawn_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/future.ttf");
    let thin = asset_server.load("fonts/future_thin.ttf");
    let (font, thin) = (&font, &thin);
    commands.spawn((
        centered_column(GameState::Menu),
        children![
            text("VOID ROCKS", font, 80.0, TEXT_COLOR),
            // Empty space where the decorative ship spins.
            Node {
                height: Val::Px(180.0),
                ..default()
            },
            text("Press ENTER to start", font, 32.0, TEXT_ACCENT),
            text(
                "LEFT / RIGHT rotate    UP thrust    SPACE fire    P pause",
                thin,
                22.0,
                TEXT_SECONDARY
            ),
        ],
    ));

    // A big ship spinning slowly behind the menu. It reuses the same
    // AngularVelocity component as the asteroids: no new system needed.
    commands.spawn((
        Sprite::from_image(asset_server.load("sprites/ship.png")),
        Transform::from_xyz(0.0, 10.0, 2.0).with_scale(Vec3::splat(MENU_SHIP_SCALE)),
        AngularVelocity(0.6),
        DespawnOnExit(GameState::Menu),
    ));
}

fn spawn_hud(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/future.ttf");

    // Score, top left.
    commands.spawn((
        text("SCORE 000000", &font, 32.0, TEXT_COLOR),
        HudScore,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(HUD_MARGIN),
            top: Val::Px(HUD_MARGIN),
            ..default()
        },
        DespawnOnExit(GameState::Playing),
    ));
}

fn update_score_text(score: Res<Score>, mut text: Single<&mut Text, With<HudScore>>) {
    text.0 = format!("SCORE {:06}", score.0);
}
