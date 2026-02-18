extends Node

const TILE_SIZE := 36.0
const GRID_WIDTH := 20
const GRID_HEIGHT := 15
const TOWER_TYPES := ["GATLING", "SNIPER", "CANNON"]
const TOWER_COSTS := {"GATLING": 50, "SNIPER": 75, "CANNON": 80}

var selected_tower_idx := 0

@onready var state_provider: Node = get_parent().get_node("StateProvider")


func _unhandled_input(event: InputEvent) -> void:
	# Tower selection with number keys
	if event is InputEventKey and event.pressed:
		match event.keycode:
			KEY_1: selected_tower_idx = 0
			KEY_2: selected_tower_idx = 1
			KEY_3: selected_tower_idx = 2

	# Mouse click for tower placement / upgrade
	if event is InputEventMouseButton and event.pressed:
		var gx := int(event.position.x / TILE_SIZE)
		var gy := int(event.position.y / TILE_SIZE)
		if gx < 0 or gx >= GRID_WIDTH or gy < 0 or gy >= GRID_HEIGHT:
			return

		if event.button_index == MOUSE_BUTTON_LEFT:
			state_provider.place_tower(gx, gy, TOWER_TYPES[selected_tower_idx])
		elif event.button_index == MOUSE_BUTTON_RIGHT:
			state_provider.upgrade_tower(gx, gy)


func get_selected_tower_name() -> String:
	return TOWER_TYPES[selected_tower_idx]


func get_selected_tower_cost() -> int:
	return TOWER_COSTS[TOWER_TYPES[selected_tower_idx]]
