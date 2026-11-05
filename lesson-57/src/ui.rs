//! User interface: menu, HUD (score, lives, wave banner), pause and
//! game over screens.

use bevy::prelude::*;

use crate::asteroid::Wave;
use crate::movement::AngularVelocity;
use crate::score::{HighScore, Lives, Score, update_high_score, wave_bonus};
use crate::state::{GameState, PauseState};

const TEXT_COLOR: Color = Color::srgb(0.91, 0.925, 0.957); // #E8ECF4
const TEXT_SECONDARY: Color = Color::srgb(0.541, 0.58, 0.659); // #8A94A8
const TEXT_ACCENT: Color = Color::srgb(1.0, 0.82, 0.4); // #FFD166
const HUD_MARGIN: f32 = 24.0;
/// The life icon is 33 x 26 pixels: shown at its original size.
const LIFE_ICON_SIZE: Vec2 = Vec2::new(33.0, 26.0);
/// The menu ship is drawn bigger than in game.
const MENU_SHIP_SCALE: f32 = 1.6;

#[derive(Component)]
struct HudScore;

#[derive(Component)]
struct HudLives;

#[derive(Component)]
struct LifeIcon;

#[derive(Component)]
struct WaveBanner;

/// "BONUS +N" line under the wave banner.
#[derive(Component)]
struct WaveBonusText;

/// Text that slowly fades in and out ("Press ENTER").
#[derive(Component)]
struct Blink;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Menu), spawn_menu)
            .add_systems(OnEnter(GameState::Playing), spawn_hud)
            .add_systems(OnEnter(PauseState::Paused), spawn_pause_screen)
            .add_systems(
                OnEnter(GameState::GameOver),
                spawn_game_over.after(update_high_score),
            )
            .add_systems(
                Update,
                (
                    update_score_text.run_if(resource_changed::<Score>),
                    update_life_icons.run_if(resource_changed::<Lives>),
                    update_wave_banner,
                )
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(Update, blink_text);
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
            (text("Press ENTER to start", font, 32.0, TEXT_ACCENT), Blink),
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
    let thin = asset_server.load("fonts/future_thin.ttf");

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

    // Lives, top right. The icons are added by `update_life_icons`.
    commands.spawn((
        HudLives,
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(HUD_MARGIN),
            top: Val::Px(HUD_MARGIN),
            column_gap: Val::Px(8.0),
            ..default()
        },
        DespawnOnExit(GameState::Playing),
    ));

    // Wave banner, centered, shown only between waves.
    commands.spawn((
        centered_column(GameState::Playing),
        children![
            (
                text("", &font, 56.0, TEXT_ACCENT),
                WaveBanner,
                Visibility::Hidden
            ),
            (
                text("", &thin, 28.0, TEXT_COLOR),
                WaveBonusText,
                Visibility::Hidden
            ),
        ],
    ));
}

/// A dark overlay with "PAUSED", removed automatically when the pause ends.
fn spawn_pause_screen(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/future.ttf");
    let thin = asset_server.load("fonts/future_thin.ttf");
    commands.spawn((
        centered_column(GameState::Playing),
        // Despawned on resume, but also when leaving `Playing` (Escape).
        DespawnOnExit(PauseState::Paused),
        BackgroundColor(Color::BLACK.with_alpha(0.5)),
        children![
            text("PAUSED", &font, 72.0, TEXT_COLOR),
            (text("Press P to resume", &font, 28.0, TEXT_ACCENT), Blink),
            text("ESC back to menu", &thin, 22.0, TEXT_SECONDARY),
        ],
    ));
}

fn update_score_text(score: Res<Score>, mut text: Single<&mut Text, With<HudScore>>) {
    text.0 = format!("SCORE {:06}", score.0);
}

/// Rebuilds the row of ship icons when the number of lives changes.
fn update_life_icons(
    mut commands: Commands,
    lives: Res<Lives>,
    asset_server: Res<AssetServer>,
    container: Single<Entity, With<HudLives>>,
    icons: Query<Entity, With<LifeIcon>>,
) {
    for icon in &icons {
        commands.entity(icon).despawn();
    }
    for _ in 0..lives.0 {
        commands.spawn((
            LifeIcon,
            ImageNode::new(asset_server.load("sprites/life_icon.png")),
            Node {
                width: Val::Px(LIFE_ICON_SIZE.x),
                height: Val::Px(LIFE_ICON_SIZE.y),
                ..default()
            },
            ChildOf(*container),
        ));
    }
}

fn update_wave_banner(
    wave: Res<Wave>,
    banner: Single<(&mut Text, &mut Visibility), (With<WaveBanner>, Without<WaveBonusText>)>,
    bonus: Single<(&mut Text, &mut Visibility), (With<WaveBonusText>, Without<WaveBanner>)>,
) {
    let (mut banner_text, mut banner_visibility) = banner.into_inner();
    let (mut bonus_text, mut bonus_visibility) = bonus.into_inner();

    if wave.countdown.is_none() {
        *banner_visibility = Visibility::Hidden;
        *bonus_visibility = Visibility::Hidden;
        return;
    }

    banner_text.0 = format!("WAVE {}", wave.number);
    *banner_visibility = Visibility::Inherited;

    // Before wave N we just cleared wave N - 1 (wave 1 has no bonus).
    let cleared = wave.number - 1;
    if cleared > 0 {
        bonus_text.0 = format!("WAVE {cleared} CLEAR   BONUS +{}", wave_bonus(cleared));
        *bonus_visibility = Visibility::Inherited;
    } else {
        *bonus_visibility = Visibility::Hidden;
    }
}

fn spawn_game_over(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    score: Res<Score>,
    high_score: Res<HighScore>,
) {
    // `update_high_score` already ran: a new record means score == high score.
    let new_record = score.0 > 0 && score.0 == high_score.0;
    let font = asset_server.load("fonts/future.ttf");
    let thin = asset_server.load("fonts/future_thin.ttf");
    let (font, thin) = (&font, &thin);

    commands.spawn((
        centered_column(GameState::GameOver),
        children![
            text("GAME OVER", font, 72.0, TEXT_COLOR),
            text(format!("SCORE  {:06}", score.0), font, 36.0, TEXT_COLOR),
            text(
                format!("BEST   {:06}", high_score.0),
                thin,
                36.0,
                TEXT_SECONDARY
            ),
            text(
                if new_record { "NEW RECORD!" } else { "" },
                font,
                32.0,
                TEXT_ACCENT
            ),
            (
                text("Press ENTER to continue", font, 28.0, TEXT_ACCENT),
                Blink
            ),
        ],
    ));
}

/// Uses the real clock, so the text keeps blinking while the game is paused.
fn blink_text(time: Res<Time<Real>>, mut query: Query<&mut TextColor, With<Blink>>) {
    let alpha = 0.6 + 0.4 * (time.elapsed_secs() * 3.0).sin();
    for mut color in &mut query {
        color.0.set_alpha(alpha);
    }
}
