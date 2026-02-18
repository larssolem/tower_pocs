use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TileType {
    Path,
    Buildable,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TowerType {
    /// Fast-firing, short range, moderate damage
    Gatling,
    /// Long range, high damage, slow fire rate
    Sniper,
    /// Area damage (splash), medium range
    Cannon,
}

impl TowerType {
    pub fn base_stats(self) -> TowerBaseStats {
        match self {
            TowerType::Gatling => TowerBaseStats {
                range: 3.0,
                damage: 8.0,
                fire_rate: 2.0,
                cost: 50,
                splash_radius: 0.0,
            },
            TowerType::Sniper => TowerBaseStats {
                range: 6.0,
                damage: 25.0,
                fire_rate: 0.5,
                cost: 75,
                splash_radius: 0.0,
            },
            TowerType::Cannon => TowerBaseStats {
                range: 3.5,
                damage: 15.0,
                fire_rate: 0.8,
                cost: 80,
                splash_radius: 1.5,
            },
        }
    }
}

pub struct TowerBaseStats {
    pub range: f32,
    pub damage: f32,
    pub fire_rate: f32,
    pub cost: u32,
    pub splash_radius: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tower {
    pub pos: Position,
    pub tower_type: TowerType,
    pub level: u32,
    pub range: f32,
    pub damage: f32,
    pub fire_rate: f32,
    pub splash_radius: f32,
    #[serde(skip)]
    pub cooldown: f32,
    pub cost: u32,
}

impl Tower {
    pub fn new(pos: Position, tower_type: TowerType) -> Self {
        let stats = tower_type.base_stats();
        Self {
            pos,
            tower_type,
            level: 1,
            range: stats.range,
            damage: stats.damage,
            fire_rate: stats.fire_rate,
            splash_radius: stats.splash_radius,
            cooldown: 0.0,
            cost: stats.cost,
        }
    }

    pub fn upgrade_cost(&self) -> u32 {
        self.cost * self.level
    }

    pub fn upgrade(&mut self) {
        self.level += 1;
        let mult = self.level as f32;
        let base = self.tower_type.base_stats();
        self.damage = base.damage * (1.0 + 0.5 * (mult - 1.0));
        self.range = base.range * (1.0 + 0.1 * (mult - 1.0));
        self.fire_rate = base.fire_rate * (1.0 + 0.2 * (mult - 1.0));
        if base.splash_radius > 0.0 {
            self.splash_radius = base.splash_radius * (1.0 + 0.15 * (mult - 1.0));
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Enemy {
    pub id: u64,
    pub path_index: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Projectile {
    pub x: f32,
    pub y: f32,
    pub target_id: u64,
    pub damage: f32,
    pub speed: f32,
    pub splash_radius: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GameEvent {
    PlaceTower { x: usize, y: usize, tower_type: TowerType },
    UpgradeTower { x: usize, y: usize },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSnapshot {
    pub grid: Vec<Vec<TileType>>,
    pub path: Vec<Position>,
    pub towers: Vec<Tower>,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub gold: u32,
    pub lives: u32,
    pub wave: u32,
    pub grid_width: usize,
    pub grid_height: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tower_defaults() {
        let t = Tower::new(Position { x: 3, y: 4 }, TowerType::Gatling);
        assert_eq!(t.pos, Position { x: 3, y: 4 });
        assert_eq!(t.cost, 50);
        assert_eq!(t.level, 1);
        assert!(t.range > 0.0);
    }

    #[test]
    fn tower_upgrade_increases_stats() {
        let mut t = Tower::new(Position { x: 0, y: 0 }, TowerType::Sniper);
        let dmg_before = t.damage;
        let range_before = t.range;
        t.upgrade();
        assert_eq!(t.level, 2);
        assert!(t.damage > dmg_before);
        assert!(t.range > range_before);
    }

    #[test]
    fn cannon_has_splash() {
        let t = Tower::new(Position { x: 0, y: 0 }, TowerType::Cannon);
        assert!(t.splash_radius > 0.0);
    }

    #[test]
    fn sniper_has_no_splash() {
        let t = Tower::new(Position { x: 0, y: 0 }, TowerType::Sniper);
        assert_eq!(t.splash_radius, 0.0);
    }

    #[test]
    fn json_uses_camel_case_and_uppercase_enums() {
        let json = serde_json::to_string(&TowerType::Gatling).unwrap();
        assert_eq!(json, "\"GATLING\"");

        let json = serde_json::to_string(&TileType::Path).unwrap();
        assert_eq!(json, "\"PATH\"");

        let t = Tower::new(Position { x: 1, y: 2 }, TowerType::Cannon);
        let json = serde_json::to_string(&t).unwrap();
        assert!(json.contains("\"towerType\""), "expected camelCase key towerType, got: {}", json);
        assert!(json.contains("\"splashRadius\""), "expected camelCase key splashRadius, got: {}", json);
        assert!(json.contains("\"fireRate\""), "expected camelCase key fireRate, got: {}", json);

        let e = Enemy { id: 1, path_index: 0.5, hp: 100.0, max_hp: 100.0, speed: 1.5 };
        let json = serde_json::to_string(&e).unwrap();
        assert!(json.contains("\"pathIndex\""), "expected camelCase key pathIndex, got: {}", json);
        assert!(json.contains("\"maxHp\""), "expected camelCase key maxHp, got: {}", json);
    }
}
