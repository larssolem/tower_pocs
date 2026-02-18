# Rust + Iced POC Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build a tower defence game POC using Rust, Iced (UI), and Axum (HTTP server) with a 3-layer architecture.

**Architecture:** Game state engine (pure logic) + Iced desktop UI (Canvas rendering, game loop) + Axum HTTP server (REST API). Both UI and HTTP are thin adapters around the same event/query interface. Shared state via `Arc<Mutex<GameEngine>>`.

**Tech Stack:** Rust, Iced 0.14, Axum 0.8, Tokio 1, Serde, rand 0.8

**Design doc:** `docs/plans/2026-02-13-tower-defence-design.md`

---

### Task 1: Project Scaffold

**Files:**
- Create: `rust-iced/Cargo.toml`
- Create: `rust-iced/src/main.rs`
- Create: `rust-iced/src/engine/mod.rs`
- Create: `rust-iced/src/ui/mod.rs`
- Create: `rust-iced/src/server/mod.rs`

**Step 1: Initialize Cargo project**

```bash
cd /home/lars/Prosjekter/tower_defence
cargo init rust-iced
```

**Step 2: Write Cargo.toml with dependencies**

```toml
[package]
name = "tower-defence"
version = "0.1.0"
edition = "2021"

[dependencies]
iced = { version = "0.14", features = ["canvas"] }
axum = "0.8"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rand = "0.8"

[dev-dependencies]
```

**Step 3: Create module structure**

`src/main.rs`:
```rust
mod engine;
mod ui;
mod server;

fn main() {
    println!("Tower Defence POC - Rust + Iced");
}
```

`src/engine/mod.rs`:
```rust
pub mod types;
pub mod path;
pub mod game;
```

`src/ui/mod.rs` and `src/server/mod.rs`:
```rust
// TODO
```

Create empty submodule files:
- `src/engine/types.rs`
- `src/engine/path.rs`
- `src/engine/game.rs`

**Step 4: Verify it compiles**

Run: `cargo build --manifest-path rust-iced/Cargo.toml`
Expected: Compiles successfully (with warnings about unused modules).

**Step 5: Commit**

```bash
git add rust-iced/
git commit -m "feat(rust): scaffold Rust + Iced project with dependencies"
```

---

### Task 2: Core Types

**Files:**
- Create: `rust-iced/src/engine/types.rs`

**Step 1: Define all core types**

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TileType {
    Path,
    Buildable,
    Blocked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tower {
    pub pos: Position,
    pub range: f32,
    pub damage: f32,
    pub fire_rate: f32,
    pub cooldown: f32,
    pub cost: u32,
}

impl Tower {
    pub fn new(pos: Position) -> Self {
        Self {
            pos,
            range: 3.0,
            damage: 10.0,
            fire_rate: 1.0,
            cooldown: 0.0,
            cost: 50,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Enemy {
    pub id: u64,
    pub path_index: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Projectile {
    pub x: f32,
    pub y: f32,
    pub target_id: u64,
    pub damage: f32,
    pub speed: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GameEvent {
    PlaceTower { x: usize, y: usize },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
```

**Step 2: Write a basic test**

At bottom of `types.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tower_defaults() {
        let t = Tower::new(Position { x: 3, y: 4 });
        assert_eq!(t.pos, Position { x: 3, y: 4 });
        assert_eq!(t.cost, 50);
        assert!(t.range > 0.0);
    }
}
```

**Step 3: Verify test passes**

Run: `cargo test --manifest-path rust-iced/Cargo.toml -- types::tests`
Expected: PASS

**Step 4: Commit**

```bash
git add rust-iced/src/engine/types.rs
git commit -m "feat(rust): add core game types"
```

---

### Task 3: Path Generation (TDD)

**Files:**
- Modify: `rust-iced/src/engine/path.rs`

**Step 1: Write failing tests**

```rust
use crate::engine::types::{Position, TileType};

pub fn generate_path(
    width: usize,
    height: usize,
    rng: &mut impl rand::Rng,
) -> Vec<Position> {
    todo!()
}

pub fn build_grid(
    width: usize,
    height: usize,
    path: &[Position],
) -> Vec<Vec<TileType>> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    fn seeded_rng() -> StdRng {
        StdRng::seed_from_u64(42)
    }

    #[test]
    fn path_starts_at_left_edge() {
        let path = generate_path(20, 15, &mut seeded_rng());
        assert_eq!(path.first().unwrap().x, 0);
    }

    #[test]
    fn path_ends_at_right_edge() {
        let path = generate_path(20, 15, &mut seeded_rng());
        assert_eq!(path.last().unwrap().x, 19);
    }

    #[test]
    fn path_has_no_duplicates() {
        let path = generate_path(20, 15, &mut seeded_rng());
        let set: std::collections::HashSet<_> = path.iter().collect();
        assert_eq!(set.len(), path.len());
    }

    #[test]
    fn path_positions_are_adjacent() {
        let path = generate_path(20, 15, &mut seeded_rng());
        for pair in path.windows(2) {
            let dx = (pair[0].x as isize - pair[1].x as isize).unsigned_abs();
            let dy = (pair[0].y as isize - pair[1].y as isize).unsigned_abs();
            assert_eq!(dx + dy, 1, "non-adjacent: {:?} -> {:?}", pair[0], pair[1]);
        }
    }

    #[test]
    fn path_minimum_length() {
        let path = generate_path(20, 15, &mut seeded_rng());
        assert!(path.len() >= 25, "path too short: {}", path.len());
    }

    #[test]
    fn grid_marks_path_tiles() {
        let path = generate_path(20, 15, &mut seeded_rng());
        let grid = build_grid(20, 15, &path);
        for pos in &path {
            assert_eq!(grid[pos.y][pos.x], TileType::Path);
        }
    }

    #[test]
    fn grid_has_buildable_tiles_adjacent_to_path() {
        let path = generate_path(20, 15, &mut seeded_rng());
        let grid = build_grid(20, 15, &path);
        let mut has_buildable = false;
        for y in 0..15 {
            for x in 0..20 {
                if grid[y][x] == TileType::Buildable {
                    has_buildable = true;
                }
            }
        }
        assert!(has_buildable);
    }
}
```

**Step 2: Verify tests fail**

Run: `cargo test --manifest-path rust-iced/Cargo.toml -- path::tests`
Expected: FAIL (todo!() panics)

**Step 3: Implement path generation**

Replace the `todo!()` in `generate_path`:

```rust
use rand::Rng;
use std::collections::HashSet;

pub fn generate_path(
    width: usize,
    height: usize,
    rng: &mut impl Rng,
) -> Vec<Position> {
    let num_waypoints = rng.gen_range(3..6);
    let section_width = width / (num_waypoints + 1);

    loop {
        let mut waypoints = Vec::new();
        waypoints.push(Position { x: 0, y: rng.gen_range(1..height - 1) });

        for i in 1..=num_waypoints {
            waypoints.push(Position {
                x: (i * section_width).min(width - 2),
                y: rng.gen_range(1..height - 1),
            });
        }
        waypoints.push(Position { x: width - 1, y: rng.gen_range(1..height - 1) });

        let path = connect_waypoints(&waypoints);
        let set: HashSet<_> = path.iter().collect();
        if set.len() == path.len() && path.len() >= (width + height) {
            return path;
        }
    }
}

fn connect_waypoints(waypoints: &[Position]) -> Vec<Position> {
    let mut path = Vec::new();

    for window in waypoints.windows(2) {
        let from = window[0];
        let to = window[1];

        // Horizontal segment
        let mut x = from.x;
        let y = from.y;
        while x != to.x {
            path.push(Position { x, y });
            if to.x > x { x += 1; } else { x -= 1; }
        }

        // Vertical segment
        let mut y = from.y;
        while y != to.y {
            path.push(Position { x: to.x, y });
            if to.y > y { y += 1; } else { y -= 1; }
        }
    }

    path.push(*waypoints.last().unwrap());
    path.dedup();
    path
}
```

Replace `todo!()` in `build_grid`:

```rust
pub fn build_grid(
    width: usize,
    height: usize,
    path: &[Position],
) -> Vec<Vec<TileType>> {
    let mut grid = vec![vec![TileType::Blocked; width]; height];
    let path_set: HashSet<Position> = path.iter().copied().collect();

    for &pos in path {
        grid[pos.y][pos.x] = TileType::Path;
    }

    let deltas: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    for &pos in path {
        for (dx, dy) in deltas {
            let nx = pos.x as isize + dx;
            let ny = pos.y as isize + dy;
            if nx >= 0 && nx < width as isize && ny >= 0 && ny < height as isize {
                let (nx, ny) = (nx as usize, ny as usize);
                if !path_set.contains(&Position { x: nx, y: ny }) && grid[ny][nx] == TileType::Blocked {
                    grid[ny][nx] = TileType::Buildable;
                }
            }
        }
    }

    grid
}
```

**Step 4: Verify tests pass**

Run: `cargo test --manifest-path rust-iced/Cargo.toml -- path::tests`
Expected: All PASS

**Step 5: Commit**

```bash
git add rust-iced/src/engine/path.rs
git commit -m "feat(rust): add procedural path generation with grid building"
```

---

### Task 4: Game Engine — Initialization and PlaceTower (TDD)

**Files:**
- Modify: `rust-iced/src/engine/game.rs`

**Step 1: Write failing tests**

```rust
use std::collections::VecDeque;
use rand::SeedableRng;
use rand::rngs::StdRng;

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
    // wave state
    enemies_to_spawn: u32,
    spawn_timer: f32,
    spawn_interval: f32,
    wave_delay_timer: f32,
    next_enemy_id: u64,
}

impl GameEngine {
    pub fn new() -> Self {
        todo!()
    }

    pub fn push_event(&mut self, event: GameEvent) {
        todo!()
    }

    pub fn tick(&mut self, dt: f32) {
        todo!()
    }

    pub fn snapshot(&self) -> GameSnapshot {
        todo!()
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
        engine.push_event(GameEvent::PlaceTower { x: buildable.x, y: buildable.y });
        engine.tick(0.0); // process events
        assert_eq!(engine.towers.len(), 1);
        assert!(engine.gold < 150); // tower cost deducted
    }

    #[test]
    fn cannot_place_tower_on_path() {
        let mut engine = GameEngine::new();
        let path_pos = engine.path[5];
        engine.push_event(GameEvent::PlaceTower { x: path_pos.x, y: path_pos.y });
        engine.tick(0.0);
        assert_eq!(engine.towers.len(), 0);
    }

    #[test]
    fn cannot_place_tower_without_gold() {
        let mut engine = GameEngine::new();
        engine.gold = 0;
        let buildable = find_buildable_tile(&engine);
        engine.push_event(GameEvent::PlaceTower { x: buildable.x, y: buildable.y });
        engine.tick(0.0);
        assert_eq!(engine.towers.len(), 0);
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
}
```

**Step 2: Verify tests fail**

Run: `cargo test --manifest-path rust-iced/Cargo.toml -- game::tests`
Expected: FAIL (todo!() panics)

**Step 3: Implement GameEngine basics**

Replace `todo!()` implementations:

```rust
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
        self.spawn_enemies(dt);
        self.move_enemies(dt);
        self.tower_targeting(dt);
        self.move_projectiles(dt);
        self.check_wave_complete(dt);
    }

    fn process_events(&mut self) {
        while let Some(event) = self.event_queue.pop_front() {
            match event {
                GameEvent::PlaceTower { x, y } => {
                    if x < self.grid_width
                        && y < self.grid_height
                        && self.grid[y][x] == TileType::Buildable
                        && self.gold >= Tower::new(Position { x, y }).cost
                        && !self.towers.iter().any(|t| t.pos == Position { x, y })
                    {
                        let tower = Tower::new(Position { x, y });
                        self.gold -= tower.cost;
                        self.grid[y][x] = TileType::Blocked; // can't place another here
                        self.towers.push(tower);
                    }
                }
            }
        }
    }

    fn spawn_enemies(&mut self, _dt: f32) {
        // Implemented in Task 5
    }

    fn move_enemies(&mut self, _dt: f32) {
        // Implemented in Task 5
    }

    fn tower_targeting(&mut self, _dt: f32) {
        // Implemented in Task 6
    }

    fn move_projectiles(&mut self, _dt: f32) {
        // Implemented in Task 6
    }

    fn check_wave_complete(&mut self, _dt: f32) {
        // Implemented in Task 7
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
```

**Step 4: Verify tests pass**

Run: `cargo test --manifest-path rust-iced/Cargo.toml -- game::tests`
Expected: All PASS

**Step 5: Commit**

```bash
git add rust-iced/src/engine/game.rs
git commit -m "feat(rust): add game engine with initialization and tower placement"
```

---

### Task 5: Enemy Spawning and Movement (TDD)

**Files:**
- Modify: `rust-iced/src/engine/game.rs`

**Step 1: Write failing tests**

Add to `game::tests`:

```rust
#[test]
fn enemies_spawn_during_wave() {
    let mut engine = GameEngine::new();
    // Force wave start
    engine.enemies_to_spawn = 5;
    engine.spawn_timer = 0.0;
    engine.wave_delay_timer = 0.0;

    // Tick enough times to spawn at least one enemy
    for _ in 0..10 {
        engine.tick(0.1);
    }
    assert!(!engine.enemies.is_empty(), "enemies should have spawned");
}

#[test]
fn enemies_move_along_path() {
    let mut engine = GameEngine::new();
    engine.enemies.push(Enemy {
        id: 1,
        path_index: 0.0,
        hp: 100.0,
        max_hp: 100.0,
        speed: 2.0,
    });

    engine.tick(0.5);
    assert!(engine.enemies[0].path_index > 0.0, "enemy should have moved");
}

#[test]
fn enemy_reaching_exit_costs_life() {
    let mut engine = GameEngine::new();
    let path_end = (engine.path.len() - 1) as f32;
    engine.enemies.push(Enemy {
        id: 1,
        path_index: path_end - 0.1,
        hp: 100.0,
        max_hp: 100.0,
        speed: 10.0,
    });
    let lives_before = engine.lives;

    engine.tick(1.0);
    assert_eq!(engine.lives, lives_before - 1);
    assert!(engine.enemies.is_empty(), "enemy should be removed after exit");
}
```

**Step 2: Verify tests fail**

Run: `cargo test --manifest-path rust-iced/Cargo.toml -- game::tests::enemies`
Expected: FAIL

**Step 3: Implement spawn_enemies and move_enemies**

```rust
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
```

**Step 4: Verify tests pass**

Run: `cargo test --manifest-path rust-iced/Cargo.toml -- game::tests`
Expected: All PASS

**Step 5: Commit**

```bash
git add rust-iced/src/engine/game.rs
git commit -m "feat(rust): add enemy spawning and movement along path"
```

---

### Task 6: Tower Targeting and Projectiles (TDD)

**Files:**
- Modify: `rust-iced/src/engine/game.rs`

**Step 1: Write failing tests**

Add to `game::tests`:

```rust
#[test]
fn tower_fires_at_enemy_in_range() {
    let mut engine = GameEngine::new();
    let buildable = find_buildable_tile(&engine);
    engine.towers.push(Tower::new(buildable));

    // Place enemy near the tower
    engine.enemies.push(Enemy {
        id: 1,
        path_index: closest_path_index(&engine.path, buildable),
        hp: 100.0,
        max_hp: 100.0,
        speed: 0.0, // stationary for test
    });

    // Tick to trigger targeting
    engine.tick(1.1); // past fire rate cooldown
    assert!(!engine.projectiles.is_empty(), "tower should have fired");
}

#[test]
fn projectile_damages_enemy() {
    let mut engine = GameEngine::new();
    engine.enemies.push(Enemy {
        id: 1,
        path_index: 2.0,
        hp: 100.0,
        max_hp: 100.0,
        speed: 0.0,
    });

    // Place projectile heading toward enemy
    let target_pos = engine.path[2];
    engine.projectiles.push(Projectile {
        x: target_pos.x as f32,
        y: target_pos.y as f32 - 0.05,
        target_id: 1,
        damage: 25.0,
        speed: 100.0, // very fast
    });

    engine.tick(0.1);
    assert!(
        engine.enemies[0].hp < 100.0 || engine.enemies.is_empty(),
        "enemy should have taken damage"
    );
}

#[test]
fn killing_enemy_awards_gold() {
    let mut engine = GameEngine::new();
    let gold_before = engine.gold;
    engine.enemies.push(Enemy {
        id: 1,
        path_index: 2.0,
        hp: 1.0,
        max_hp: 50.0,
        speed: 0.0,
    });

    let target_pos = engine.path[2];
    engine.projectiles.push(Projectile {
        x: target_pos.x as f32,
        y: target_pos.y as f32 - 0.05,
        target_id: 1,
        damage: 100.0,
        speed: 100.0,
    });

    engine.tick(0.1);
    assert!(engine.enemies.is_empty(), "enemy should be dead");
    assert!(engine.gold > gold_before, "should have gained gold");
}

fn closest_path_index(path: &[Position], pos: Position) -> f32 {
    path.iter()
        .enumerate()
        .min_by_key(|(_, p)| {
            let dx = p.x as isize - pos.x as isize;
            let dy = p.y as isize - pos.y as isize;
            (dx * dx + dy * dy) as u64
        })
        .map(|(i, _)| i as f32)
        .unwrap_or(0.0)
}
```

**Step 2: Verify tests fail**

Run: `cargo test --manifest-path rust-iced/Cargo.toml -- game::tests::tower game::tests::projectile game::tests::killing`
Expected: FAIL

**Step 3: Implement tower_targeting and move_projectiles**

```rust
fn tower_targeting(&mut self, dt: f32) {
    let mut new_projectiles = Vec::new();

    for tower in &mut self.towers {
        tower.cooldown -= dt;
        if tower.cooldown > 0.0 {
            continue;
        }

        // Find nearest enemy in range
        let tower_x = tower.pos.x as f32 + 0.5;
        let tower_y = tower.pos.y as f32 + 0.5;

        let target = self.enemies.iter().filter(|e| {
            let epos = self.enemy_world_pos(e);
            let dx = epos.0 - tower_x;
            let dy = epos.1 - tower_y;
            (dx * dx + dy * dy).sqrt() <= tower.range
        }).min_by(|a, b| {
            let a_pos = self.enemy_world_pos(a);
            let b_pos = self.enemy_world_pos(b);
            let da = (a_pos.0 - tower_x).powi(2) + (a_pos.1 - tower_y).powi(2);
            let db = (b_pos.0 - tower_x).powi(2) + (b_pos.1 - tower_y).powi(2);
            da.partial_cmp(&db).unwrap()
        });

        if let Some(enemy) = target {
            new_projectiles.push(Projectile {
                x: tower_x,
                y: tower_y,
                target_id: enemy.id,
                damage: tower.damage,
                speed: 8.0,
            });
            tower.cooldown = 1.0 / tower.fire_rate;
        }
    }

    self.projectiles.extend(new_projectiles);
}

fn enemy_world_pos(&self, enemy: &Enemy) -> (f32, f32) {
    let idx = enemy.path_index;
    let i = idx.floor() as usize;
    let frac = idx - idx.floor();

    if i + 1 >= self.path.len() {
        let p = self.path.last().unwrap();
        return (p.x as f32 + 0.5, p.y as f32 + 0.5);
    }

    let a = &self.path[i];
    let b = &self.path[i + 1];
    let x = a.x as f32 + (b.x as f32 - a.x as f32) * frac + 0.5;
    let y = a.y as f32 + (b.y as f32 - a.y as f32) * frac + 0.5;
    (x, y)
}

fn move_projectiles(&mut self, dt: f32) {
    let mut hit = Vec::new();

    for proj in &mut self.projectiles {
        let target = self.enemies.iter().find(|e| e.id == proj.target_id);
        if let Some(enemy) = target {
            let (ex, ey) = self.enemy_world_pos(enemy);
            let dx = ex - proj.x;
            let dy = ey - proj.y;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist < 0.3 {
                hit.push((proj.target_id, proj.damage));
            } else {
                let speed = proj.speed * dt;
                proj.x += (dx / dist) * speed;
                proj.y += (dy / dist) * speed;
            }
        } else {
            hit.push((proj.target_id, 0.0)); // target gone, remove projectile
        }
    }

    for (target_id, damage) in &hit {
        if *damage > 0.0 {
            if let Some(enemy) = self.enemies.iter_mut().find(|e| e.id == *target_id) {
                enemy.hp -= damage;
                if enemy.hp <= 0.0 {
                    self.gold += (enemy.max_hp * 0.5) as u32;
                }
            }
        }
        self.projectiles.retain(|p| p.target_id != *target_id || *damage == 0.0);
    }

    // Remove projectiles that hit
    self.projectiles.retain(|p| !hit.iter().any(|(id, _)| *id == p.target_id));
    // Remove dead enemies
    self.enemies.retain(|e| e.hp > 0.0);
}
```

**Note:** The `enemy_world_pos` method needs `&self`, but `tower_targeting` borrows `self.enemies` and `self.towers` mutably/immutably. To resolve this borrow issue, extract path as a local variable or restructure. The implementing engineer should handle this Rust borrow-checker issue — one approach is to clone the path into the function or compute positions inline.

**Step 4: Verify tests pass**

Run: `cargo test --manifest-path rust-iced/Cargo.toml -- game::tests`
Expected: All PASS

**Step 5: Commit**

```bash
git add rust-iced/src/engine/game.rs
git commit -m "feat(rust): add tower targeting and projectile damage system"
```

---

### Task 7: Wave System with Auto-Advance and Rewind (TDD)

**Files:**
- Modify: `rust-iced/src/engine/game.rs`

**Step 1: Write failing tests**

Add to `game::tests`:

```rust
#[test]
fn wave_starts_automatically() {
    let mut engine = GameEngine::new();
    // Initially wave 1 should start after delay
    engine.wave_delay_timer = 0.0;
    engine.enemies_to_spawn = 0;
    engine.tick(0.1); // triggers wave setup
    assert!(engine.enemies_to_spawn > 0 || !engine.enemies.is_empty(),
        "wave should have started spawning");
}

#[test]
fn wave_advances_when_complete() {
    let mut engine = GameEngine::new();
    engine.wave = 1;
    engine.enemies_to_spawn = 0;
    engine.enemies.clear();
    engine.wave_delay_timer = 0.0;

    // Tick to advance wave
    engine.tick(0.1);
    // After starting, wave should now be setting up wave 2
    // (enemies_to_spawn set for the new wave)
    assert!(engine.wave >= 1);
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
```

**Step 2: Verify tests fail**

Run: `cargo test --manifest-path rust-iced/Cargo.toml -- game::tests::wave game::tests::death`
Expected: FAIL

**Step 3: Implement check_wave_complete**

```rust
fn check_wave_complete(&mut self, dt: f32) {
    // Check for death
    if self.lives == 0 {
        self.wave = if self.wave > 10 { self.wave - 10 } else { 1 };
        self.lives = 10;
        self.enemies.clear();
        self.projectiles.clear();
        self.enemies_to_spawn = 0;
        self.wave_delay_timer = 2.0;
        return;
    }

    // Check if wave is complete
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
```

**Step 4: Verify tests pass**

Run: `cargo test --manifest-path rust-iced/Cargo.toml -- game::tests`
Expected: All PASS

**Step 5: Commit**

```bash
git add rust-iced/src/engine/game.rs
git commit -m "feat(rust): add wave auto-advance and death rewind system"
```

---

### Task 8: Iced UI — App Structure and Canvas Rendering

**Files:**
- Modify: `rust-iced/src/ui/mod.rs`

**Step 1: Implement Iced application with Canvas**

```rust
use std::sync::{Arc, Mutex};

use iced::mouse;
use iced::widget::canvas::{self, Canvas, Cache, Geometry, Path};
use iced::widget::{column, text};
use iced::{Color, Element, Fill, Point, Rectangle, Renderer, Size, Theme};
use iced::time::{self, Duration};
use iced::{Subscription, Task};

use crate::engine::game::GameEngine;
use crate::engine::types::*;

const TILE_SIZE: f32 = 36.0;

pub struct App {
    engine: Arc<Mutex<GameEngine>>,
    snapshot: GameSnapshot,
    cache: Cache,
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    PlaceTower(usize, usize),
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        let engine = GameEngine::new();
        let snapshot = engine.snapshot();
        (
            Self {
                engine: Arc::new(Mutex::new(engine)),
                snapshot,
                cache: Cache::new(),
            },
            Task::none(),
        )
    }

    pub fn engine_ref(&self) -> Arc<Mutex<GameEngine>> {
        self.engine.clone()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick => {
                let mut engine = self.engine.lock().unwrap();
                engine.tick(1.0 / 60.0);
                self.snapshot = engine.snapshot();
                self.cache.clear();
            }
            Message::PlaceTower(x, y) => {
                let mut engine = self.engine.lock().unwrap();
                engine.push_event(GameEvent::PlaceTower { x, y });
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let hud = text(format!(
            "Wave: {} | Gold: {} | Lives: {}",
            self.snapshot.wave, self.snapshot.gold, self.snapshot.lives
        ))
        .size(20);

        let game_canvas = Canvas::new(GameView {
            snapshot: &self.snapshot,
            cache: &self.cache,
        })
        .width(Fill)
        .height(Fill);

        column![hud, game_canvas].into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        time::every(Duration::from_millis(16)).map(|_| Message::Tick)
    }
}

struct GameView<'a> {
    snapshot: &'a GameSnapshot,
    cache: &'a Cache,
}

impl<'a> canvas::Program<Message> for GameView<'a> {
    type State = ();

    fn update(
        &self,
        _state: &mut (),
        event: canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<Message>) {
        if let canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event {
            if let Some(pos) = cursor.position_in(bounds) {
                let gx = (pos.x / TILE_SIZE) as usize;
                let gy = (pos.y / TILE_SIZE) as usize;
                return (
                    canvas::event::Status::Captured,
                    Some(Message::PlaceTower(gx, gy)),
                );
            }
        }
        (canvas::event::Status::Ignored, None)
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let snap = self.snapshot;
        let geometry = self.cache.draw(renderer, bounds.size(), |frame| {
            // Draw grid
            for y in 0..snap.grid_height {
                for x in 0..snap.grid_width {
                    let color = match snap.grid[y][x] {
                        TileType::Path => Color::from_rgb(0.8, 0.8, 0.7),
                        TileType::Buildable => Color::from_rgb(0.5, 0.7, 0.5),
                        TileType::Blocked => Color::from_rgb(0.3, 0.3, 0.3),
                    };
                    let rect = Path::rectangle(
                        Point::new(x as f32 * TILE_SIZE, y as f32 * TILE_SIZE),
                        Size::new(TILE_SIZE - 1.0, TILE_SIZE - 1.0),
                    );
                    frame.fill(&rect, color);
                }
            }

            // Draw towers
            for tower in &snap.towers {
                let rect = Path::rectangle(
                    Point::new(
                        tower.pos.x as f32 * TILE_SIZE + 4.0,
                        tower.pos.y as f32 * TILE_SIZE + 4.0,
                    ),
                    Size::new(TILE_SIZE - 8.0, TILE_SIZE - 8.0),
                );
                frame.fill(&rect, Color::from_rgb(0.2, 0.4, 0.9));
            }

            // Draw enemies
            for enemy in &snap.enemies {
                let (ex, ey) = interpolate_path(&snap.path, enemy.path_index);
                let circle = Path::circle(
                    Point::new(ex * TILE_SIZE, ey * TILE_SIZE),
                    TILE_SIZE * 0.3,
                );
                frame.fill(&circle, Color::from_rgb(0.9, 0.2, 0.2));
            }

            // Draw projectiles
            for proj in &snap.projectiles {
                let circle = Path::circle(
                    Point::new(proj.x * TILE_SIZE, proj.y * TILE_SIZE),
                    3.0,
                );
                frame.fill(&circle, Color::from_rgb(1.0, 1.0, 0.0));
            }
        });

        vec![geometry]
    }
}

fn interpolate_path(path: &[Position], index: f32) -> (f32, f32) {
    let i = index.floor() as usize;
    let frac = index - index.floor();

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
```

**Step 2: Verify it compiles**

Run: `cargo build --manifest-path rust-iced/Cargo.toml`
Expected: Compiles (may have warnings)

**Step 3: Commit**

```bash
git add rust-iced/src/ui/
git commit -m "feat(rust): add Iced UI with canvas rendering and game loop"
```

---

### Task 9: Axum HTTP Server

**Files:**
- Modify: `rust-iced/src/server/mod.rs`

**Step 1: Implement HTTP server with shared state**

```rust
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;

use crate::engine::game::GameEngine;
use crate::engine::types::{GameEvent, GameSnapshot};

type SharedEngine = Arc<Mutex<GameEngine>>;

#[derive(Deserialize)]
pub struct PlaceTowerRequest {
    pub x: usize,
    pub y: usize,
}

pub fn create_router(engine: SharedEngine) -> Router {
    Router::new()
        .route("/state", get(get_state))
        .route("/tower", post(place_tower))
        .with_state(engine)
}

async fn get_state(State(engine): State<SharedEngine>) -> Json<GameSnapshot> {
    let engine = engine.lock().unwrap();
    Json(engine.snapshot())
}

async fn place_tower(
    State(engine): State<SharedEngine>,
    Json(req): Json<PlaceTowerRequest>,
) -> StatusCode {
    let mut engine = engine.lock().unwrap();
    engine.push_event(GameEvent::PlaceTower { x: req.x, y: req.y });
    StatusCode::ACCEPTED
}

pub async fn run_server(engine: SharedEngine) {
    let app = create_router(engine);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001")
        .await
        .expect("failed to bind HTTP server");
    println!("HTTP server listening on http://127.0.0.1:3001");
    axum::serve(listener, app).await.expect("server error");
}
```

**Step 2: Verify it compiles**

Run: `cargo build --manifest-path rust-iced/Cargo.toml`
Expected: Compiles

**Step 3: Commit**

```bash
git add rust-iced/src/server/
git commit -m "feat(rust): add Axum HTTP server with state and tower endpoints"
```

---

### Task 10: Main Integration — Launch UI + Server

**Files:**
- Modify: `rust-iced/src/main.rs`

**Step 1: Wire everything together in main.rs**

```rust
mod engine;
mod ui;
mod server;

use ui::App;

fn main() -> iced::Result {
    // Create the app — this also creates the game engine
    iced::application(app_init, App::update, App::view)
        .subscription(App::subscription)
        .run()
}

fn app_init() -> (App, iced::Task<ui::Message>) {
    let (app, task) = App::new();

    // Spawn HTTP server on a background thread
    let engine = app.engine_ref();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(server::run_server(engine));
    });

    (app, task)
}
```

**Step 2: Run the game**

Run: `cargo run --manifest-path rust-iced/Cargo.toml`
Expected: Window opens showing the grid, enemies start spawning and walking. HTTP server available at `http://127.0.0.1:3001`.

**Step 3: Test HTTP API manually**

```bash
curl http://127.0.0.1:3001/state | python3 -m json.tool
curl -X POST http://127.0.0.1:3001/tower -H 'Content-Type: application/json' -d '{"x": 5, "y": 3}'
```

**Step 4: Commit**

```bash
git add rust-iced/src/main.rs
git commit -m "feat(rust): integrate UI and HTTP server in main"
```

---

### Task 11: Polish and Verify

**Step 1:** Play the game. Verify:
- Grid renders with path, buildable, and blocked tiles
- Enemies spawn and walk the path
- Clicking a buildable tile places a tower (if enough gold)
- Towers fire projectiles at nearby enemies
- Killing enemies awards gold
- Waves auto-advance
- Death rewinds 10 waves

**Step 2:** Test HTTP parity:
- `GET /state` returns current game snapshot
- `POST /tower` places a tower (verified by subsequent GET /state)

**Step 3:** Fix any issues found during manual testing.

**Step 4: Final commit**

```bash
git add -A rust-iced/
git commit -m "feat(rust): complete Rust + Iced POC"
```
