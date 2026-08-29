//! The smallest ECS world: three entities, two components, two systems, no window.
//!
//!     cargo run --features dev --example tiny_world

use bevy::prelude::*;

/// Where an entity is, on a line.
#[derive(Component)]
struct Position(i32);

/// How far it moves in one frame.
#[derive(Component)]
struct Speed(i32);

fn main() {
    let mut app = App::new();
    app.add_systems(Startup, setup);
    app.add_systems(Update, (move_things, print_things).chain());

    // No window and no runner: we run three frames by hand.
    for frame in 1..=3 {
        println!("frame {frame}");
        app.update();
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((Name::new("ship"), Position(0), Speed(2)));
    commands.spawn((Name::new("rock"), Position(10), Speed(-1)));
    // No Speed: nothing will move it.
    commands.spawn((Name::new("station"), Position(5)));
}

fn move_things(mut query: Query<(&mut Position, &Speed)>) {
    for (mut position, speed) in &mut query {
        position.0 += speed.0;
    }
}

fn print_things(query: Query<(&Name, &Position)>) {
    for (name, position) in &query {
        println!("  {name}: {}", position.0);
    }
}
