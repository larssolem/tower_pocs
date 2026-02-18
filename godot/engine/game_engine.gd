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


func _check_death() -> void:
	if lives == 0:
		wave = wave - 10 if wave > 10 else 1
		lives = 10
		enemies.clear()
		projectiles.clear()
		_enemies_to_spawn = 0
		_wave_delay_timer = 2.0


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


func _move_enemies(dt: float) -> void:
	var path_len := float(path.size())
	var exited: Array[int] = []

	for enemy in enemies:
		enemy["path_index"] += enemy["speed"] * dt
		if enemy["path_index"] >= path_len - 1.0:
			exited.append(enemy["id"])

	for eid in exited:
		for i in range(enemies.size() - 1, -1, -1):
			if enemies[i]["id"] == eid:
				enemies.remove_at(i)
		if lives > 0:
			lives -= 1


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
			var dx: float = epos.x - proj["x"]
			var dy: float = epos.y - proj["y"]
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
				var dx: float = epos.x - hit["impact_x"]
				var dy: float = epos.y - hit["impact_y"]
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
