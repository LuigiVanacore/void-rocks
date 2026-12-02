//! Observers and events, outside the game.
//!
//! Two rocks get hit once per frame. Global observers log when a rock
//! appears and disappears; an entity observer on each rock handles the hits.
//! The app exits when no rock is left.
//!
//! Run with: `cargo run --example observers`

use bevy::log::LogPlugin;
use bevy::prelude::*;

#[derive(Component)]
struct Rock {
    health: u32,
}

/// An event aimed at one entity.
#[derive(EntityEvent)]
struct Hit {
    entity: Entity,
    damage: u32,
}

fn main() {
    App::new()
        .add_plugins((MinimalPlugins, LogPlugin::default()))
        .add_observer(|add: On<Add<Rock>>| info!("Rock {} appeared", add.entity))
        .add_observer(|remove: On<Remove<Rock>>| info!("Rock {} is gone", remove.entity))
        .add_systems(Startup, spawn_rocks)
        .add_systems(Update, shoot)
        .run();
}

fn spawn_rocks(mut commands: Commands) {
    for health in [1, 3] {
        commands.spawn(Rock { health }).observe(on_hit);
    }
}

/// Hits every rock once per frame, and quits when no rock is left.
fn shoot(
    mut commands: Commands,
    rocks: Query<Entity, With<Rock>>,
    mut exit: MessageWriter<AppExit>,
) {
    if rocks.is_empty() {
        exit.write(AppExit::Success);
        return;
    }
    for entity in &rocks {
        commands.trigger(Hit { entity, damage: 1 });
    }
}

fn on_hit(hit: On<Hit>, mut rocks: Query<&mut Rock>, mut commands: Commands) {
    let mut rock = rocks.get_mut(hit.entity).unwrap();
    rock.health = rock.health.saturating_sub(hit.damage);
    info!("Rock {} hit, health {}", hit.entity, rock.health);
    if rock.health == 0 {
        commands.entity(hit.entity).despawn();
    }
}
