extends Node2D

const TILE_SIZE := 36.0
const GRID_WIDTH := 20
const GRID_HEIGHT := 15

@onready var state_provider: Node = $StateProvider


func _ready() -> void:
	state_provider.state_updated.connect(_on_state_updated)


func _on_state_updated(_state: Dictionary) -> void:
	queue_redraw()


func _draw() -> void:
	var state: Dictionary = state_provider.game_state
	if state.is_empty():
		return

	_draw_grid(state)
	_draw_towers(state)
	_draw_enemies(state)
	_draw_projectiles(state)


func _draw_grid(state: Dictionary) -> void:
	var grid: Array = state.get("grid", [])
	for y in range(grid.size()):
		var row: Array = grid[y]
		for x in range(row.size()):
			var tile: String = row[x]
			var color: Color
			match tile:
				"PATH":
					color = Color(0.8, 0.8, 0.7)
				"BUILDABLE":
					color = Color(0.5, 0.7, 0.5)
				_:
					color = Color(0.3, 0.3, 0.3)
			draw_rect(Rect2(x * TILE_SIZE, y * TILE_SIZE, TILE_SIZE - 1, TILE_SIZE - 1), color)


func _draw_towers(state: Dictionary) -> void:
	var towers: Array = state.get("towers", [])
	for tower in towers:
		var pos: Dictionary = tower["pos"]
		var tower_type: String = tower["towerType"]
		var level: int = tower.get("level", 1)
		var level_brighten := 0.15 * (level - 1)

		var color: Color
		match tower_type:
			"GATLING":
				color = Color(
					minf(0.2 + level_brighten, 1.0),
					minf(0.4 + level_brighten, 1.0),
					minf(0.9 + level_brighten, 1.0))
			"SNIPER":
				color = Color(
					minf(0.2 + level_brighten, 1.0),
					minf(0.8 + level_brighten, 1.0),
					minf(0.3 + level_brighten, 1.0))
			"CANNON":
				color = Color(
					minf(0.9 + level_brighten, 1.0),
					minf(0.5 + level_brighten, 1.0),
					minf(0.1 + level_brighten, 1.0))
			_:
				color = Color.WHITE

		draw_rect(
			Rect2(pos["x"] * TILE_SIZE + 4, pos["y"] * TILE_SIZE + 4,
				TILE_SIZE - 8, TILE_SIZE - 8),
			color)

		# Level indicator dots
		for dot in range(level):
			var dot_x: float = pos["x"] * TILE_SIZE + TILE_SIZE / 2.0 + (dot - (level - 1) / 2.0) * 6.0
			var dot_y: float = pos["y"] * TILE_SIZE + TILE_SIZE - 6.0
			draw_circle(Vector2(dot_x, dot_y), 2.5, Color.WHITE)


func _draw_enemies(state: Dictionary) -> void:
	var enemies: Array = state.get("enemies", [])
	var path: Array = state.get("path", [])
	if path.is_empty():
		return

	for enemy in enemies:
		var pos := _interpolate_path(path, enemy["pathIndex"])
		draw_circle(pos * TILE_SIZE, TILE_SIZE * 0.3, Color(0.9, 0.2, 0.2))


func _draw_projectiles(state: Dictionary) -> void:
	var projectiles: Array = state.get("projectiles", [])
	for proj in projectiles:
		var color: Color
		if proj.get("splashRadius", 0.0) > 0.0:
			color = Color(1.0, 0.6, 0.0)
		else:
			color = Color(1.0, 1.0, 0.0)
		draw_circle(Vector2(proj["x"] * TILE_SIZE, proj["y"] * TILE_SIZE), 3.0, color)


func _interpolate_path(path: Array, index: float) -> Vector2:
	var i := int(index)
	var frac := index - i

	if i + 1 >= path.size():
		var p: Dictionary = path[path.size() - 1]
		return Vector2(p["x"] + 0.5, p["y"] + 0.5)

	var a: Dictionary = path[i]
	var b: Dictionary = path[i + 1]
	var x: float = a["x"] + (b["x"] - a["x"]) * frac + 0.5
	var y: float = a["y"] + (b["y"] - a["y"]) * frac + 0.5
	return Vector2(x, y)
