//! # PUBG Lite - Monster Mode
//! 
//! Single player PVE tactical shooter game

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

mod game;

use game::GamePlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "PUBG Lite - Monster Mode".to_string(),
                resolution: (1280.0, 720.0).into(),
                present_mode: bevy::window::PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(RapierPhysicsPlugin::<NoUserData>::default())
        .add_plugins(GamePlugin)
        .run();
}