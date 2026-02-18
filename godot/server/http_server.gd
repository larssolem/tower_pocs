extends Node
## TCPServer-based HTTP server autoload.
## Polls for connections in _process(), parses HTTP, routes to handlers.

const PORT := 3001

var _server: TCPServer
var _engine: GameEngine
var _connections: Array[Dictionary] = []


func _ready() -> void:
	_server = TCPServer.new()
	var err := _server.listen(PORT)
	if err != OK:
		push_error("HTTP server failed to listen on port %d: %s" % [PORT, error_string(err)])
		return
	print("HTTP server listening on http://127.0.0.1:%d" % PORT)
	print("Swagger UI at http://127.0.0.1:%d/swagger" % PORT)


func set_engine(engine: GameEngine) -> void:
	_engine = engine


func _process(_delta: float) -> void:
	if not _server.is_listening():
		return

	while _server.is_connection_available():
		var peer := _server.take_connection()
		_connections.append({"peer": peer, "buffer": ""})

	var completed: Array[int] = []
	for i in range(_connections.size()):
		var conn: Dictionary = _connections[i]
		var peer: StreamPeerTCP = conn["peer"]
		peer.poll()

		if peer.get_status() != StreamPeerTCP.STATUS_CONNECTED:
			completed.append(i)
			continue

		var available := peer.get_available_bytes()
		if available > 0:
			var data := peer.get_data(available)
			if data[0] == OK:
				conn["buffer"] += data[1].get_string_from_utf8()

		if "\r\n\r\n" in conn["buffer"]:
			_handle_request(peer, conn["buffer"])
			completed.append(i)

	completed.sort()
	for i in range(completed.size() - 1, -1, -1):
		_connections.remove_at(completed[i])


func _handle_request(peer: StreamPeerTCP, raw: String) -> void:
	var lines := raw.split("\r\n")
	if lines.size() == 0:
		_send_response(peer, 400, '{"error":"empty request"}')
		return

	var request_line := lines[0].split(" ")
	if request_line.size() < 2:
		_send_response(peer, 400, '{"error":"malformed request"}')
		return

	var method := request_line[0]
	var path := request_line[1]

	var body := ""
	var body_start := raw.find("\r\n\r\n")
	if body_start >= 0:
		body = raw.substr(body_start + 4)

	_route(peer, method, path, body)


func _route(peer: StreamPeerTCP, method: String, path: String, body: String) -> void:
	if method == "GET" and path == "/openapi":
		var yaml := FileAccess.open("res://server/openapi.yaml", FileAccess.READ)
		if yaml == null:
			_send_response(peer, 500, '{"error":"could not read openapi.yaml"}')
			return
		var content := yaml.get_as_text()
		yaml.close()
		_send_response(peer, 200, content, "text/yaml")
		return

	if method == "GET" and path == "/swagger":
		_send_response(peer, 200, _swagger_html(), "text/html")
		return

	if _engine == null:
		_send_response(peer, 503, '{"error":"engine not initialized"}')
		return

	if method == "GET" and path == "/state":
		var snap := _engine.snapshot()
		var json := _snapshot_to_json(snap)
		_send_response(peer, 200, json)
	elif method == "POST" and path == "/tower":
		var parsed = JSON.parse_string(body)
		if parsed == null or not parsed is Dictionary:
			_send_response(peer, 400, '{"error":"invalid JSON body"}')
			return
		var tower_type: int = Types.TowerType.GATLING
		if parsed.has("towerType"):
			match parsed["towerType"]:
				"SNIPER":
					tower_type = Types.TowerType.SNIPER
				"CANNON":
					tower_type = Types.TowerType.CANNON
		_engine.push_event({
			"type": "PlaceTower",
			"x": int(parsed.get("x", 0)),
			"y": int(parsed.get("y", 0)),
			"tower_type": tower_type,
		})
		_send_response(peer, 202, "")
	elif method == "POST" and path == "/tower/upgrade":
		var parsed = JSON.parse_string(body)
		if parsed == null or not parsed is Dictionary:
			_send_response(peer, 400, '{"error":"invalid JSON body"}')
			return
		_engine.push_event({
			"type": "UpgradeTower",
			"x": int(parsed.get("x", 0)),
			"y": int(parsed.get("y", 0)),
		})
		_send_response(peer, 202, "")
	else:
		_send_response(peer, 404, '{"error":"not found"}')


func _send_response(peer: StreamPeerTCP, status_code: int, body: String, content_type: String = "application/json") -> void:
	var status_text := "OK"
	match status_code:
		200: status_text = "OK"
		202: status_text = "Accepted"
		400: status_text = "Bad Request"
		404: status_text = "Not Found"
		500: status_text = "Internal Server Error"
		503: status_text = "Service Unavailable"

	var response := "HTTP/1.1 %d %s\r\n" % [status_code, status_text]
	response += "Content-Type: %s\r\n" % content_type
	response += "Content-Length: %d\r\n" % body.length()
	response += "Connection: close\r\n"
	response += "Access-Control-Allow-Origin: *\r\n"
	response += "\r\n"
	response += body

	peer.put_data(response.to_utf8_buffer())


func _snapshot_to_json(snap: Dictionary) -> String:
	var result := {}
	result["gridWidth"] = snap["gridWidth"]
	result["gridHeight"] = snap["gridHeight"]
	result["gold"] = snap["gold"]
	result["lives"] = snap["lives"]
	result["wave"] = snap["wave"]

	var tile_names := ["PATH", "BUILDABLE", "BLOCKED"]
	var grid_out: Array = []
	for row in snap["grid"]:
		var row_out: Array = []
		for tile in row:
			row_out.append(tile_names[tile])
		grid_out.append(row_out)
	result["grid"] = grid_out

	var path_out: Array = []
	for pos in snap["path"]:
		path_out.append({"x": pos.x, "y": pos.y})
	result["path"] = path_out

	var tower_type_names := ["GATLING", "SNIPER", "CANNON"]
	var towers_out: Array = []
	for t in snap["towers"]:
		towers_out.append({
			"pos": {"x": t["x"], "y": t["y"]},
			"towerType": tower_type_names[t["tower_type"]],
			"range": t["range"],
			"damage": t["damage"],
			"fireRate": t["fire_rate"],
			"cost": t["cost"],
			"splashRadius": t["splash_radius"],
			"level": t["level"],
		})
	result["towers"] = towers_out

	var enemies_out: Array = []
	for e in snap["enemies"]:
		enemies_out.append({
			"id": e["id"],
			"pathIndex": e["path_index"],
			"hp": e["hp"],
			"maxHp": e["max_hp"],
			"speed": e["speed"],
		})
	result["enemies"] = enemies_out

	var proj_out: Array = []
	for p in snap["projectiles"]:
		proj_out.append({
			"x": p["x"],
			"y": p["y"],
			"targetId": p["target_id"],
			"damage": p["damage"],
			"speed": p["speed"],
			"splashRadius": p["splash_radius"],
		})
	result["projectiles"] = proj_out

	return JSON.stringify(result)


func _swagger_html() -> String:
	return '<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<title>Tower Defence API</title>
<link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5/swagger-ui.css">
</head>
<body>
<div id="swagger-ui"></div>
<script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
<script>
SwaggerUIBundle({url:"/openapi",dom_id:"#swagger-ui",presets:[SwaggerUIBundle.presets.apis,SwaggerUIBundle.SwaggerUIStandalonePreset],layout:"BaseLayout"});
</script>
</body>
</html>'
