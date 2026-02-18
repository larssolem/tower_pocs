use std::collections::VecDeque;
use crate::engine::types::*;
use crate::engine::path;

pub struct GameEngine {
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
    event_queue: VecDeque<GameEvent>,
    pub enemies_to_spawn: u32,
    pub spawn_timer: f32,
    pub spawn_interval: f32,
    pub wave_delay_timer: f32,
    next_enemy_id: u64,
}

const MAX_TOWER_LEVEL: u32 = 3;

impl GameEngine {
    pub fn new() -> Self {
        let grid_width = 20;
        let grid_height = 15;
        let mut rng = rand::thread_rng();
        let path = path::generate_path(grid_width, grid_height, &mut rng);
        let grid = path::build_grid(grid_width, grid_height, &path);

        Self {
            grid,
            path,
            towers: Vec::new(),
            enemies: Vec::new(),
            projectiles: Vec::new(),
            gold: 150,
            lives: 10,
            wave: 1,
            grid_width,
            grid_height,
            event_queue: VecDeque::new(),
            enemies_to_spawn: 0,
            spawn_timer: 0.0,
            spawn_interval: 0.8,
            wave_delay_timer: 2.0,
            next_enemy_id: 1,
        }
    }

    pub fn push_event(&mut self, event: GameEvent) {
        self.event_queue.push_back(event);
    }

    pub fn tick(&mut self, dt: f32) {
        self.process_events();
        self.check_death();
        self.spawn_enemies(dt);
        self.move_enemies(dt);
        self.tower_targeting(dt);
        self.move_projectiles(dt);
        self.check_wave_complete(dt);
    }

    fn process_events(&mut self) {
        while let Some(event) = self.event_queue.pop_front() {
            match event {
                GameEvent::PlaceTower { x, y, tower_type } => {
                    let tower = Tower::new(Position { x, y }, tower_type);
                    if x < self.grid_width
                        && y < self.grid_height
                        && self.grid[y][x] == TileType::Buildable
                        && self.gold >= tower.cost
                        && !self.towers.iter().any(|t| t.pos == Position { x, y })
                    {
                        self.gold -= tower.cost;
                        self.grid[y][x] = TileType::Blocked;
                        self.towers.push(tower);
                    }
                }
                GameEvent::UpgradeTower { x, y } => {
                    if let Some(tower) = self.towers.iter_mut()
                        .find(|t| t.pos == Position { x, y })
                    {
                        if tower.level < MAX_TOWER_LEVEL && self.gold >= tower.upgrade_cost() {
                            self.gold -= tower.upgrade_cost();
                            tower.upgrade();
                        }
                    }
                }
            }
        }
    }

    fn check_death(&mut self) {
        if self.lives == 0 {
            self.wave = if self.wave > 10 { self.wave - 10 } else { 1 };
            self.lives = 10;
            self.enemies.clear();
            self.projectiles.clear();
            self.enemies_to_spawn = 0;
            self.wave_delay_timer = 2.0;
        }
    }

    fn spawn_enemies(&mut self, dt: f32) {
        if self.enemies_to_spawn == 0 {
            return;
        }
        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 {
            let wave = self.wave;
            self.enemies.push(Enemy {
                id: self.next_enemy_id,
                path_index: 0.0,
                hp: 50.0 + (wave as f32 * 15.0),
                max_hp: 50.0 + (wave as f32 * 15.0),
                speed: 1.5 + (wave as f32 * 0.1),
            });
            self.next_enemy_id += 1;
            self.enemies_to_spawn -= 1;
            self.spawn_timer = self.spawn_interval;
        }
    }

    fn move_enemies(&mut self, dt: f32) {
        let path_len = self.path.len() as f32;
        let mut exited = Vec::new();

        for enemy in &mut self.enemies {
            enemy.path_index += enemy.speed * dt;
            if enemy.path_index >= path_len - 1.0 {
                exited.push(enemy.id);
            }
        }

        for id in &exited {
            self.enemies.retain(|e| e.id != *id);
            if self.lives > 0 {
                self.lives -= 1;
            }
        }
    }

    fn tower_targeting(&mut self, dt: f32) {
        // Phase 1: Update cooldowns
        for tower in &mut self.towers {
            tower.cooldown = (tower.cooldown - dt).max(0.0);
        }

        // Phase 2: Find targets
        struct FireAction {
            tower_idx: usize,
            target_id: u64,
            damage: f32,
            splash_radius: f32,
            tower_x: f32,
            tower_y: f32,
            fire_rate: f32,
        }
        let mut fire_actions: Vec<FireAction> = Vec::new();

        for (i, tower) in self.towers.iter().enumerate() {
            if tower.cooldown > 0.0 {
                continue;
            }
            let tx = tower.pos.x as f32 + 0.5;
            let ty = tower.pos.y as f32 + 0.5;
            let range_sq = tower.range * tower.range;

            let target_id = self.enemies.iter()
                .filter(|e| {
                    let (ex, ey) = Self::enemy_pos_static(&self.path, e);
                    (ex - tx).powi(2) + (ey - ty).powi(2) <= range_sq
                })
                .min_by(|a, b| {
                    let (ax, ay) = Self::enemy_pos_static(&self.path, a);
                    let (bx, by) = Self::enemy_pos_static(&self.path, b);
                    let da = (ax - tx).powi(2) + (ay - ty).powi(2);
                    let db = (bx - tx).powi(2) + (by - ty).powi(2);
                    da.partial_cmp(&db).unwrap()
                })
                .map(|e| e.id);

            if let Some(id) = target_id {
                fire_actions.push(FireAction {
                    tower_idx: i,
                    target_id: id,
                    damage: tower.damage,
                    splash_radius: tower.splash_radius,
                    tower_x: tx,
                    tower_y: ty,
                    fire_rate: tower.fire_rate,
                });
            }
        }

        // Phase 3: Apply fire actions
        for action in fire_actions {
            self.projectiles.push(Projectile {
                x: action.tower_x,
                y: action.tower_y,
                target_id: action.target_id,
                damage: action.damage,
                speed: 8.0,
                splash_radius: action.splash_radius,
            });
            self.towers[action.tower_idx].cooldown = 1.0 / action.fire_rate;
        }
    }

    fn enemy_pos_static(path: &[Position], enemy: &Enemy) -> (f32, f32) {
        let idx = enemy.path_index;
        let i = idx.floor() as usize;
        let frac = idx - idx.floor();

        if i + 1 >= path.len() {
            let p = path.last().unwrap();
            return (p.x as f32 + 0.5, p.y as f32 + 0.5);
        }

        let a = &path[i];
        let b = &path[i + 1];
        let x = a.x as f32 + (b.x as f32 - a.x as f32) * frac + 0.5;
        let y = a.y as f32 + (b.y as f32 - a.y as f32) * frac + 0.5;
        (x, y)
    }

    fn move_projectiles(&mut self, dt: f32) {
        struct Hit {
            target_id: u64,
            damage: f32,
            splash_radius: f32,
            impact_x: f32,
            impact_y: f32,
        }
        let mut hits: Vec<Hit> = Vec::new();
        let mut remove_indices: Vec<usize> = Vec::new();

        let enemies = &self.enemies;
        let path = &self.path;
        for (pi, proj) in self.projectiles.iter_mut().enumerate() {
            let target = enemies.iter().find(|e| e.id == proj.target_id);
            match target {
                Some(enemy) => {
                    let (ex, ey) = Self::enemy_pos_static(path, enemy);
                    let dx = ex - proj.x;
                    let dy = ey - proj.y;
                    let dist = (dx * dx + dy * dy).sqrt();

                    if dist < 0.3 {
                        hits.push(Hit {
                            target_id: proj.target_id,
                            damage: proj.damage,
                            splash_radius: proj.splash_radius,
                            impact_x: ex,
                            impact_y: ey,
                        });
                        remove_indices.push(pi);
                    } else {
                        let speed = proj.speed * dt;
                        proj.x += (dx / dist) * speed;
                        proj.y += (dy / dist) * speed;
                    }
                }
                None => {
                    remove_indices.push(pi);
                }
            }
        }

        // Apply damage (single-target or splash)
        for hit in &hits {
            if hit.splash_radius > 0.0 {
                // Area damage: hurt all enemies within splash radius
                let splash_sq = hit.splash_radius * hit.splash_radius;
                for enemy in &mut self.enemies {
                    let (ex, ey) = Self::enemy_pos_static(&self.path, enemy);
                    let dx = ex - hit.impact_x;
                    let dy = ey - hit.impact_y;
                    if dx * dx + dy * dy <= splash_sq {
                        enemy.hp -= hit.damage;
                        if enemy.hp <= 0.0 {
                            self.gold += (enemy.max_hp * 0.5) as u32;
                        }
                    }
                }
            } else {
                // Single-target damage
                if let Some(enemy) = self.enemies.iter_mut().find(|e| e.id == hit.target_id) {
                    enemy.hp -= hit.damage;
                    if enemy.hp <= 0.0 {
                        self.gold += (enemy.max_hp * 0.5) as u32;
                    }
                }
            }
        }

        // Remove hit projectiles (reverse order)
        for &pi in remove_indices.iter().rev() {
            self.projectiles.swap_remove(pi);
        }

        // Remove dead enemies
        self.enemies.retain(|e| e.hp > 0.0);
    }

    fn check_wave_complete(&mut self, dt: f32) {
        if self.enemies.is_empty() && self.enemies_to_spawn == 0 {
            self.wave_delay_timer -= dt;
            if self.wave_delay_timer <= 0.0 {
                self.start_wave();
            }
        }
    }

    fn start_wave(&mut self) {
        let wave = self.wave;
        self.enemies_to_spawn = 5 + wave * 2;
        self.spawn_timer = 0.0;
        self.spawn_interval = (0.8 - wave as f32 * 0.02).max(0.2);
        self.wave += 1;
        self.wave_delay_timer = 3.0;
    }

    pub fn snapshot(&self) -> GameSnapshot {
        GameSnapshot {
            grid: self.grid.clone(),
            path: self.path.clone(),
            towers: self.towers.clone(),
            enemies: self.enemies.clone(),
            projectiles: self.projectiles.clone(),
            gold: self.gold,
            lives: self.lives,
            wave: self.wave,
            grid_width: self.grid_width,
            grid_height: self.grid_height,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_engine_has_valid_state() {
        let engine = GameEngine::new();
        assert!(engine.gold >= 100);
        assert!(engine.lives > 0);
        assert_eq!(engine.wave, 1);
        assert!(engine.path.len() > 10);
        assert!(engine.enemies.is_empty());
        assert!(engine.towers.is_empty());
    }

    #[test]
    fn place_tower_on_buildable_tile() {
        let mut engine = GameEngine::new();
        let buildable = find_buildable_tile(&engine);
        engine.push_event(GameEvent::PlaceTower {
            x: buildable.x, y: buildable.y, tower_type: TowerType::Gatling,
        });
        engine.tick(0.0);
        assert_eq!(engine.towers.len(), 1);
        assert_eq!(engine.towers[0].tower_type, TowerType::Gatling);
        assert!(engine.gold < 150);
    }

    #[test]
    fn place_different_tower_types() {
        let mut engine = GameEngine::new();
        engine.gold = 500;
        let tiles = find_n_buildable_tiles(&engine, 3);

        engine.push_event(GameEvent::PlaceTower {
            x: tiles[0].x, y: tiles[0].y, tower_type: TowerType::Gatling,
        });
        engine.push_event(GameEvent::PlaceTower {
            x: tiles[1].x, y: tiles[1].y, tower_type: TowerType::Sniper,
        });
        engine.push_event(GameEvent::PlaceTower {
            x: tiles[2].x, y: tiles[2].y, tower_type: TowerType::Cannon,
        });
        engine.tick(0.0);

        assert_eq!(engine.towers.len(), 3);
        assert_eq!(engine.towers[0].tower_type, TowerType::Gatling);
        assert_eq!(engine.towers[1].tower_type, TowerType::Sniper);
        assert_eq!(engine.towers[2].tower_type, TowerType::Cannon);
        assert!(engine.towers[2].splash_radius > 0.0);
    }

    #[test]
    fn upgrade_tower() {
        let mut engine = GameEngine::new();
        engine.gold = 500;
        let tile = find_buildable_tile(&engine);
        engine.push_event(GameEvent::PlaceTower {
            x: tile.x, y: tile.y, tower_type: TowerType::Gatling,
        });
        engine.tick(0.0);
        let dmg_before = engine.towers[0].damage;

        engine.push_event(GameEvent::UpgradeTower { x: tile.x, y: tile.y });
        engine.tick(0.0);
        assert_eq!(engine.towers[0].level, 2);
        assert!(engine.towers[0].damage > dmg_before);
    }

    #[test]
    fn cannot_upgrade_past_max_level() {
        let mut engine = GameEngine::new();
        engine.gold = 5000;
        let tile = find_buildable_tile(&engine);
        engine.push_event(GameEvent::PlaceTower {
            x: tile.x, y: tile.y, tower_type: TowerType::Gatling,
        });
        engine.tick(0.0);

        // Upgrade to max
        for _ in 0..10 {
            engine.push_event(GameEvent::UpgradeTower { x: tile.x, y: tile.y });
            engine.tick(0.0);
        }
        assert_eq!(engine.towers[0].level, MAX_TOWER_LEVEL);
    }

    #[test]
    fn cannot_upgrade_without_gold() {
        let mut engine = GameEngine::new();
        let tile = find_buildable_tile(&engine);
        engine.push_event(GameEvent::PlaceTower {
            x: tile.x, y: tile.y, tower_type: TowerType::Gatling,
        });
        engine.tick(0.0);
        engine.gold = 0;

        engine.push_event(GameEvent::UpgradeTower { x: tile.x, y: tile.y });
        engine.tick(0.0);
        assert_eq!(engine.towers[0].level, 1);
    }

    #[test]
    fn cannon_splash_hits_multiple_enemies() {
        let mut engine = GameEngine::new();
        engine.gold = 500;
        // Place a cannon near path
        let tile = find_buildable_tile(&engine);
        let cannon = Tower::new(Position { x: tile.x, y: tile.y }, TowerType::Cannon);
        engine.towers.push(cannon);
        engine.grid[tile.y][tile.x] = TileType::Blocked;

        // Place two enemies close together on the path
        let pi = 3.0_f32;
        engine.enemies.push(Enemy {
            id: 1, path_index: pi, hp: 100.0, max_hp: 100.0, speed: 0.0,
        });
        engine.enemies.push(Enemy {
            id: 2, path_index: pi + 0.5, hp: 100.0, max_hp: 100.0, speed: 0.0,
        });

        // Create a splash projectile that hits at enemy 1's position
        let (ex, ey) = GameEngine::enemy_pos_static(&engine.path, &engine.enemies[0]);
        engine.projectiles.push(Projectile {
            x: ex, y: ey + 0.1,
            target_id: 1,
            damage: 20.0,
            speed: 100.0,
            splash_radius: 1.5,
        });

        engine.tick(0.1);

        // Both enemies should have taken damage
        let hp1 = engine.enemies.iter().find(|e| e.id == 1).map(|e| e.hp).unwrap_or(0.0);
        let hp2 = engine.enemies.iter().find(|e| e.id == 2).map(|e| e.hp).unwrap_or(0.0);
        assert!(hp1 < 100.0, "enemy 1 should have taken damage");
        assert!(hp2 < 100.0, "enemy 2 should have taken splash damage");
    }

    #[test]
    fn cannot_place_tower_on_path() {
        let mut engine = GameEngine::new();
        let path_pos = engine.path[5];
        engine.push_event(GameEvent::PlaceTower {
            x: path_pos.x, y: path_pos.y, tower_type: TowerType::Gatling,
        });
        engine.tick(0.0);
        assert_eq!(engine.towers.len(), 0);
    }

    #[test]
    fn cannot_place_tower_without_gold() {
        let mut engine = GameEngine::new();
        engine.gold = 0;
        let buildable = find_buildable_tile(&engine);
        engine.push_event(GameEvent::PlaceTower {
            x: buildable.x, y: buildable.y, tower_type: TowerType::Gatling,
        });
        engine.tick(0.0);
        assert_eq!(engine.towers.len(), 0);
    }

    #[test]
    fn enemies_move_along_path() {
        let mut engine = GameEngine::new();
        engine.enemies.push(Enemy {
            id: 1, path_index: 0.0, hp: 100.0, max_hp: 100.0, speed: 2.0,
        });
        engine.tick(0.5);
        assert!(engine.enemies[0].path_index > 0.0);
    }

    #[test]
    fn enemy_reaching_exit_costs_life() {
        let mut engine = GameEngine::new();
        let path_end = (engine.path.len() - 1) as f32;
        engine.enemies.push(Enemy {
            id: 1, path_index: path_end - 0.1, hp: 100.0, max_hp: 100.0, speed: 10.0,
        });
        let lives_before = engine.lives;
        engine.tick(1.0);
        assert_eq!(engine.lives, lives_before - 1);
        assert!(engine.enemies.is_empty());
    }

    #[test]
    fn enemies_spawn_during_wave() {
        let mut engine = GameEngine::new();
        engine.enemies_to_spawn = 5;
        engine.spawn_timer = 0.0;
        engine.wave_delay_timer = 0.0;
        for _ in 0..10 {
            engine.tick(0.1);
        }
        assert!(!engine.enemies.is_empty());
    }

    #[test]
    fn death_rewinds_ten_waves() {
        let mut engine = GameEngine::new();
        engine.wave = 25;
        engine.lives = 0;
        engine.tick(0.1);
        assert_eq!(engine.wave, 15);
        assert_eq!(engine.lives, 10);
    }

    #[test]
    fn death_at_low_wave_rewinds_to_one() {
        let mut engine = GameEngine::new();
        engine.wave = 5;
        engine.lives = 0;
        engine.tick(0.1);
        assert_eq!(engine.wave, 1);
        assert_eq!(engine.lives, 10);
    }

    #[test]
    fn killing_enemy_awards_gold() {
        let mut engine = GameEngine::new();
        let gold_before = engine.gold;
        engine.enemies.push(Enemy {
            id: 1, path_index: 2.0, hp: 1.0, max_hp: 50.0, speed: 0.0,
        });
        let target_pos = engine.path[2];
        engine.projectiles.push(Projectile {
            x: target_pos.x as f32 + 0.5,
            y: target_pos.y as f32 + 0.3,
            target_id: 1,
            damage: 100.0,
            speed: 100.0,
            splash_radius: 0.0,
        });
        engine.tick(0.1);
        assert!(engine.enemies.is_empty());
        assert!(engine.gold > gold_before);
    }

    #[test]
    fn snapshot_reflects_state() {
        let engine = GameEngine::new();
        let snap = engine.snapshot();
        assert_eq!(snap.gold, engine.gold);
        assert_eq!(snap.wave, engine.wave);
        assert_eq!(snap.lives, engine.lives);
    }

    fn find_buildable_tile(engine: &GameEngine) -> Position {
        for y in 0..engine.grid_height {
            for x in 0..engine.grid_width {
                if engine.grid[y][x] == TileType::Buildable {
                    return Position { x, y };
                }
            }
        }
        panic!("no buildable tile found");
    }

    fn find_n_buildable_tiles(engine: &GameEngine, n: usize) -> Vec<Position> {
        let mut tiles = Vec::new();
        for y in 0..engine.grid_height {
            for x in 0..engine.grid_width {
                if engine.grid[y][x] == TileType::Buildable {
                    tiles.push(Position { x, y });
                    if tiles.len() == n { return tiles; }
                }
            }
        }
        tiles
    }
}
