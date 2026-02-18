# Godot Hybrid Architecture Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build two POCs comparing Godot as a rendering frontend: one using Kotlin/Ktor over WebSocket, one using Rust/gdext GDExtension.

**Architecture:** Shared Godot renderer with swappable state providers. POC 1 communicates via WebSocket JSON at 60Hz. POC 2 calls Rust functions directly via FFI. Both reuse existing engine logic.

**Tech Stack:** Godot 4.6 (GDScript), Kotlin 2.3 + Ktor 3.4 (WebSocket), Rust + gdext 0.4 (GDExtension), Axum 0.8 (optional HTTP)

---

## POC 1: Godot + Kotlin/Ktor (WebSocket)

### Task 1: Scaffold Kotlin server project

**Files:**
- Create: `godot-ws-kotlin/server/build.gradle.kts`
- Create: `godot-ws-kotlin/server/settings.gradle.kts`
- Create: `godot-ws-kotlin/server/gradle.properties`

**Step 1: Create directory structure**

```bash
mkdir -p godot-ws-kotlin/server/src/main/kotlin/engine
mkdir -p godot-ws-kotlin/server/src/main/kotlin/server
mkdir -p godot-ws-kotlin/server/src/test/kotlin
```

**Step 2: Write build.gradle.kts**

```kotlin
plugins {
    kotlin("jvm") version "2.3.0"
    kotlin("plugin.serialization") version "2.3.0"
    application
}

repositories {
    mavenCentral()
}

dependencies {
    // Ktor server + WebSocket
    implementation("io.ktor:ktor-server-netty:3.4.0")
    implementation("io.ktor:ktor-server-websockets:3.4.0")
    implementation("io.ktor:ktor-server-content-negotiation:3.4.0")
    implementation("io.ktor:ktor-serialization-kotlinx-json:3.4.0")
    implementation("org.jetbrains.kotlinx:kotlinx-serialization-json:1.10.0")

    testImplementation(kotlin("test"))
}

application {
    mainClass.set("MainKt")
}

tasks.test {
    useJUnitPlatform()
}
```

**Step 3: Write settings.gradle.kts**

```kotlin
rootProject.name = "tower-defence-ws"
```

**Step 4: Write gradle.properties**

```properties
org.gradle.jvmargs=-Xmx512m
```

**Step 5: Initialize Gradle wrapper**

Run: `cd godot-ws-kotlin/server && gradle wrapper --gradle-version 8.12`
Expected: `gradlew` created

**Step 6: Commit**

```bash
git add godot-ws-kotlin/server/
git commit -m "feat(ws-kotlin): scaffold Kotlin server project with Ktor WebSocket deps"
```

---

### Task 2: Copy Kotlin engine (pure logic)

**Files:**
- Create: `godot-ws-kotlin/server/src/main/kotlin/engine/Types.kt`
- Create: `godot-ws-kotlin/server/src/main/kotlin/engine/PathGenerator.kt`
- Create: `godot-ws-kotlin/server/src/main/kotlin/engine/GameEngine.kt`

**Step 1: Copy engine files**

Copy directly from `kotlin-compose/src/main/kotlin/engine/`:
- `Types.kt` (115 lines) — no changes needed
- `PathGenerator.kt` (90 lines) — no changes needed
- `GameEngine.kt` (282 lines) — no changes needed

```bash
cp kotlin-compose/src/main/kotlin/engine/Types.kt godot-ws-kotlin/server/src/main/kotlin/engine/
cp kotlin-compose/src/main/kotlin/engine/PathGenerator.kt godot-ws-kotlin/server/src/main/kotlin/engine/
cp kotlin-compose/src/main/kotlin/engine/GameEngine.kt godot-ws-kotlin/server/src/main/kotlin/engine/
```

**Step 2: Verify compilation**

Run: `cd godot-ws-kotlin/server && ./gradlew compileKotlin`
Expected: BUILD SUCCESSFUL

**Step 3: Commit**

```bash
git add godot-ws-kotlin/server/src/main/kotlin/engine/
git commit -m "feat(ws-kotlin): copy game engine from kotlin-compose (unchanged)"
```

---

### Task 3: Write engine unit tests

**Files:**
- Create: `godot-ws-kotlin/server/src/test/kotlin/engine/GameEngineTest.kt`

**Step 1: Write basic engine tests**

```kotlin
package engine

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class GameEngineTest {
    @Test
    fun `new engine has valid initial state`() {
        val engine = GameEngine()
        assertTrue(engine.gold >= 100)
        assertTrue(engine.lives > 0)
        assertEquals(1, engine.wave)
        assertTrue(engine.path.size > 10)
        assertTrue(engine.enemies.isEmpty())
        assertTrue(engine.towers.isEmpty())
    }

    @Test
    fun `can place tower on buildable tile`() {
        val engine = GameEngine()
        val buildable = findBuildableTile(engine)
        engine.pushEvent(GameEvent.PlaceTower(buildable.x, buildable.y, TowerType.GATLING))
        engine.tick(0.0f)
        assertEquals(1, engine.towers.size)
    }

    @Test
    fun `cannot place tower on path`() {
        val engine = GameEngine()
        val pathPos = engine.path[5]
        engine.pushEvent(GameEvent.PlaceTower(pathPos.x, pathPos.y, TowerType.GATLING))
        engine.tick(0.0f)
        assertEquals(0, engine.towers.size)
    }

    @Test
    fun `snapshot returns current state`() {
        val engine = GameEngine()
        val snap = engine.snapshot()
        assertEquals(engine.gold, snap.gold)
        assertEquals(engine.wave, snap.wave)
        assertEquals(engine.lives, snap.lives)
        assertEquals(engine.gridWidth, snap.gridWidth)
        assertEquals(engine.gridHeight, snap.gridHeight)
    }

    @Test
    fun `snapshot is serializable to JSON`() {
        val engine = GameEngine()
        val snap = engine.snapshot()
        val json = kotlinx.serialization.json.Json.encodeToString(snap)
        assertTrue(json.contains("\"gold\""))
        assertTrue(json.contains("\"grid\""))
        val decoded = kotlinx.serialization.json.Json.decodeFromString<GameSnapshot>(json)
        assertEquals(snap.gold, decoded.gold)
    }

    private fun findBuildableTile(engine: GameEngine): Position {
        for (y in 0 until engine.gridHeight) {
            for (x in 0 until engine.gridWidth) {
                if (engine.grid[y][x] == TileType.BUILDABLE) {
                    return Position(x, y)
                }
            }
        }
        error("No buildable tile found")
    }
}
```

**Step 2: Run tests**

Run: `cd godot-ws-kotlin/server && ./gradlew test`
Expected: 5 tests PASS

**Step 3: Commit**

```bash
git add godot-ws-kotlin/server/src/test/kotlin/
git commit -m "test(ws-kotlin): add engine unit tests including JSON serialization"
```

---

### Task 4: Implement Ktor server with WebSocket + REST

**Files:**
- Create: `godot-ws-kotlin/server/src/main/kotlin/server/Server.kt`
- Create: `godot-ws-kotlin/server/src/main/kotlin/Main.kt`

**Step 1: Write Server.kt with WebSocket and REST endpoints**

```kotlin
package server

import engine.GameEngine
import engine.GameEvent
import engine.TowerType
import io.ktor.http.*
import io.ktor.serialization.kotlinx.json.*
import io.ktor.server.application.*
import io.ktor.server.plugins.contentnegotiation.*
import io.ktor.server.request.*
import io.ktor.server.response.*
import io.ktor.server.routing.*
import io.ktor.server.websocket.*
import io.ktor.websocket.*
import kotlinx.coroutines.*
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import java.time.Duration

@Serializable
data class PlaceTowerRequest(val x: Int, val y: Int, val towerType: TowerType = TowerType.GATLING)

@Serializable
data class UpgradeTowerRequest(val x: Int, val y: Int)

@Serializable
data class GameAction(val type: String, val x: Int = 0, val y: Int = 0, val towerType: TowerType = TowerType.GATLING)

fun Application.module(engine: GameEngine) {
    install(ContentNegotiation) { json() }
    install(WebSockets) {
        pingPeriod = Duration.ofSeconds(15)
        timeout = Duration.ofSeconds(15)
        maxFrameSize = Long.MAX_VALUE
    }

    routing {
        // REST endpoints (for debugging)
        get("/state") {
            call.respond(engine.snapshot())
        }
        post("/tower") {
            val req = call.receive<PlaceTowerRequest>()
            engine.pushEvent(GameEvent.PlaceTower(req.x, req.y, req.towerType))
            call.respond(HttpStatusCode.Accepted)
        }
        post("/tower/upgrade") {
            val req = call.receive<UpgradeTowerRequest>()
            engine.pushEvent(GameEvent.UpgradeTower(req.x, req.y))
            call.respond(HttpStatusCode.Accepted)
        }

        // WebSocket endpoint
        webSocket("/ws") {
            val json = Json { encodeDefaults = true }

            // Coroutine: push state at 60Hz
            val pushJob = launch {
                while (isActive) {
                    val snapshot = engine.snapshot()
                    val text = json.encodeToString(snapshot)
                    send(Frame.Text(text))
                    delay(16) // ~60Hz
                }
            }

            // Read incoming actions from client
            try {
                for (frame in incoming) {
                    if (frame is Frame.Text) {
                        val text = frame.readText()
                        val action = json.decodeFromString<GameAction>(text)
                        when (action.type) {
                            "place_tower" -> engine.pushEvent(
                                GameEvent.PlaceTower(action.x, action.y, action.towerType)
                            )
                            "upgrade_tower" -> engine.pushEvent(
                                GameEvent.UpgradeTower(action.x, action.y)
                            )
                        }
                    }
                }
            } finally {
                pushJob.cancel()
            }
        }
    }
}
```

**Step 2: Write Main.kt with game loop**

```kotlin
import engine.GameEngine
import io.ktor.server.engine.*
import io.ktor.server.netty.*
import kotlinx.coroutines.*
import server.module

fun main() {
    val engine = GameEngine()

    // Game loop: tick engine at 60Hz in a background coroutine
    val gameScope = CoroutineScope(Dispatchers.Default + SupervisorJob())
    gameScope.launch {
        var lastTime = System.nanoTime()
        while (isActive) {
            val now = System.nanoTime()
            val dt = ((now - lastTime) / 1_000_000_000.0).toFloat().coerceIn(0f, 0.1f)
            lastTime = now
            engine.tick(dt)
            delay(16) // ~60Hz
        }
    }

    // Start Ktor server
    embeddedServer(Netty, port = 8080) {
        module(engine)
    }.start(wait = true)
}
```

**Step 3: Verify compilation**

Run: `cd godot-ws-kotlin/server && ./gradlew compileKotlin`
Expected: BUILD SUCCESSFUL

**Step 4: Commit**

```bash
git add godot-ws-kotlin/server/src/main/kotlin/server/ godot-ws-kotlin/server/src/main/kotlin/Main.kt
git commit -m "feat(ws-kotlin): add Ktor server with WebSocket push and REST endpoints"
```

---

### Task 5: Manual WebSocket smoke test

**Step 1: Start the server**

Run (in background): `cd godot-ws-kotlin/server && ./gradlew run`
Expected: Server starts on port 8080

**Step 2: Test REST endpoint**

Run: `curl -s http://127.0.0.1:8080/state | python3 -m json.tool | head -20`
Expected: JSON with `gold`, `lives`, `wave`, `grid` fields

**Step 3: Test WebSocket with wscat or websocat**

Run: `websocat ws://127.0.0.1:8080/ws --one-message`
Expected: JSON game state

**Step 4: Test placing a tower via WebSocket**

Run: `echo '{"type":"place_tower","x":0,"y":0,"towerType":"GATLING"}' | websocat ws://127.0.0.1:8080/ws`
(Note: may fail if tile not buildable — that's fine, we're testing the protocol)

**Step 5: Stop server and commit**

No code changes — this was a manual verification step.

---

### Task 6: Scaffold Godot client project

**Files:**
- Create: `godot-ws-kotlin/client/project.godot`
- Create: `godot-ws-kotlin/client/scenes/game.tscn`

**Step 1: Create project.godot**

```ini
; Engine configuration file.
; It's best edited using the editor UI and not directly,
; but it can also be edited in any text editor.

[application]

config/name="Tower Defence - WS Kotlin"
run/main_scene="res://scenes/game.tscn"
config/features=PackedStringArray("4.6")

[display]

window/size/viewport_width=720
window/size/viewport_height=564
```

Note: 720 = 20 * 36, 564 = 15 * 36 + 24 (HUD)

**Step 2: Create game.tscn**

```
[gd_scene load_steps=5 format=3 uid="uid://game_scene"]

[ext_resource type="Script" path="res://scripts/game_renderer.gd" id="1"]
[ext_resource type="Script" path="res://scripts/input_handler.gd" id="2"]
[ext_resource type="Script" path="res://scripts/ws_state_provider.gd" id="3"]
[ext_resource type="Script" path="res://scripts/hud.gd" id="4"]

[node name="Game" type="Node2D"]
script = ExtResource("1")

[node name="StateProvider" type="Node" parent="."]
script = ExtResource("3")

[node name="InputHandler" type="Node" parent="."]
script = ExtResource("2")

[node name="HUD" type="Label" parent="."]
offset_left = 4.0
offset_top = 542.0
offset_right = 716.0
offset_bottom = 562.0
script = ExtResource("4")
```

**Step 3: Create directories**

```bash
mkdir -p godot-ws-kotlin/client/scripts
mkdir -p godot-ws-kotlin/client/scenes
```

**Step 4: Commit**

```bash
git add godot-ws-kotlin/client/
git commit -m "feat(ws-kotlin): scaffold Godot client project"
```

---

### Task 7: Implement WebSocket state provider

**Files:**
- Create: `godot-ws-kotlin/client/scripts/ws_state_provider.gd`

**Step 1: Write ws_state_provider.gd**

```gdscript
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
```

**Step 2: Commit**

```bash
git add godot-ws-kotlin/client/scripts/ws_state_provider.gd
git commit -m "feat(ws-kotlin): add WebSocket state provider with reconnect"
```

---

### Task 8: Implement shared game renderer

**Files:**
- Create: `godot-ws-kotlin/client/scripts/game_renderer.gd`

This is the shared rendering code used by both POCs. Draws everything from a Dictionary game state.

**Step 1: Write game_renderer.gd**

```gdscript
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
```

**Step 2: Commit**

```bash
git add godot-ws-kotlin/client/scripts/game_renderer.gd
git commit -m "feat(ws-kotlin): add shared game renderer (grid, towers, enemies, projectiles)"
```

---

### Task 9: Implement input handler and HUD

**Files:**
- Create: `godot-ws-kotlin/client/scripts/input_handler.gd`
- Create: `godot-ws-kotlin/client/scripts/hud.gd`

**Step 1: Write input_handler.gd**

```gdscript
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
```

**Step 2: Write hud.gd**

```gdscript
extends Label

@onready var state_provider: Node = get_parent().get_node("StateProvider")
@onready var input_handler: Node = get_parent().get_node("InputHandler")


func _ready() -> void:
	state_provider.state_updated.connect(_on_state_updated)


func _on_state_updated(state: Dictionary) -> void:
	var tower_name := input_handler.get_selected_tower_name()
	var tower_cost := input_handler.get_selected_tower_cost()
	text = "Wave: %d | Gold: %d | Lives: %d | Tower: %s ($%d) | [1] Gatling [2] Sniper [3] Cannon | Right-click upgrade" % [
		state.get("wave", 0),
		state.get("gold", 0),
		state.get("lives", 0),
		tower_name,
		tower_cost,
	]
```

**Step 3: Commit**

```bash
git add godot-ws-kotlin/client/scripts/input_handler.gd godot-ws-kotlin/client/scripts/hud.gd
git commit -m "feat(ws-kotlin): add input handler (tower select, place, upgrade) and HUD"
```

---

### Task 10: Integration test — run POC 1

**Step 1: Start Kotlin server**

Run (in terminal 1): `cd godot-ws-kotlin/server && ./gradlew run`
Expected: "Ktor server started" on port 8080

**Step 2: Open Godot project**

Run (in terminal 2): `godot --path godot-ws-kotlin/client`
Expected: Game window opens, grid renders, enemies move, towers can be placed

**Step 3: Verify checklist**

- [ ] Grid renders with correct colors (grey=blocked, green=buildable, tan=path)
- [ ] Enemies spawn and move along path (red circles)
- [ ] Left-click places a tower (blue/green/orange rectangle)
- [ ] Right-click upgrades a tower (level dots appear)
- [ ] Number keys 1/2/3 switch tower type
- [ ] HUD shows wave, gold, lives, selected tower
- [ ] Projectiles fire at enemies (yellow/orange dots)
- [ ] Waves auto-advance
- [ ] Death rewind works (lives hit 0 → rewind 10 waves)
- [ ] `curl http://127.0.0.1:8080/state` returns JSON while game runs

**Step 4: Commit any fixes**

```bash
git add -A godot-ws-kotlin/
git commit -m "fix(ws-kotlin): integration fixes from end-to-end testing"
```

---

## POC 2: Godot + Rust/gdext (GDExtension)

### Task 11: Scaffold Rust gdext crate

**Files:**
- Create: `godot-gdext-rust/rust/Cargo.toml`
- Create: `godot-gdext-rust/rust/src/lib.rs`

**Step 1: Create directory structure**

```bash
mkdir -p godot-gdext-rust/rust/src/engine
mkdir -p godot-gdext-rust/godot/scripts
mkdir -p godot-gdext-rust/godot/scenes
```

**Step 2: Write Cargo.toml**

```toml
[package]
name = "tower-defence-gdext"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
godot = "0.4"
rand = "0.8"
serde = { version = "1", features = ["derive"] }
serde_json = "1"

# Optional HTTP server
axum = { version = "0.8", optional = true }
tokio = { version = "1", features = ["full"], optional = true }

[features]
default = ["http-server"]
http-server = ["axum", "tokio"]
```

**Step 3: Write lib.rs (extension entry point)**

```rust
mod engine;
mod game_engine_ext;

#[cfg(feature = "http-server")]
mod http_server;

use godot::prelude::*;

struct TowerDefenceExtension;

#[gdextension]
unsafe impl ExtensionLibrary for TowerDefenceExtension {}
```

**Step 4: Verify it compiles (will fail until engine module exists — that's expected)**

This step is just to verify the Cargo.toml is valid:
Run: `cd godot-gdext-rust/rust && cargo check 2>&1 | head -5`
Expected: Error about missing modules (not dependency errors)

**Step 5: Commit**

```bash
git add godot-gdext-rust/rust/Cargo.toml godot-gdext-rust/rust/src/lib.rs
git commit -m "feat(gdext-rust): scaffold Rust gdext crate with Cargo.toml"
```

---

### Task 12: Copy pure Rust engine

**Files:**
- Create: `godot-gdext-rust/rust/src/engine/mod.rs`
- Create: `godot-gdext-rust/rust/src/engine/types.rs`
- Create: `godot-gdext-rust/rust/src/engine/path.rs`
- Create: `godot-gdext-rust/rust/src/engine/game.rs`

**Step 1: Copy engine files from rust-iced**

```bash
cp rust-iced/src/engine/mod.rs godot-gdext-rust/rust/src/engine/
cp rust-iced/src/engine/types.rs godot-gdext-rust/rust/src/engine/
cp rust-iced/src/engine/path.rs godot-gdext-rust/rust/src/engine/
cp rust-iced/src/engine/game.rs godot-gdext-rust/rust/src/engine/
```

The engine module is pure Rust with no Bevy dependency — only `serde`, `rand`, and stdlib. It should compile without changes.

**Step 2: Remove any Bevy-specific derives if present**

Check `types.rs` for any `bevy` imports. The Rust engine should only depend on `serde` and `rand`. Remove any `utoipa`/`ToSchema` derives (those were for the HTTP server's OpenAPI docs).

**Step 3: Verify compilation**

Run: `cd godot-gdext-rust/rust && cargo check`
Expected: Compiles (may have warnings about unused game_engine_ext module)

**Step 4: Run engine tests**

Run: `cd godot-gdext-rust/rust && cargo test`
Expected: All engine tests pass (the tests are inline in `game.rs`)

**Step 5: Commit**

```bash
git add godot-gdext-rust/rust/src/engine/
git commit -m "feat(gdext-rust): copy pure Rust engine from rust-iced"
```

---

### Task 13: Implement GodotClass wrapper

**Files:**
- Create: `godot-gdext-rust/rust/src/game_engine_ext.rs`

This is the thin FFI layer that exposes the pure Rust engine to GDScript.

**Step 1: Write game_engine_ext.rs**

```rust
use godot::prelude::*;
use godot::classes::INode;

use crate::engine::game::GameEngine;
use crate::engine::types::*;

#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct GameEngineExt {
    base: Base<Node>,
    #[var]
    initialized: bool,
    engine: Option<GameEngine>,
}

#[godot_api]
impl INode for GameEngineExt {
    fn ready(&mut self) {
        let engine = GameEngine::new();
        self.engine = Some(engine);
        self.initialized = true;
        godot_print!("GameEngineExt: engine initialized");
    }
}

#[godot_api]
impl GameEngineExt {
    #[func]
    fn tick(&mut self, delta: f64) {
        if let Some(engine) = &mut self.engine {
            engine.tick(delta as f32);
        }
    }

    #[func]
    fn place_tower(&mut self, x: i32, y: i32, tower_type: GString) -> bool {
        let Some(engine) = &mut self.engine else { return false };
        let tt = match tower_type.to_string().as_str() {
            "GATLING" => TowerType::Gatling,
            "SNIPER" => TowerType::Sniper,
            "CANNON" => TowerType::Cannon,
            _ => return false,
        };
        engine.push_event(GameEvent::PlaceTower {
            x: x as usize,
            y: y as usize,
            tower_type: tt,
        });
        true
    }

    #[func]
    fn upgrade_tower(&mut self, x: i32, y: i32) -> bool {
        let Some(engine) = &mut self.engine else { return false };
        engine.push_event(GameEvent::UpgradeTower {
            x: x as usize,
            y: y as usize,
        });
        true
    }

    #[func]
    fn get_state(&self) -> GString {
        let Some(engine) = &self.engine else {
            return GString::from("{}");
        };
        let snapshot = engine.snapshot();
        match serde_json::to_string(&snapshot) {
            Ok(json) => GString::from(json),
            Err(_) => GString::from("{}"),
        }
    }

    #[func]
    fn get_gold(&self) -> i32 {
        self.engine.as_ref().map_or(0, |e| e.gold as i32)
    }

    #[func]
    fn get_lives(&self) -> i32 {
        self.engine.as_ref().map_or(0, |e| e.lives as i32)
    }

    #[func]
    fn get_wave(&self) -> i32 {
        self.engine.as_ref().map_or(0, |e| e.wave as i32)
    }
}
```

Note: `get_state()` returns JSON as a GString. This is the simplest approach — Godot can parse it with `JSON.parse_string()`. An alternative would be returning a Godot Dictionary directly, but that requires more marshalling code and we want to compare approaches fairly (both POCs parse JSON for rendering).

**Step 2: Verify compilation**

Run: `cd godot-gdext-rust/rust && cargo build`
Expected: BUILD SUCCESSFUL, produces `target/debug/libtower_defence_gdext.so` (Linux)

**Step 3: Commit**

```bash
git add godot-gdext-rust/rust/src/game_engine_ext.rs
git commit -m "feat(gdext-rust): add GodotClass wrapper exposing engine to GDScript"
```

---

### Task 14: Set up Godot project with .gdextension

**Files:**
- Create: `godot-gdext-rust/godot/project.godot`
- Create: `godot-gdext-rust/godot/tower_defence.gdextension`
- Create: `godot-gdext-rust/godot/scenes/game.tscn`

**Step 1: Write project.godot**

```ini
; Engine configuration file.

[application]

config/name="Tower Defence - GDExt Rust"
run/main_scene="res://scenes/game.tscn"
config/features=PackedStringArray("4.6")

[display]

window/size/viewport_width=720
window/size/viewport_height=564
```

**Step 2: Write tower_defence.gdextension**

```ini
[configuration]
entry_symbol = "gdext_rust_init"
compatibility_minimum = 4.2
reloadable = true

[libraries]
linux.debug.x86_64 = "res://../rust/target/debug/libtower_defence_gdext.so"
linux.release.x86_64 = "res://../rust/target/release/libtower_defence_gdext.so"
windows.debug.x86_64 = "res://../rust/target/debug/tower_defence_gdext.dll"
windows.release.x86_64 = "res://../rust/target/release/tower_defence_gdext.dll"
macos.debug = "res://../rust/target/debug/libtower_defence_gdext.dylib"
macos.release = "res://../rust/target/release/libtower_defence_gdext.dylib"
```

**Step 3: Write game.tscn**

```
[gd_scene load_steps=5 format=3 uid="uid://gdext_game_scene"]

[ext_resource type="Script" path="res://scripts/game_renderer.gd" id="1"]
[ext_resource type="Script" path="res://scripts/input_handler.gd" id="2"]
[ext_resource type="Script" path="res://scripts/native_state_provider.gd" id="3"]
[ext_resource type="Script" path="res://scripts/hud.gd" id="4"]

[node name="Game" type="Node2D"]
script = ExtResource("1")

[node name="StateProvider" type="Node" parent="."]
script = ExtResource("3")

[node name="InputHandler" type="Node" parent="."]
script = ExtResource("2")

[node name="HUD" type="Label" parent="."]
offset_left = 4.0
offset_top = 542.0
offset_right = 716.0
offset_bottom = 562.0
script = ExtResource("4")
```

**Step 4: Commit**

```bash
git add godot-gdext-rust/godot/project.godot godot-gdext-rust/godot/tower_defence.gdextension godot-gdext-rust/godot/scenes/
git commit -m "feat(gdext-rust): set up Godot project with .gdextension pointing to Rust lib"
```

---

### Task 15: Implement native state provider

**Files:**
- Create: `godot-gdext-rust/godot/scripts/native_state_provider.gd`

This is the GDExtension equivalent of the WebSocket state provider. Instead of receiving JSON over the network, it calls the Rust engine directly.

**Step 1: Write native_state_provider.gd**

```gdscript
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
```

**Step 2: Copy shared scripts from POC 1**

The renderer, input handler, and HUD are identical:

```bash
cp godot-ws-kotlin/client/scripts/game_renderer.gd godot-gdext-rust/godot/scripts/
cp godot-ws-kotlin/client/scripts/input_handler.gd godot-gdext-rust/godot/scripts/
cp godot-ws-kotlin/client/scripts/hud.gd godot-gdext-rust/godot/scripts/
```

**Step 3: Commit**

```bash
git add godot-gdext-rust/godot/scripts/
git commit -m "feat(gdext-rust): add native state provider and shared renderer scripts"
```

---

### Task 16: Optional HTTP server via Axum

**Files:**
- Create: `godot-gdext-rust/rust/src/http_server.rs`

**Step 1: Write http_server.rs**

```rust
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;

use crate::engine::game::GameEngine;
use crate::engine::types::{GameEvent, GameSnapshot, TowerType};

type SharedEngine = Arc<Mutex<GameEngine>>;

#[derive(Deserialize)]
pub struct PlaceTowerRequest {
    pub x: usize,
    pub y: usize,
    pub tower_type: TowerType,
}

#[derive(Deserialize)]
pub struct UpgradeTowerRequest {
    pub x: usize,
    pub y: usize,
}

async fn get_state(State(engine): State<SharedEngine>) -> Json<GameSnapshot> {
    let engine = engine.lock().unwrap();
    Json(engine.snapshot())
}

async fn place_tower(
    State(engine): State<SharedEngine>,
    Json(req): Json<PlaceTowerRequest>,
) -> StatusCode {
    let mut engine = engine.lock().unwrap();
    engine.push_event(GameEvent::PlaceTower {
        x: req.x,
        y: req.y,
        tower_type: req.tower_type,
    });
    StatusCode::ACCEPTED
}

async fn upgrade_tower(
    State(engine): State<SharedEngine>,
    Json(req): Json<UpgradeTowerRequest>,
) -> StatusCode {
    let mut engine = engine.lock().unwrap();
    engine.push_event(GameEvent::UpgradeTower { x: req.x, y: req.y });
    StatusCode::ACCEPTED
}

pub async fn run_server(engine: SharedEngine) {
    let app = Router::new()
        .route("/state", get(get_state))
        .route("/tower", post(place_tower))
        .route("/tower/upgrade", post(upgrade_tower))
        .with_state(engine);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001")
        .await
        .expect("failed to bind HTTP server");
    println!("HTTP server listening on http://127.0.0.1:3001");
    axum::serve(listener, app).await.expect("server error");
}
```

Note: The GDExtension wrapper would need to be modified to optionally start this server. For the POC, this is a secondary feature — the primary interface is the direct FFI calls. We can add an `#[func] fn start_http_server()` method later if needed.

**Step 2: Build with http-server feature**

Run: `cd godot-gdext-rust/rust && cargo build --features http-server`
Expected: Compiles (the server module exists but isn't called yet)

**Step 3: Commit**

```bash
git add godot-gdext-rust/rust/src/http_server.rs
git commit -m "feat(gdext-rust): add optional Axum HTTP server for debugging"
```

---

### Task 17: Build and integration test — run POC 2

**Step 1: Build Rust library (release for performance testing)**

Run: `cd godot-gdext-rust/rust && cargo build --release`
Expected: `target/release/libtower_defence_gdext.so` exists

**Step 2: Open Godot project**

Run: `godot --path godot-gdext-rust/godot`
Expected: Game window opens, `GameEngineExt` class available in editor

**Step 3: Verify checklist (same as POC 1)**

- [ ] Grid renders with correct colors
- [ ] Enemies spawn and move along path
- [ ] Left-click places a tower
- [ ] Right-click upgrades a tower
- [ ] Number keys 1/2/3 switch tower type
- [ ] HUD shows wave, gold, lives, selected tower
- [ ] Projectiles fire at enemies
- [ ] Waves auto-advance
- [ ] Death rewind works
- [ ] No visible lag or frame drops

**Step 4: Commit any fixes**

```bash
git add -A godot-gdext-rust/
git commit -m "fix(gdext-rust): integration fixes from end-to-end testing"
```

---

## Task 18: Comparison measurements

After both POCs are working, measure and document:

**Step 1: Count lines of code**

```bash
# POC 1: WebSocket
find godot-ws-kotlin/ -name '*.kt' -o -name '*.gd' | xargs wc -l
# POC 2: GDExtension
find godot-gdext-rust/ -name '*.rs' -o -name '*.gd' | xargs wc -l
```

**Step 2: Measure frame times**

In each Godot project, add to `_process()`:
```gdscript
if Engine.get_frames_drawn() % 300 == 0:
    print("FPS: ", Engine.get_frames_per_second())
```

**Step 3: Document results in comparison doc**

Update `docs/plans/2026-02-14-godot-hybrid-design.md` with measured results for each criterion in the comparison table.

**Step 4: Commit**

```bash
git add docs/
git commit -m "docs: add comparison measurements for WebSocket vs GDExtension POCs"
```
