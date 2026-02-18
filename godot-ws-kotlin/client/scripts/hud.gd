extends Label

@onready var state_provider: Node = get_parent().get_node("StateProvider")
@onready var input_handler: Node = get_parent().get_node("InputHandler")


func _ready() -> void:
	state_provider.state_updated.connect(_on_state_updated)


func _on_state_updated(state: Dictionary) -> void:
	var tower_name: String = input_handler.get_selected_tower_name()
	var tower_cost: int = input_handler.get_selected_tower_cost()
	text = "Wave: %d | Gold: %d | Lives: %d | Tower: %s ($%d) | [1] Gatling [2] Sniper [3] Cannon | Right-click upgrade" % [
		state.get("wave", 0),
		state.get("gold", 0),
		state.get("lives", 0),
		tower_name,
		tower_cost,
	]
