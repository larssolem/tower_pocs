mod engine;
mod server;
mod ui;

use std::sync::{Arc, Mutex};

use bevy::prelude::*;

use crate::engine::game::GameEngine;
use crate::ui::*;

fn main() {
    let engine = GameEngine::new();
    let snapshot = engine.snapshot();
    let shared = Arc::new(Mutex::new(engine));

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Tower Defence - Rust + Bevy".to_string(),
                resolution: bevy::window::WindowResolution::new(720.0, 570.0),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.15, 0.15, 0.15)))
        .insert_resource(GameEngineRes(shared))
        .insert_resource(SnapshotRes(snapshot))
        .insert_resource(SelectedTower::default())
        .add_systems(
            Startup,
            (
                setup_camera,
                setup_shared_assets,
                spawn_grid_tiles,
                spawn_hud,
                spawn_http_server,
            ),
        )
        .add_systems(
            Update,
            (
                tick_engine,
                handle_keyboard_input,
                handle_mouse_input,
                update_grid_tiles,
                update_dynamic_entities,
                update_hud,
            )
                .chain(),
        )
        .run();
}
