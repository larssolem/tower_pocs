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
	engine.gold = 50
	var buildable := _find_buildable_tile(engine)
	engine.push_event({"type": "PlaceTower", "x": buildable.x, "y": buildable.y,
		"tower_type": Types.TowerType.GATLING})
	engine.tick(0.0)

	engine.gold = 0
	engine.push_event({"type": "UpgradeTower", "x": buildable.x, "y": buildable.y})
	engine.tick(0.0)

	assert_eq(engine.towers[0]["level"], 1, "Should stay level 1")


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
