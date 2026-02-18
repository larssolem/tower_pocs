extends Node

signal state_updated(state: Dictionary)

var socket := WebSocketPeer.new()
var game_state: Dictionary = {}
var _connected := false

@export var server_url := "ws://127.0.0.1:8080/ws"


func _ready() -> void:
	socket.inbound_buffer_size = 1048576
	socket.outbound_buffer_size = 1048576
	socket.max_queued_packets = 8192
	socket.connect_to_url(server_url)


func _process(_delta: float) -> void:
	socket.poll()
	var state := socket.get_ready_state()

	if state == WebSocketPeer.STATE_OPEN:
		if not _connected:
			_connected = true
			print("WebSocket connected to ", server_url)
		while socket.get_available_packet_count() > 0:
			var json_str := socket.get_packet().get_string_from_utf8()
			var parsed = JSON.parse_string(json_str)
			if parsed is Dictionary:
				game_state = parsed
				state_updated.emit(game_state)
	elif state == WebSocketPeer.STATE_CLOSED:
		if _connected:
			_connected = false
			print("WebSocket closed: ", socket.get_close_code(), " ", socket.get_close_reason())
			# Reconnect after 2 seconds
			await get_tree().create_timer(2.0).timeout
			socket = WebSocketPeer.new()
			socket.inbound_buffer_size = 1048576
			socket.outbound_buffer_size = 1048576
			socket.max_queued_packets = 8192
			socket.connect_to_url(server_url)


func place_tower(x: int, y: int, tower_type: String) -> void:
	if socket.get_ready_state() == WebSocketPeer.STATE_OPEN:
		var action := JSON.stringify({
			"type": "place_tower",
			"x": x,
			"y": y,
			"towerType": tower_type,
		})
		socket.send(action.to_utf8_buffer(), WebSocketPeer.WRITE_MODE_TEXT)


func upgrade_tower(x: int, y: int) -> void:
	if socket.get_ready_state() == WebSocketPeer.STATE_OPEN:
		var action := JSON.stringify({
			"type": "upgrade_tower",
			"x": x,
			"y": y,
		})
		socket.send(action.to_utf8_buffer(), WebSocketPeer.WRITE_MODE_TEXT)
