mod engine;
mod game_engine_ext;

#[cfg(feature = "http-server")]
mod http_server;

use godot::prelude::*;

struct TowerDefenceExtension;

#[gdextension]
unsafe impl ExtensionLibrary for TowerDefenceExtension {}
