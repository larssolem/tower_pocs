# Godot 4.6 POC Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build a tower defence game POC using Godot 4.6 with GDScript, matching the Kotlin POC's feature set (3 tower types, upgrades, splash damage, HTTP API with OpenAPI).

**Architecture:** Pure GDScript. Game engine as a `RefCounted` class (no scene tree dependency). Godot 2D scene renders state via `_draw()`. HTTP server via `TCPServer` autoload polling in `_process()`. Single-threaded — no mutexes needed.

**Tech Stack:** Godot 4.6, GDScript, GUT addon (unit testing)

**Design doc:** `docs/plans/2026-02-14-godot-poc-design.md`

**Reference implementation:** `kotlin-compose/` (feature parity target)

---

### Task 1: Project Scaffold

**Files:**
- Create: `godot/project.godot`
- Create: `godot/engine/types.gd`
- Create: `godot/engine/path_generator.gd`
- Create: `godot/engine/game_engine.gd`
- Create: `godot/ui/game.gd`
- Create: `godot/ui/game.tscn`
- Create: `godot/server/http_server.gd`

**Step 1: Create directory structure**

```bash
mkdir -p /home/lars/Prosjekter/tower_defence/godot/engine
mkdir -p /home/lars/Prosjekter/tower_defence/godot/ui
mkdir -p /home/lars/Prosjekter/tower_defence/godot/server
mkdir -p /home/lars/Prosjekter/tower_defence/godot/tests
```

**Step 2: Write project.godot**

`godot/project.godot`:
```ini
; Engine configuration file.
; It's best edited using the editor UI and not directly,
; but it can also be manually edited if you know what you are doing.

config_version=5

[application]

config/name="Tower Defence"
run/main_scene="res://ui/game.tscn"
config/features=PackedStringArray("4.6")

[autoload]

HttpServer="*res://server/http_server.gd"

[display]

window/size/viewport_width=720
window/size/viewport_height=564

[rendering]

renderer/rendering_method="gl_compatibility"
```

Window size: 20 tiles × 36px = 720 wide, 15 tiles × 36px + 24px HUD = 564 tall.

**Step 3: Create placeholder GDScript files**

`godot/engine/types.gd`:
```gdscript
class_name Types
## Shared constants and enums for the tower defence engine.
```

`godot/engine/path_generator.gd`:
```gdscript
class_name PathGenerator
## Procedural path generation.
```

`godot/engine/game_engine.gd`:
```gdscript
class_name GameEngine
extends RefCounted
## Pure game state machine with no UI or scene tree dependency.
```

`godot/ui/game.gd`:
```gdscript
extends Node2D
## Main game scene: renders state, handles input.
```

`godot/server/http_server.gd`:
```gdscript
extends Node
## TCPServer-based HTTP server autoload.
```

**Step 4: Create minimal game.tscn**

`godot/ui/game.tscn`:
```
[gd_scene load_steps=2 format=3 uid="uid://cg4m7v0h1w0qx"]

[ext_resource type="Script" path="res://ui/game.gd" id="1_game"]

[node name="Game" type="Node2D"]
script = ExtResource("1_game")
```

**Step 5: Verify Godot opens the project**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot --headless --quit`
Expected: Exits cleanly (exit code 0).

**Step 6: Install GUT addon**

Download GUT and extract to `godot/addons/gut/`:

```bash
cd /home/lars/Prosjekter/tower_defence/godot
curl -L https://github.com/bitwes/Gut/releases/latest/download/gut_addon_only.zip -o /tmp/gut.zip
unzip -o /tmp/gut.zip -d addons/
rm /tmp/gut.zip
```

Create a GUT config file at `godot/.gutconfig.json`:
```json
{
  "dirs": ["res://tests/"],
  "prefix": "test_",
  "suffix": ".gd",
  "should_exit": true,
  "should_exit_on_success": true,
  "log_level": 1
}
```

**Step 7: Enable GUT plugin in project.godot**

Add to `godot/project.godot`:
```ini
[editor_plugins]

enabled=PackedStringArray("res://addons/gut/plugin.cfg")
```

**Step 8: Commit**

```bash
git add godot/
git commit -m "feat(godot): scaffold Godot 4.6 project with GUT testing"
```

---

### Task 2: Types and Constants

**Files:**
- Modify: `godot/engine/types.gd`

**Step 1: Write types**

`godot/engine/types.gd`:
```gdscript
class_name Types
## Shared constants and enums for the tower defence engine.

enum TileType { PATH, BUILDABLE, BLOCKED }

enum TowerType { GATLING, SNIPER, CANNON }

const MAX_TOWER_LEVEL := 3

## Tower base stats: {range, damage, fire_rate, cost, splash_radius}
const TOWER_STATS := {
	TowerType.GATLING: {
		"range": 3.0,
		"damage": 8.0,
		"fire_rate": 2.0,
		"cost": 50,
		"splash_radius": 0.0,
	},
	TowerType.SNIPER: {
		"range": 6.0,
		"damage": 25.0,
		"fire_rate": 0.5,
		"cost": 75,
		"splash_radius": 0.0,
	},
	TowerType.CANNON: {
		"range": 3.5,
		"damage": 15.0,
		"fire_rate": 0.8,
		"cost": 80,
		"splash_radius": 1.5,
	},
}
```

**Step 2: Verify it parses**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot --headless --quit`
Expected: Exits cleanly.

**Step 3: Commit**

```bash
git add godot/engine/types.gd
git commit -m "feat(godot): add core types and tower stat constants"
```

---

### Task 3: Path Generation (TDD)

**Files:**
- Modify: `godot/engine/path_generator.gd`
- Create: `godot/tests/test_path_generator.gd`

**Step 1: Write failing tests**

`godot/tests/test_path_generator.gd`:
```gdscript
extends GutTest

var _rng: RandomNumberGenerator


func before_each() -> void:
	_rng = RandomNumberGenerator.new()
	_rng.seed = 42


func test_path_starts_at_left_edge() -> void:
	var path := PathGenerator.generate_path(20, 15, _rng)
	assert_eq(path[0].x, 0, "Path should start at left edge")


func test_path_ends_at_right_edge() -> void:
	var path := PathGenerator.generate_path(20, 15, _rng)
	assert_eq(path[-1].x, 19, "Path should end at right edge")


func test_path_has_no_duplicates() -> void:
	var path := PathGenerator.generate_path(20, 15, _rng)
	var unique := {}
	for pos in path:
		unique[pos] = true
	assert_eq(unique.size(), path.size(), "Path should have no duplicate positions")


func test_path_positions_are_adjacent() -> void:
	var path := PathGenerator.generate_path(20, 15, _rng)
	for i in range(path.size() - 1):
		var dx := absi(path[i].x - path[i + 1].x)
		var dy := absi(path[i].y - path[i + 1].y)
		assert_eq(dx + dy, 1, "Non-adjacent: %s -> %s" % [path[i], path[i + 1]])


func test_path_minimum_length() -> void:
	var path := PathGenerator.generate_path(20, 15, _rng)
	assert_gt(path.size(), 24, "Path should be at least 25 tiles long")


func test_path_avoids_map_edges() -> void:
	for s in range(20):
		var rng := RandomNumberGenerator.new()
		rng.seed = s
		var path := PathGenerator.generate_path(20, 15, rng)
		for i in range(path.size()):
			var pos: Vector2i = path[i]
			assert_true(pos.y > 0 and pos.y < 14,
				"seed %d: tile %d at y=%d on top/bottom edge" % [s, i, pos.y])
			if i > 0:
				assert_true(pos.x > 0,
					"seed %d: tile %d at x=0 not entry" % [s, i])
			if i < path.size() - 1:
				assert_true(pos.x < 19,
					"seed %d: tile %d at x=19 not exit" % [s, i])


func test_grid_marks_path_tiles() -> void:
	var path := PathGenerator.generate_path(20, 15, _rng)
	var grid := PathGenerator.build_grid(20, 15, path)
	for pos in path:
		assert_eq(grid[pos.y][pos.x], Types.TileType.PATH,
			"Tile at %s should be PATH" % pos)


func test_grid_has_buildable_tiles() -> void:
	var path := PathGenerator.generate_path(20, 15, _rng)
	var grid := PathGenerator.build_grid(20, 15, path)
	var has_buildable := false
	for row in grid:
		for tile in row:
			if tile == Types.TileType.BUILDABLE:
				has_buildable = true
				break
		if has_buildable:
			break
	assert_true(has_buildable, "Grid should have at least one buildable tile")
```

**Step 2: Verify tests fail**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot --headless -s addons/gut/gut_cmdln.gd -gtest=res://tests/test_path_generator.gd`
Expected: FAIL (methods not implemented)

**Step 3: Implement path generation**

`godot/engine/path_generator.gd`:
```gdscript
class_name PathGenerator
## Procedural path generation: random winding path from left to right.


static func generate_path(width: int, height: int, rng: RandomNumberGenerator = null) -> Array[Vector2i]:
	if rng == null:
		rng = RandomNumberGenerator.new()
		rng.randomize()

	while true:
		var num_waypoints := rng.randi_range(3, 5)
		var section_width := width / (num_waypoints + 1)

		var waypoints: Array[Vector2i] = []
		waypoints.append(Vector2i(0, rng.randi_range(1, height - 2)))

		for i in range(1, num_waypoints + 1):
			waypoints.append(Vector2i(
				mini(i * section_width, width - 2),
				rng.randi_range(1, height - 2),
			))
		waypoints.append(Vector2i(width - 1, rng.randi_range(1, height - 2)))

		var path := _connect_waypoints(waypoints)

		# Validate: no duplicates, minimum length, avoids edges
		var unique := {}
		for pos in path:
			unique[pos] = true
		if unique.size() == path.size() \
				and path.size() >= width + height \
				and _path_avoids_edges(path, width, height):
			return path


static func build_grid(width: int, height: int, path: Array[Vector2i]) -> Array:
	var grid: Array = []
	for y in range(height):
		var row: Array[int] = []
		row.resize(width)
		row.fill(Types.TileType.BLOCKED)
		grid.append(row)

	var path_set := {}
	for pos in path:
		path_set[pos] = true
		grid[pos.y][pos.x] = Types.TileType.PATH

	var deltas := [Vector2i(-1, 0), Vector2i(1, 0), Vector2i(0, -1), Vector2i(0, 1)]
	for pos in path:
		for d in deltas:
			var n := pos + d
			if n.x >= 0 and n.x < width and n.y >= 0 and n.y < height:
				if not path_set.has(n) and grid[n.y][n.x] == Types.TileType.BLOCKED:
					grid[n.y][n.x] = Types.TileType.BUILDABLE

	return grid


static func _connect_waypoints(waypoints: Array[Vector2i]) -> Array[Vector2i]:
	var path: Array[Vector2i] = []

	for wi in range(waypoints.size() - 1):
		var from := waypoints[wi]
		var to := waypoints[wi + 1]

		# Horizontal segment
		var x := from.x
		while x != to.x:
			var pos := Vector2i(x, from.y)
			if path.is_empty() or path[-1] != pos:
				path.append(pos)
			x += 1 if to.x > x else -1

		# Vertical segment
		var y := from.y
		while y != to.y:
			var pos := Vector2i(to.x, y)
			if path.is_empty() or path[-1] != pos:
				path.append(pos)
			y += 1 if to.y > y else -1

	var last := waypoints[-1]
	if path.is_empty() or path[-1] != last:
		path.append(last)

	return path


static func _path_avoids_edges(path: Array[Vector2i], width: int, height: int) -> bool:
	for i in range(path.size()):
		var pos := path[i]
		if pos.y == 0 or pos.y == height - 1:
			return false
		if pos.x == 0 and i != 0:
			return false
		if pos.x == width - 1 and i != path.size() - 1:
			return false
	return true
```

**Step 4: Run tests**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot --headless -s addons/gut/gut_cmdln.gd -gtest=res://tests/test_path_generator.gd`
Expected: All PASS

**Step 5: Commit**

```bash
git add godot/engine/path_generator.gd godot/tests/test_path_generator.gd
git commit -m "feat(godot): add procedural path generation with grid building"
```

---

### Task 4: Game Engine — Initialization and PlaceTower (TDD)

**Files:**
- Modify: `godot/engine/game_engine.gd`
- Create: `godot/tests/test_engine.gd`

**Step 1: Write failing tests**

`godot/tests/test_engine.gd`:
```gdscript
extends GutTest


func test_new_engine_has_valid_state() -> void:
	var engine := GameEngine.new()
	assert_gte(engine.gold, 100, "Should start with at least 100 gold")
	assert_gt(engine.lives, 0, "Should start with lives")
	assert_eq(engine.wave, 1, "Should start at wave 1")
	assert_gt(engine.path.size(), 10, "Path should be long enough")
	assert_eq(engine.enemies.size(), 0, "Should start with no enemies")
	assert_eq(engine.towers.size(), 0, "Should start with no towers")


func test_place_tower_on_buildable_tile() -> void:
	var engine := GameEngine.new()
	var buildable := _find_buildable_tile(engine)
	engine.push_event({"type": "PlaceTower", "x": buildable.x, "y": buildable.y,
		"tower_type": Types.TowerType.GATLING})
	engine.tick(0.0)
	assert_eq(engine.towers.size(), 1)
	assert_lt(engine.gold, 150, "Gold should be deducted")


func test_cannot_place_tower_on_path() -> void:
	var engine := GameEngine.new()
	var path_pos: Vector2i = engine.path[5]
	engine.push_event({"type": "PlaceTower", "x": path_pos.x, "y": path_pos.y,
		"tower_type": Types.TowerType.GATLING})
	engine.tick(0.0)
	assert_eq(engine.towers.size(), 0)


func test_cannot_place_tower_without_gold() -> void:
	var engine := GameEngine.new()
	engine.gold = 0
	var buildable := _find_buildable_tile(engine)
	engine.push_event({"type": "PlaceTower", "x": buildable.x, "y": buildable.y,
		"tower_type": Types.TowerType.GATLING})
	engine.tick(0.0)
	assert_eq(engine.towers.size(), 0)


func test_place_different_tower_types() -> void:
	var engine := GameEngine.new()
	engine.gold = 1000
	var tiles := _find_buildable_tiles(engine, 3)
	engine.push_event({"type": "PlaceTower", "x": tiles[0].x, "y": tiles[0].y,
		"tower_type": Types.TowerType.GATLING})
	engine.push_event({"type": "PlaceTower", "x": tiles[1].x, "y": tiles[1].y,
		"tower_type": Types.TowerType.SNIPER})
	engine.push_event({"type": "PlaceTower", "x": tiles[2].x, "y": tiles[2].y,
		"tower_type": Types.TowerType.CANNON})
	engine.tick(0.0)

	assert_eq(engine.towers.size(), 3)
	var cannon: Dictionary
	for t in engine.towers:
		if t["tower_type"] == Types.TowerType.CANNON:
			cannon = t
	assert_gt(cannon["splash_radius"], 0.0, "Cannon should have splash radius")


func test_snapshot_reflects_state() -> void:
	var engine := GameEngine.new()
	var snap := engine.snapshot()
	assert_eq(snap["gold"], engine.gold)
	assert_eq(snap["wave"], engine.wave)
	assert_eq(snap["lives"], engine.lives)


func _find_buildable_tile(engine: GameEngine) -> Vector2i:
	for y in range(engine.grid_height):
		for x in range(engine.grid_width):
			if engine.grid[y][x] == Types.TileType.BUILDABLE:
				return Vector2i(x, y)
	assert_true(false, "No buildable tile found")
	return Vector2i.ZERO


func _find_buildable_tiles(engine: GameEngine, count: int) -> Array[Vector2i]:
	var tiles: Array[Vector2i] = []
	for y in range(engine.grid_height):
		for x in range(engine.grid_width):
			if engine.grid[y][x] == Types.TileType.BUILDABLE:
				tiles.append(Vector2i(x, y))
				if tiles.size() >= count:
					return tiles
	assert_true(false, "Not enough buildable tiles")
	return tiles
```

**Step 2: Verify tests fail**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot --headless -s addons/gut/gut_cmdln.gd -gtest=res://tests/test_engine.gd`
Expected: FAIL

**Step 3: Implement GameEngine initialization and PlaceTower**

`godot/engine/game_engine.gd`:
```gdscript
class_name GameEngine
extends RefCounted
## Pure game state machine with no UI or scene tree dependency.

const GRID_WIDTH := 20
const GRID_HEIGHT := 15

var grid: Array  ## Array[Array[int]]  (TileType enum values)
var path: Array[Vector2i]
var towers: Array[Dictionary] = []
var enemies: Array[Dictionary] = []
var projectiles: Array[Dictionary] = []
var gold: int = 150
var lives: int = 10
var wave: int = 1
var grid_width: int = GRID_WIDTH
var grid_height: int = GRID_HEIGHT

var _event_queue: Array[Dictionary] = []
var _enemies_to_spawn: int = 0
var _spawn_timer: float = 0.0
var _spawn_interval: float = 0.8
var _wave_delay_timer: float = 2.0
var _next_enemy_id: int = 1


func _init() -> void:
	path = PathGenerator.generate_path(grid_width, grid_height)
	grid = PathGenerator.build_grid(grid_width, grid_height, path)


func push_event(event: Dictionary) -> void:
	_event_queue.append(event)


func tick(dt: float) -> void:
	_process_events()
	_check_death()
	_spawn_enemies(dt)
	_move_enemies(dt)
	_tower_targeting(dt)
	_move_projectiles(dt)
	_check_wave_complete(dt)


func snapshot() -> Dictionary:
	return {
		"grid": grid.duplicate(true),
		"path": path.duplicate(),
		"towers": towers.duplicate(true),
		"enemies": enemies.duplicate(true),
		"projectiles": projectiles.duplicate(true),
		"gold": gold,
		"lives": lives,
		"wave": wave,
		"gridWidth": grid_width,
		"gridHeight": grid_height,
	}


func _process_events() -> void:
	for event in _event_queue:
		match event.get("type"):
			"PlaceTower":
				_handle_place_tower(event)
			"UpgradeTower":
				_handle_upgrade_tower(event)
	_event_queue.clear()


func _handle_place_tower(event: Dictionary) -> void:
	var x: int = event["x"]
	var y: int = event["y"]
	var tower_type: int = event.get("tower_type", Types.TowerType.GATLING)
	var stats: Dictionary = Types.TOWER_STATS[tower_type]
	var cost: int = stats["cost"]

	if x < 0 or x >= grid_width or y < 0 or y >= grid_height:
		return
	if grid[y][x] != Types.TileType.BUILDABLE:
		return
	if gold < cost:
		return
	# Check no tower already at this position
	for t in towers:
		if t["x"] == x and t["y"] == y:
			return

	gold -= cost
	grid[y][x] = Types.TileType.BLOCKED
	towers.append({
		"x": x,
		"y": y,
		"tower_type": tower_type,
		"range": stats["range"],
		"damage": stats["damage"],
		"fire_rate": stats["fire_rate"],
		"cooldown": 0.0,
		"cost": cost,
		"splash_radius": stats["splash_radius"],
		"level": 1,
	})


func _handle_upgrade_tower(event: Dictionary) -> void:
	var x: int = event["x"]
	var y: int = event["y"]
	for tower in towers:
		if tower["x"] == x and tower["y"] == y:
			if tower["level"] >= Types.MAX_TOWER_LEVEL:
				return
			var upgrade_cost: int = tower["cost"] * tower["level"]
			if gold < upgrade_cost:
				return
			gold -= upgrade_cost
			tower["level"] += 1
			var base_stats: Dictionary = Types.TOWER_STATS[tower["tower_type"]]
			var lvl: int = tower["level"]
			tower["damage"] = base_stats["damage"] * (1.0 + 0.5 * (lvl - 1))
			tower["range"] = base_stats["range"] * (1.0 + 0.1 * (lvl - 1))
			tower["fire_rate"] = base_stats["fire_rate"] * (1.0 + 0.2 * (lvl - 1))
			if tower["tower_type"] == Types.TowerType.CANNON:
				tower["splash_radius"] = base_stats["splash_radius"] * (1.0 + 0.15 * (lvl - 1))
			return


# Stubs for later tasks
func _check_death() -> void:
	pass

func _spawn_enemies(_dt: float) -> void:
	pass

func _move_enemies(_dt: float) -> void:
	pass

func _tower_targeting(_dt: float) -> void:
	pass

func _move_projectiles(_dt: float) -> void:
	pass

func _check_wave_complete(_dt: float) -> void:
	pass
```

**Step 4: Run tests**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot --headless -s addons/gut/gut_cmdln.gd -gtest=res://tests/test_engine.gd`
Expected: All PASS

**Step 5: Commit**

```bash
git add godot/engine/game_engine.gd godot/tests/test_engine.gd
git commit -m "feat(godot): add game engine with initialization and tower placement"
```

---

### Task 5: Tower Upgrades (TDD)

**Files:**
- Modify: `godot/tests/test_engine.gd` (add tests)
- Modify: `godot/engine/game_engine.gd` (already implemented in Task 4, verify tests pass)

**Step 1: Add upgrade tests to test_engine.gd**

Append to `godot/tests/test_engine.gd`:
```gdscript
func test_upgrade_tower() -> void:
	var engine := GameEngine.new()
	engine.gold = 1000
	var buildable := _find_buildable_tile(engine)
	engine.push_event({"type": "PlaceTower", "x": buildable.x, "y": buildable.y,
		"tower_type": Types.TowerType.GATLING})
	engine.tick(0.0)

	var damage_before: float = engine.towers[0]["damage"]
	engine.push_event({"type": "UpgradeTower", "x": buildable.x, "y": buildable.y})
	engine.tick(0.0)

	assert_eq(engine.towers[0]["level"], 2)
	assert_gt(engine.towers[0]["damage"], damage_before, "Damage should increase")


func test_cannot_upgrade_past_max_level() -> void:
	var engine := GameEngine.new()
	engine.gold = 100000
	var buildable := _find_buildable_tile(engine)
	engine.push_event({"type": "PlaceTower", "x": buildable.x, "y": buildable.y,
		"tower_type": Types.TowerType.GATLING})
	engine.tick(0.0)

	for i in range(10):
		engine.push_event({"type": "UpgradeTower", "x": buildable.x, "y": buildable.y})
		engine.tick(0.0)

	assert_eq(engine.towers[0]["level"], Types.MAX_TOWER_LEVEL)


func test_cannot_upgrade_without_gold() -> void:
	var engine := GameEngine.new()
	engine.gold = 50  # Just enough for one gatling
	var buildable := _find_buildable_tile(engine)
	engine.push_event({"type": "PlaceTower", "x": buildable.x, "y": buildable.y,
		"tower_type": Types.TowerType.GATLING})
	engine.tick(0.0)

	engine.gold = 0
	engine.push_event({"type": "UpgradeTower", "x": buildable.x, "y": buildable.y})
	engine.tick(0.0)

	assert_eq(engine.towers[0]["level"], 1, "Should stay level 1")
```

**Step 2: Run tests**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot --headless -s addons/gut/gut_cmdln.gd -gtest=res://tests/test_engine.gd`
Expected: All PASS (upgrade logic already implemented in Task 4)

**Step 3: Commit**

```bash
git add godot/tests/test_engine.gd
git commit -m "test(godot): add tower upgrade tests"
```

---

### Task 6: Enemy Spawning and Movement (TDD)

**Files:**
- Modify: `godot/tests/test_engine.gd` (add tests)
- Modify: `godot/engine/game_engine.gd` (implement `_spawn_enemies`, `_move_enemies`)

**Step 1: Add enemy tests**

Append to `godot/tests/test_engine.gd`:
```gdscript
func test_enemies_spawn_during_wave() -> void:
	var engine := GameEngine.new()
	engine._enemies_to_spawn = 5
	engine._spawn_timer = 0.0
	engine._wave_delay_timer = 0.0

	for i in range(10):
		engine.tick(0.1)
	assert_gt(engine.enemies.size(), 0, "Enemies should have spawned")


func test_enemy_moves_along_path() -> void:
	var engine := GameEngine.new()
	engine.enemies.append({
		"id": 1,
		"path_index": 0.0,
		"hp": 100.0,
		"max_hp": 100.0,
		"speed": 2.0,
	})
	engine.tick(0.5)
	assert_gt(engine.enemies[0]["path_index"], 0.0, "Enemy should have moved")


func test_enemy_reaching_exit_costs_life() -> void:
	var engine := GameEngine.new()
	var path_end := float(engine.path.size() - 1)
	engine.enemies.append({
		"id": 1,
		"path_index": path_end - 0.1,
		"hp": 100.0,
		"max_hp": 100.0,
		"speed": 10.0,
	})
	var lives_before := engine.lives
	engine.tick(1.0)
	assert_eq(engine.lives, lives_before - 1)
	assert_eq(engine.enemies.size(), 0, "Enemy should be removed after exit")
```

**Step 2: Verify tests fail**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot --headless -s addons/gut/gut_cmdln.gd -gtest=res://tests/test_engine.gd -ginclude_subdirs`
Expected: New enemy tests FAIL

**Step 3: Implement spawn and movement**

Replace the stubs in `godot/engine/game_engine.gd`:

```gdscript
func _spawn_enemies(dt: float) -> void:
	if _enemies_to_spawn == 0:
		return

	_spawn_timer -= dt
	if _spawn_timer <= 0.0:
		var w := wave
		enemies.append({
			"id": _next_enemy_id,
			"path_index": 0.0,
			"hp": 50.0 + w * 15.0,
			"max_hp": 50.0 + w * 15.0,
			"speed": 1.5 + w * 0.1,
		})
		_next_enemy_id += 1
		_enemies_to_spawn -= 1
		_spawn_timer = _spawn_interval


func _move_enemies(_dt: float) -> void:
	var path_len := float(path.size())
	var exited: Array[int] = []

	for enemy in enemies:
		enemy["path_index"] += enemy["speed"] * _dt
		if enemy["path_index"] >= path_len - 1.0:
			exited.append(enemy["id"])

	for eid in exited:
		for i in range(enemies.size() - 1, -1, -1):
			if enemies[i]["id"] == eid:
				enemies.remove_at(i)
		if lives > 0:
			lives -= 1
```

**Step 4: Run tests**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot --headless -s addons/gut/gut_cmdln.gd -gtest=res://tests/test_engine.gd`
Expected: All PASS

**Step 5: Commit**

```bash
git add godot/engine/game_engine.gd godot/tests/test_engine.gd
git commit -m "feat(godot): add enemy spawning and movement along path"
```

---

### Task 7: Tower Targeting and Projectiles (TDD)

**Files:**
- Modify: `godot/tests/test_engine.gd` (add tests)
- Modify: `godot/engine/game_engine.gd` (implement `_tower_targeting`, `_move_projectiles`)

**Step 1: Add targeting and projectile tests**

Append to `godot/tests/test_engine.gd`:
```gdscript
func test_tower_fires_at_enemy_in_range() -> void:
	var engine := GameEngine.new()
	var buildable := _find_buildable_tile(engine)
	var stats: Dictionary = Types.TOWER_STATS[Types.TowerType.GATLING]
	engine.towers.append({
		"x": buildable.x, "y": buildable.y,
		"tower_type": Types.TowerType.GATLING,
		"range": stats["range"], "damage": stats["damage"],
		"fire_rate": stats["fire_rate"], "cooldown": 0.0,
		"cost": stats["cost"], "splash_radius": stats["splash_radius"],
		"level": 1,
	})
	# Place enemy near the tower
	var closest_idx := _closest_path_index(engine.path, buildable)
	engine.enemies.append({
		"id": 1,
		"path_index": closest_idx,
		"hp": 100.0,
		"max_hp": 100.0,
		"speed": 0.0,
	})
	engine.tick(1.1)
	assert_gt(engine.projectiles.size(), 0, "Tower should have fired")


func test_projectile_damages_enemy() -> void:
	var engine := GameEngine.new()
	engine.enemies.append({
		"id": 1,
		"path_index": 2.0,
		"hp": 100.0,
		"max_hp": 100.0,
		"speed": 0.0,
	})
	var target_pos: Vector2i = engine.path[2]
	engine.projectiles.append({
		"x": target_pos.x + 0.5,
		"y": target_pos.y + 0.3,
		"target_id": 1,
		"damage": 25.0,
		"speed": 100.0,
		"splash_radius": 0.0,
	})
	engine.tick(0.1)
	var alive := engine.enemies.size() > 0
	if alive:
		assert_lt(engine.enemies[0]["hp"], 100.0, "Enemy should have taken damage")
	else:
		pass  # Enemy was killed, also valid


func test_killing_enemy_awards_gold() -> void:
	var engine := GameEngine.new()
	var gold_before := engine.gold
	engine.enemies.append({
		"id": 1,
		"path_index": 2.0,
		"hp": 1.0,
		"max_hp": 50.0,
		"speed": 0.0,
	})
	var target_pos: Vector2i = engine.path[2]
	engine.projectiles.append({
		"x": target_pos.x + 0.5,
		"y": target_pos.y + 0.3,
		"target_id": 1,
		"damage": 100.0,
		"speed": 100.0,
		"splash_radius": 0.0,
	})
	engine.tick(0.1)
	assert_eq(engine.enemies.size(), 0, "Enemy should be dead")
	assert_gt(engine.gold, gold_before, "Should have gained gold")


func test_cannon_splash_hits_multiple_enemies() -> void:
	var engine := GameEngine.new()
	engine.enemies.append({
		"id": 1, "path_index": 5.0,
		"hp": 100.0, "max_hp": 100.0, "speed": 0.0,
	})
	engine.enemies.append({
		"id": 2, "path_index": 5.2,
		"hp": 100.0, "max_hp": 100.0, "speed": 0.0,
	})

	var wp := engine.enemy_world_pos(engine.enemies[0])
	engine.projectiles.append({
		"x": wp.x,
		"y": wp.y - 0.1,
		"target_id": 1,
		"damage": 30.0,
		"speed": 100.0,
		"splash_radius": 1.5,
	})
	engine.tick(0.1)

	var e1_damaged := true
	var e2_damaged := true
	for e in engine.enemies:
		if e["id"] == 1 and e["hp"] >= 100.0:
			e1_damaged = false
		if e["id"] == 2 and e["hp"] >= 100.0:
			e2_damaged = false
	assert_true(e1_damaged, "Enemy 1 should have taken splash damage")
	assert_true(e2_damaged, "Enemy 2 should have taken splash damage")


func _closest_path_index(p: Array[Vector2i], pos: Vector2i) -> float:
	var best_idx := 0
	var best_dist := 99999.0
	for i in range(p.size()):
		var dx := float(p[i].x - pos.x)
		var dy := float(p[i].y - pos.y)
		var dist := dx * dx + dy * dy
		if dist < best_dist:
			best_dist = dist
			best_idx = i
	return float(best_idx)
```

**Step 2: Verify tests fail**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot --headless -s addons/gut/gut_cmdln.gd -gtest=res://tests/test_engine.gd`
Expected: New targeting/projectile tests FAIL

**Step 3: Implement tower targeting and projectile movement**

Add these methods to `godot/engine/game_engine.gd`, replacing the stubs:

```gdscript
## Returns the world-space position of an enemy as Vector2.
func enemy_world_pos(enemy: Dictionary) -> Vector2:
	var idx: float = enemy["path_index"]
	var i := int(idx)
	var frac := idx - float(i)

	if i + 1 >= path.size():
		var p: Vector2i = path[-1]
		return Vector2(p.x + 0.5, p.y + 0.5)

	var a: Vector2i = path[i]
	var b: Vector2i = path[i + 1]
	return Vector2(
		a.x + (b.x - a.x) * frac + 0.5,
		a.y + (b.y - a.y) * frac + 0.5,
	)


func _tower_targeting(dt: float) -> void:
	# Phase 1: Update cooldowns
	for tower in towers:
		tower["cooldown"] = maxf(tower["cooldown"] - dt, 0.0)

	# Phase 2: Find targets and collect fire actions
	var fire_actions: Array[Dictionary] = []
	for ti in range(towers.size()):
		var tower: Dictionary = towers[ti]
		if tower["cooldown"] > 0.0:
			continue

		var tx: float = tower["x"] + 0.5
		var ty: float = tower["y"] + 0.5
		var range_sq: float = tower["range"] * tower["range"]

		var best_enemy: Dictionary = {}
		var best_dist_sq := 99999.0
		for enemy in enemies:
			var epos := enemy_world_pos(enemy)
			var dx := epos.x - tx
			var dy := epos.y - ty
			var dist_sq := dx * dx + dy * dy
			if dist_sq <= range_sq and dist_sq < best_dist_sq:
				best_dist_sq = dist_sq
				best_enemy = enemy

		if not best_enemy.is_empty():
			fire_actions.append({
				"tower_idx": ti,
				"target_id": best_enemy["id"],
				"damage": tower["damage"],
				"splash_radius": tower["splash_radius"],
			})

	# Phase 3: Apply fire actions
	for action in fire_actions:
		var tower: Dictionary = towers[action["tower_idx"]]
		projectiles.append({
			"x": float(tower["x"]) + 0.5,
			"y": float(tower["y"]) + 0.5,
			"target_id": action["target_id"],
			"damage": action["damage"],
			"speed": 8.0,
			"splash_radius": action["splash_radius"],
		})
		tower["cooldown"] = 1.0 / tower["fire_rate"]


func _move_projectiles(dt: float) -> void:
	var hits: Array[Dictionary] = []
	var remove_indices: Array[int] = []

	for pi in range(projectiles.size()):
		var proj: Dictionary = projectiles[pi]
		var target: Dictionary = {}
		for e in enemies:
			if e["id"] == proj["target_id"]:
				target = e
				break

		if not target.is_empty():
			var epos := enemy_world_pos(target)
			var dx := epos.x - proj["x"]
			var dy := epos.y - proj["y"]
			var dist := sqrt(dx * dx + dy * dy)

			if dist < 0.3:
				hits.append({
					"target_id": proj["target_id"],
					"damage": proj["damage"],
					"splash_radius": proj["splash_radius"],
					"impact_x": epos.x,
					"impact_y": epos.y,
				})
				remove_indices.append(pi)
			else:
				var spd: float = proj["speed"] * dt
				proj["x"] += (dx / dist) * spd
				proj["y"] += (dy / dist) * spd
		else:
			remove_indices.append(pi)

	# Apply damage
	for hit in hits:
		if hit["splash_radius"] > 0.0:
			var splash_sq: float = hit["splash_radius"] * hit["splash_radius"]
			for enemy in enemies:
				var epos := enemy_world_pos(enemy)
				var dx := epos.x - hit["impact_x"]
				var dy := epos.y - hit["impact_y"]
				if dx * dx + dy * dy <= splash_sq:
					enemy["hp"] -= hit["damage"]
					if enemy["hp"] <= 0.0:
						gold += int(enemy["max_hp"] * 0.5)
		else:
			for enemy in enemies:
				if enemy["id"] == hit["target_id"]:
					enemy["hp"] -= hit["damage"]
					if enemy["hp"] <= 0.0:
						gold += int(enemy["max_hp"] * 0.5)
					break

	# Remove hit/orphaned projectiles (reverse order)
	remove_indices.sort()
	for i in range(remove_indices.size() - 1, -1, -1):
		projectiles.remove_at(remove_indices[i])

	# Remove dead enemies
	for i in range(enemies.size() - 1, -1, -1):
		if enemies[i]["hp"] <= 0.0:
			enemies.remove_at(i)
```

**Step 4: Run tests**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot --headless -s addons/gut/gut_cmdln.gd -gtest=res://tests/test_engine.gd`
Expected: All PASS

**Step 5: Commit**

```bash
git add godot/engine/game_engine.gd godot/tests/test_engine.gd
git commit -m "feat(godot): add tower targeting, projectiles, and splash damage"
```

---

### Task 8: Wave System and Death Rewind (TDD)

**Files:**
- Modify: `godot/tests/test_engine.gd` (add tests)
- Modify: `godot/engine/game_engine.gd` (implement `_check_death`, `_check_wave_complete`, `_start_wave`)

**Step 1: Add wave and death tests**

Append to `godot/tests/test_engine.gd`:
```gdscript
func test_wave_starts_automatically() -> void:
	var engine := GameEngine.new()
	engine._wave_delay_timer = 0.0
	engine._enemies_to_spawn = 0
	engine.tick(0.1)
	assert_true(
		engine._enemies_to_spawn > 0 or engine.enemies.size() > 0,
		"Wave should have started")


func test_death_rewinds_ten_waves() -> void:
	var engine := GameEngine.new()
	engine.wave = 25
	engine.lives = 0
	engine.tick(0.1)
	assert_eq(engine.wave, 15)
	assert_eq(engine.lives, 10)


func test_death_at_low_wave_rewinds_to_one() -> void:
	var engine := GameEngine.new()
	engine.wave = 5
	engine.lives = 0
	engine.tick(0.1)
	assert_eq(engine.wave, 1)
	assert_eq(engine.lives, 10)
```

**Step 2: Verify tests fail**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot --headless -s addons/gut/gut_cmdln.gd -gtest=res://tests/test_engine.gd`
Expected: New wave/death tests FAIL

**Step 3: Implement death check, wave complete check, and start wave**

Replace the `_check_death` and `_check_wave_complete` stubs in `godot/engine/game_engine.gd`:

```gdscript
func _check_death() -> void:
	if lives == 0:
		wave = wave - 10 if wave > 10 else 1
		lives = 10
		enemies.clear()
		projectiles.clear()
		_enemies_to_spawn = 0
		_wave_delay_timer = 2.0


func _check_wave_complete(dt: float) -> void:
	if enemies.is_empty() and _enemies_to_spawn == 0:
		_wave_delay_timer -= dt
		if _wave_delay_timer <= 0.0:
			_start_wave()


func _start_wave() -> void:
	_enemies_to_spawn = 5 + wave * 2
	_spawn_timer = 0.0
	_spawn_interval = maxf(0.2, 0.8 - wave * 0.02)
	wave += 1
	_wave_delay_timer = 3.0
```

**Step 4: Run tests**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot --headless -s addons/gut/gut_cmdln.gd -gtest=res://tests/test_engine.gd`
Expected: All PASS

**Step 5: Commit**

```bash
git add godot/engine/game_engine.gd godot/tests/test_engine.gd
git commit -m "feat(godot): add wave auto-advance and death rewind system"
```

---

### Task 9: UI — Game Scene with Canvas Rendering

**Files:**
- Modify: `godot/ui/game.gd`
- Modify: `godot/ui/game.tscn`

**Step 1: Write the game scene script**

`godot/ui/game.gd`:
```gdscript
extends Node2D
## Main game scene: renders state, handles input, runs game loop.

const TILE_SIZE := 36.0

var _engine: GameEngine
var _snapshot: Dictionary
var _selected_tower: int = Types.TowerType.GATLING

@onready var _wave_label: Label = $HUD/WaveLabel
@onready var _gold_label: Label = $HUD/GoldLabel
@onready var _lives_label: Label = $HUD/LivesLabel
@onready var _info_label: Label = $HUD/InfoLabel


func _ready() -> void:
	_engine = GameEngine.new()
	_snapshot = _engine.snapshot()

	# Share engine with HTTP server autoload
	if Engine.has_singleton("HttpServer"):
		pass  # Autoloads don't use has_singleton
	var http := get_node_or_null("/root/HttpServer")
	if http and http.has_method("set_engine"):
		http.set_engine(_engine)


func _process(delta: float) -> void:
	# Clamp delta to avoid physics explosion on lag spikes
	var dt := minf(delta, 0.1)
	_engine.tick(dt)
	_snapshot = _engine.snapshot()
	_update_hud()
	queue_redraw()


func _update_hud() -> void:
	_wave_label.text = "Wave: %d" % _snapshot["wave"]
	_gold_label.text = "Gold: %d" % _snapshot["gold"]
	_lives_label.text = "Lives: %d" % _snapshot["lives"]
	var tower_names := ["GATLING", "SNIPER", "CANNON"]
	var costs := [50, 75, 80]
	_info_label.text = "Tower: %s ($%d) | [1] Gatling [2] Sniper [3] Cannon | Right-click: upgrade" % [
		tower_names[_selected_tower], costs[_selected_tower]]


func _unhandled_input(event: InputEvent) -> void:
	# Tower type selection
	if event is InputEventKey and event.pressed:
		match event.keycode:
			KEY_1:
				_selected_tower = Types.TowerType.GATLING
			KEY_2:
				_selected_tower = Types.TowerType.SNIPER
			KEY_3:
				_selected_tower = Types.TowerType.CANNON

	# Mouse clicks
	if event is InputEventMouseButton and event.pressed:
		var gx := int(event.position.x / TILE_SIZE)
		var gy := int(event.position.y / TILE_SIZE)
		if gx < 0 or gx >= _engine.grid_width or gy < 0 or gy >= _engine.grid_height:
			return
		match event.button_index:
			MOUSE_BUTTON_LEFT:
				_engine.push_event({
					"type": "PlaceTower",
					"x": gx, "y": gy,
					"tower_type": _selected_tower,
				})
			MOUSE_BUTTON_RIGHT:
				_engine.push_event({
					"type": "UpgradeTower",
					"x": gx, "y": gy,
				})


func _draw() -> void:
	_draw_grid()
	_draw_towers()
	_draw_enemies()
	_draw_projectiles()


func _draw_grid() -> void:
	var grid: Array = _snapshot["grid"]
	var gw: int = _snapshot["gridWidth"]
	var gh: int = _snapshot["gridHeight"]
	for y in range(gh):
		for x in range(gw):
			var color: Color
			match grid[y][x]:
				Types.TileType.PATH:
					color = Color(0.8, 0.8, 0.7)
				Types.TileType.BUILDABLE:
					color = Color(0.5, 0.7, 0.5)
				_:
					color = Color(0.3, 0.3, 0.3)
			draw_rect(
				Rect2(x * TILE_SIZE, y * TILE_SIZE, TILE_SIZE - 1.0, TILE_SIZE - 1.0),
				color)


func _draw_towers() -> void:
	for tower in _snapshot["towers"]:
		var level_brighten := 0.15 * (tower["level"] - 1)
		var color: Color
		match tower["tower_type"]:
			Types.TowerType.GATLING:
				color = Color(
					minf(0.2 + level_brighten, 1.0),
					minf(0.4 + level_brighten, 1.0),
					minf(0.9 + level_brighten, 1.0))
			Types.TowerType.SNIPER:
				color = Color(
					minf(0.2 + level_brighten, 1.0),
					minf(0.8 + level_brighten, 1.0),
					minf(0.3 + level_brighten, 1.0))
			Types.TowerType.CANNON:
				color = Color(
					minf(0.9 + level_brighten, 1.0),
					minf(0.5 + level_brighten, 1.0),
					minf(0.1 + level_brighten, 1.0))
			_:
				color = Color.WHITE
		draw_rect(
			Rect2(
				tower["x"] * TILE_SIZE + 4.0,
				tower["y"] * TILE_SIZE + 4.0,
				TILE_SIZE - 8.0, TILE_SIZE - 8.0),
			color)
		# Level indicator dots
		for dot in range(tower["level"]):
			var dot_x: float = tower["x"] * TILE_SIZE + TILE_SIZE / 2.0 \
				+ (dot - (tower["level"] - 1) / 2.0) * 6.0
			var dot_y: float = tower["y"] * TILE_SIZE + TILE_SIZE - 6.0
			draw_circle(Vector2(dot_x, dot_y), 2.5, Color.WHITE)


func _draw_enemies() -> void:
	var path_arr: Array = _snapshot["path"]
	for enemy in _snapshot["enemies"]:
		var pos := _interpolate_path(path_arr, enemy["path_index"])
		draw_circle(
			Vector2(pos.x * TILE_SIZE, pos.y * TILE_SIZE),
			TILE_SIZE * 0.3,
			Color(0.9, 0.2, 0.2))


func _draw_projectiles() -> void:
	for proj in _snapshot["projectiles"]:
		var color := Color(1.0, 0.6, 0.0) if proj["splash_radius"] > 0.0 \
			else Color(1.0, 1.0, 0.0)
		draw_circle(
			Vector2(proj["x"] * TILE_SIZE, proj["y"] * TILE_SIZE),
			3.0, color)


func _interpolate_path(p: Array, index: float) -> Vector2:
	var i := int(index)
	var frac := index - float(i)
	if i + 1 >= p.size():
		var last: Vector2i = p[-1]
		return Vector2(last.x + 0.5, last.y + 0.5)
	var a: Vector2i = p[i]
	var b: Vector2i = p[i + 1]
	return Vector2(
		a.x + (b.x - a.x) * frac + 0.5,
		a.y + (b.y - a.y) * frac + 0.5)
```

**Step 2: Update game.tscn with HUD nodes**

`godot/ui/game.tscn`:
```
[gd_scene load_steps=2 format=3 uid="uid://cg4m7v0h1w0qx"]

[ext_resource type="Script" path="res://ui/game.gd" id="1_game"]

[node name="Game" type="Node2D"]
script = ExtResource("1_game")

[node name="HUD" type="CanvasLayer" parent="."]
layer = 10

[node name="WaveLabel" type="Label" parent="HUD"]
offset_left = 4.0
offset_top = 540.0
offset_right = 150.0
offset_bottom = 560.0
text = "Wave: 1"

[node name="GoldLabel" type="Label" parent="HUD"]
offset_left = 160.0
offset_top = 540.0
offset_right = 300.0
offset_bottom = 560.0
text = "Gold: 150"

[node name="LivesLabel" type="Label" parent="HUD"]
offset_left = 310.0
offset_top = 540.0
offset_right = 450.0
offset_bottom = 560.0
text = "Lives: 10"

[node name="InfoLabel" type="Label" parent="HUD"]
offset_left = 4.0
offset_top = 546.0
offset_right = 720.0
offset_bottom = 564.0
theme_override_font_sizes/font_size = 11
text = "[1] Gatling [2] Sniper [3] Cannon | Right-click: upgrade"
```

**Step 3: Verify it launches**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot`
Expected: Window opens, grid renders, enemies start spawning. Close manually.

If running headless (no display): `godot --path /home/lars/Prosjekter/tower_defence/godot --headless --quit-after 2`
Expected: Exits after 2 seconds without errors.

**Step 4: Commit**

```bash
git add godot/ui/
git commit -m "feat(godot): add game scene with canvas rendering, input, and HUD"
```

---

### Task 10: HTTP Server

**Files:**
- Modify: `godot/server/http_server.gd`

**Step 1: Implement TCPServer-based HTTP server**

`godot/server/http_server.gd`:
```gdscript
extends Node
## TCPServer-based HTTP server autoload.
## Polls for connections in _process(), parses HTTP, routes to handlers.

const PORT := 3001

var _server: TCPServer
var _engine: GameEngine
var _connections: Array[Dictionary] = []  # {peer: StreamPeerTCP, buffer: String}


func _ready() -> void:
	_server = TCPServer.new()
	var err := _server.listen(PORT)
	if err != OK:
		push_error("HTTP server failed to listen on port %d: %s" % [PORT, error_string(err)])
		return
	print("HTTP server listening on http://127.0.0.1:%d" % PORT)


func set_engine(engine: GameEngine) -> void:
	_engine = engine


func _process(_delta: float) -> void:
	if not _server.is_listening():
		return

	# Accept new connections
	while _server.is_connection_available():
		var peer := _server.take_connection()
		_connections.append({"peer": peer, "buffer": ""})

	# Process existing connections
	var completed: Array[int] = []
	for i in range(_connections.size()):
		var conn: Dictionary = _connections[i]
		var peer: StreamPeerTCP = conn["peer"]
		peer.poll()

		if peer.get_status() != StreamPeerTCP.STATUS_CONNECTED:
			completed.append(i)
			continue

		var available := peer.get_available_bytes()
		if available > 0:
			var data := peer.get_data(available)
			if data[0] == OK:
				conn["buffer"] += data[1].get_string_from_utf8()

		# Check if we have a complete HTTP request (ends with double CRLF)
		if "\r\n\r\n" in conn["buffer"]:
			_handle_request(peer, conn["buffer"])
			completed.append(i)

	# Remove completed connections (reverse order)
	completed.sort()
	for i in range(completed.size() - 1, -1, -1):
		_connections.remove_at(completed[i])


func _handle_request(peer: StreamPeerTCP, raw: String) -> void:
	var lines := raw.split("\r\n")
	if lines.size() == 0:
		_send_response(peer, 400, '{"error":"empty request"}')
		return

	var request_line := lines[0].split(" ")
	if request_line.size() < 2:
		_send_response(peer, 400, '{"error":"malformed request"}')
		return

	var method := request_line[0]
	var path := request_line[1]

	# Extract body (after double CRLF)
	var body := ""
	var body_start := raw.find("\r\n\r\n")
	if body_start >= 0:
		body = raw.substr(body_start + 4)

	_route(peer, method, path, body)


func _route(peer: StreamPeerTCP, method: String, path: String, body: String) -> void:
	if _engine == null:
		_send_response(peer, 503, '{"error":"engine not initialized"}')
		return

	if method == "GET" and path == "/state":
		var snap := _engine.snapshot()
		var json := _snapshot_to_json(snap)
		_send_response(peer, 200, json)
	elif method == "POST" and path == "/tower":
		var parsed = JSON.parse_string(body)
		if parsed == null or not parsed is Dictionary:
			_send_response(peer, 400, '{"error":"invalid JSON body"}')
			return
		var tower_type: int = Types.TowerType.GATLING
		if parsed.has("towerType"):
			match parsed["towerType"]:
				"SNIPER":
					tower_type = Types.TowerType.SNIPER
				"CANNON":
					tower_type = Types.TowerType.CANNON
		_engine.push_event({
			"type": "PlaceTower",
			"x": int(parsed.get("x", 0)),
			"y": int(parsed.get("y", 0)),
			"tower_type": tower_type,
		})
		_send_response(peer, 202, "")
	elif method == "POST" and path == "/tower/upgrade":
		var parsed = JSON.parse_string(body)
		if parsed == null or not parsed is Dictionary:
			_send_response(peer, 400, '{"error":"invalid JSON body"}')
			return
		_engine.push_event({
			"type": "UpgradeTower",
			"x": int(parsed.get("x", 0)),
			"y": int(parsed.get("y", 0)),
		})
		_send_response(peer, 202, "")
	else:
		_send_response(peer, 404, '{"error":"not found"}')


func _send_response(peer: StreamPeerTCP, status_code: int, body: String) -> void:
	var status_text := "OK"
	match status_code:
		200: status_text = "OK"
		202: status_text = "Accepted"
		400: status_text = "Bad Request"
		404: status_text = "Not Found"
		503: status_text = "Service Unavailable"

	var content_type := "application/json"
	var response := "HTTP/1.1 %d %s\r\n" % [status_code, status_text]
	response += "Content-Type: %s\r\n" % content_type
	response += "Content-Length: %d\r\n" % body.length()
	response += "Connection: close\r\n"
	response += "Access-Control-Allow-Origin: *\r\n"
	response += "\r\n"
	response += body

	peer.put_data(response.to_utf8_buffer())


func _snapshot_to_json(snap: Dictionary) -> String:
	# Convert to JSON-friendly format with camelCase keys
	var result := {}
	result["gridWidth"] = snap["gridWidth"]
	result["gridHeight"] = snap["gridHeight"]
	result["gold"] = snap["gold"]
	result["lives"] = snap["lives"]
	result["wave"] = snap["wave"]

	# Grid: convert enum ints to strings
	var tile_names := ["PATH", "BUILDABLE", "BLOCKED"]
	var grid_out: Array = []
	for row in snap["grid"]:
		var row_out: Array = []
		for tile in row:
			row_out.append(tile_names[tile])
		grid_out.append(row_out)
	result["grid"] = grid_out

	# Path: convert Vector2i to {x, y}
	var path_out: Array = []
	for pos in snap["path"]:
		path_out.append({"x": pos.x, "y": pos.y})
	result["path"] = path_out

	# Towers
	var tower_type_names := ["GATLING", "SNIPER", "CANNON"]
	var towers_out: Array = []
	for t in snap["towers"]:
		towers_out.append({
			"pos": {"x": t["x"], "y": t["y"]},
			"towerType": tower_type_names[t["tower_type"]],
			"range": t["range"],
			"damage": t["damage"],
			"fireRate": t["fire_rate"],
			"cost": t["cost"],
			"splashRadius": t["splash_radius"],
			"level": t["level"],
		})
	result["towers"] = towers_out

	# Enemies
	var enemies_out: Array = []
	for e in snap["enemies"]:
		enemies_out.append({
			"id": e["id"],
			"pathIndex": e["path_index"],
			"hp": e["hp"],
			"maxHp": e["max_hp"],
			"speed": e["speed"],
		})
	result["enemies"] = enemies_out

	# Projectiles
	var proj_out: Array = []
	for p in snap["projectiles"]:
		proj_out.append({
			"x": p["x"],
			"y": p["y"],
			"targetId": p["target_id"],
			"damage": p["damage"],
			"speed": p["speed"],
			"splashRadius": p["splash_radius"],
		})
	result["projectiles"] = proj_out

	return JSON.stringify(result)
```

**Step 2: Verify it compiles**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot --headless --quit`
Expected: Exits cleanly.

**Step 3: Commit**

```bash
git add godot/server/http_server.gd
git commit -m "feat(godot): add TCPServer HTTP server with REST endpoints"
```

---

### Task 11: OpenAPI Spec

**Files:**
- Create: `godot/server/openapi.yaml`

**Step 1: Write OpenAPI spec**

`godot/server/openapi.yaml` — copy the Kotlin POC's spec as-is since the API surface is identical:

```yaml
openapi: 3.0.3
info:
  title: Tower Defence API
  description: REST API for the Tower Defence game (Godot POC). Provides feature parity with the desktop UI.
  version: 1.0.0
tags:
  - name: game
    description: Tower Defence game operations
paths:
  /state:
    get:
      tags:
        - game
      summary: Get current game state
      description: >-
        Returns a full snapshot of the current game state including grid, towers,
        enemies, projectiles, gold, lives, and wave number.
      operationId: getState
      responses:
        "200":
          description: Current game state snapshot
          content:
            application/json:
              schema:
                $ref: "#/components/schemas/GameSnapshot"
  /tower:
    post:
      tags:
        - game
      summary: Place a tower
      description: >-
        Places a new tower at the specified grid coordinates. The tile must be
        buildable and the player must have enough gold. Cost depends on tower type.
      operationId: placeTower
      requestBody:
        required: true
        content:
          application/json:
            schema:
              $ref: "#/components/schemas/PlaceTowerRequest"
      responses:
        "202":
          description: Tower placement queued
  /tower/upgrade:
    post:
      tags:
        - game
      summary: Upgrade a tower
      description: >-
        Upgrades the tower at the specified grid coordinates. The tower must exist,
        be below max level (3), and the player must have enough gold.
        Upgrade cost is base cost multiplied by current level.
      operationId: upgradeTower
      requestBody:
        required: true
        content:
          application/json:
            schema:
              $ref: "#/components/schemas/UpgradeTowerRequest"
      responses:
        "202":
          description: Tower upgrade queued
components:
  schemas:
    TowerType:
      type: string
      enum:
        - GATLING
        - SNIPER
        - CANNON
    PlaceTowerRequest:
      type: object
      required:
        - x
        - "y"
      properties:
        x:
          type: integer
          description: Grid x coordinate for the tower
        "y":
          type: integer
          description: Grid y coordinate for the tower
        towerType:
          $ref: "#/components/schemas/TowerType"
          description: Type of tower to place (defaults to GATLING)
    UpgradeTowerRequest:
      type: object
      required:
        - x
        - "y"
      properties:
        x:
          type: integer
          description: Grid x coordinate of the tower to upgrade
        "y":
          type: integer
          description: Grid y coordinate of the tower to upgrade
    Position:
      type: object
      properties:
        x:
          type: integer
        "y":
          type: integer
    TileType:
      type: string
      enum:
        - PATH
        - BUILDABLE
        - BLOCKED
    Tower:
      type: object
      properties:
        pos:
          $ref: "#/components/schemas/Position"
        towerType:
          $ref: "#/components/schemas/TowerType"
        range:
          type: number
          format: float
        damage:
          type: number
          format: float
        fireRate:
          type: number
          format: float
        cost:
          type: integer
        splashRadius:
          type: number
          format: float
        level:
          type: integer
    Enemy:
      type: object
      properties:
        id:
          type: integer
          format: int64
        pathIndex:
          type: number
          format: float
        hp:
          type: number
          format: float
        maxHp:
          type: number
          format: float
        speed:
          type: number
          format: float
    Projectile:
      type: object
      properties:
        x:
          type: number
          format: float
        "y":
          type: number
          format: float
        targetId:
          type: integer
          format: int64
        damage:
          type: number
          format: float
        speed:
          type: number
          format: float
        splashRadius:
          type: number
          format: float
    GameSnapshot:
      type: object
      properties:
        grid:
          type: array
          items:
            type: array
            items:
              $ref: "#/components/schemas/TileType"
        path:
          type: array
          items:
            $ref: "#/components/schemas/Position"
        towers:
          type: array
          items:
            $ref: "#/components/schemas/Tower"
        enemies:
          type: array
          items:
            $ref: "#/components/schemas/Enemy"
        projectiles:
          type: array
          items:
            $ref: "#/components/schemas/Projectile"
        gold:
          type: integer
        lives:
          type: integer
        wave:
          type: integer
        gridWidth:
          type: integer
        gridHeight:
          type: integer
```

**Step 2: Commit**

```bash
git add godot/server/openapi.yaml
git commit -m "feat(godot): add OpenAPI 3.0 spec for HTTP endpoints"
```

---

### Task 12: Integration Test and Polish

**Step 1: Run the game**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot`
Expected: Window opens showing the grid. Enemies start spawning and walking after wave delay.

**Step 2: Play-test**

Verify:
- Grid renders with path (light gray), buildable (green-ish), blocked (dark gray) tiles
- Enemies spawn and walk the path as red circles
- Press 1/2/3 to select tower type, left-click a buildable tile to place
- Towers fire projectiles at nearby enemies
- Killing enemies awards gold
- Cannon projectiles show orange and splash nearby enemies
- Right-click a tower to upgrade (max level 3), level dots appear
- Waves auto-advance after clearing
- Death (0 lives) rewinds 10 waves

**Step 3: Test HTTP parity**

```bash
curl http://127.0.0.1:3001/state | python3 -m json.tool
curl -X POST http://127.0.0.1:3001/tower -H 'Content-Type: application/json' -d '{"x": 5, "y": 3}'
curl -X POST http://127.0.0.1:3001/tower -H 'Content-Type: application/json' -d '{"x": 7, "y": 3, "towerType": "CANNON"}'
curl -X POST http://127.0.0.1:3001/tower/upgrade -H 'Content-Type: application/json' -d '{"x": 5, "y": 3}'
curl http://127.0.0.1:3001/state | python3 -m json.tool
```

Expected: JSON responses matching the OpenAPI spec. Towers visible in subsequent `/state` calls.

**Step 4: Run all tests**

Run: `godot --path /home/lars/Prosjekter/tower_defence/godot --headless -s addons/gut/gut_cmdln.gd`
Expected: All tests PASS

**Step 5: Fix any issues found during manual testing**

Address any rendering bugs, input issues, or HTTP parsing edge cases.

**Step 6: Final commit**

```bash
git add godot/
git commit -m "feat(godot): complete Godot 4.6 POC with all features"
```
