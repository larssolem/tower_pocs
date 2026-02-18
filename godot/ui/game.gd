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
	var http := get_node_or_null("/root/HttpServer")
	if http and http.has_method("set_engine"):
		http.set_engine(_engine)


func _process(delta: float) -> void:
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
	if event is InputEventKey and event.pressed:
		match event.keycode:
			KEY_1:
				_selected_tower = Types.TowerType.GATLING
			KEY_2:
				_selected_tower = Types.TowerType.SNIPER
			KEY_3:
				_selected_tower = Types.TowerType.CANNON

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
		var level_brighten: float = 0.15 * (tower["level"] - 1)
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
