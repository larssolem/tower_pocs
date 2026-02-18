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
