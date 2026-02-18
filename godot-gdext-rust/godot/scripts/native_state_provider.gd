extends Node

signal state_updated(state: Dictionary)

var game_state: Dictionary = {}
var _engine: GameEngineExt


func _ready() -> void:
	_engine = GameEngineExt.new()
	add_child(_engine)


func _process(delta: float) -> void:
	_engine.tick(delta)
	var json_str: String = _engine.get_state()
	var parsed = JSON.parse_string(json_str)
	if parsed is Dictionary:
		game_state = parsed
		state_updated.emit(game_state)


func place_tower(x: int, y: int, tower_type: String) -> void:
	_engine.place_tower(x, y, tower_type)


func upgrade_tower(x: int, y: int) -> void:
	_engine.upgrade_tower(x, y)
