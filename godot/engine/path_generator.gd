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

	# Unreachable, but satisfies the static return-type checker.
	return []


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

	var deltas: Array[Vector2i] = [Vector2i(-1, 0), Vector2i(1, 0), Vector2i(0, -1), Vector2i(0, 1)]
	for pos in path:
		for d in deltas:
			var n: Vector2i = pos + d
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
