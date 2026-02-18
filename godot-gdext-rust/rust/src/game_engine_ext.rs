use godot::prelude::*;
use godot::classes::INode;

use crate::engine::game::GameEngine;
use crate::engine::types::*;

#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct GameEngineExt {
    base: Base<Node>,
    #[var]
    initialized: bool,
    engine: Option<GameEngine>,
}

#[godot_api]
impl INode for GameEngineExt {
    fn ready(&mut self) {
        let engine = GameEngine::new();
        self.engine = Some(engine);
        self.initialized = true;
        godot_print!("GameEngineExt: engine initialized");
    }
}

#[godot_api]
impl GameEngineExt {
    #[func]
    fn tick(&mut self, delta: f64) {
        if let Some(engine) = &mut self.engine {
            engine.tick(delta as f32);
        }
    }

    #[func]
    fn place_tower(&mut self, x: i32, y: i32, tower_type: GString) -> bool {
        let Some(engine) = &mut self.engine else { return false };
        let tt = match tower_type.to_string().as_str() {
            "GATLING" => TowerType::Gatling,
            "SNIPER" => TowerType::Sniper,
            "CANNON" => TowerType::Cannon,
            _ => return false,
        };
        engine.push_event(GameEvent::PlaceTower {
            x: x as usize,
            y: y as usize,
            tower_type: tt,
        });
        true
    }

    #[func]
    fn upgrade_tower(&mut self, x: i32, y: i32) -> bool {
        let Some(engine) = &mut self.engine else { return false };
        engine.push_event(GameEvent::UpgradeTower {
            x: x as usize,
            y: y as usize,
        });
        true
    }

    #[func]
    fn get_state(&self) -> GString {
        let Some(engine) = &self.engine else {
            return GString::from("{}");
        };
        let snapshot = engine.snapshot();
        match serde_json::to_string(&snapshot) {
            Ok(json) => GString::from(&json),
            Err(_) => GString::from("{}"),
        }
    }

    #[func]
    fn get_gold(&self) -> i32 {
        self.engine.as_ref().map_or(0, |e| e.gold as i32)
    }

    #[func]
    fn get_lives(&self) -> i32 {
        self.engine.as_ref().map_or(0, |e| e.lives as i32)
    }

    #[func]
    fn get_wave(&self) -> i32 {
        self.engine.as_ref().map_or(0, |e| e.wave as i32)
    }
}
