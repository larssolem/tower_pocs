# Godot Hybrid Architecture: WebSocket vs GDExtension

## Goal

Compare two approaches for using Godot 4.6 as a rendering frontend with an external game engine:

1. **POC 1: WebSocket** — Godot + Kotlin/Ktor backend, communicating over WebSocket
2. **POC 2: GDExtension** — Godot + Rust engine compiled as a native GDExtension via gdext

Both POCs share the same Godot rendering layer and implement the full game spec from `2026-02-13-tower-defence-design.md`.

## Architecture Overview

```
POC 1 (WebSocket):                    POC 2 (GDExtension):

┌──────────────┐  WebSocket  ┌─────┐  ┌──────────────────────────┐
│ Godot 4.6    │◄───────────►│Ktor │  │ Godot 4.6                │
│ (GDScript)   │  localhost  │ WS  │  │ ┌──────────────────────┐ │
│              │             │     │  │ │ Rust GDExtension     │ │
│ Renderer     │             │ +   │  │ │ (game engine)        │ │
│ Input        │             │Kotlin│  │ └──────────────────────┘ │
│ HUD          │             │Engine│  │ Renderer / Input / HUD   │
└──────────────┘             └─────┘  └──────────────────────────┘
```

## Shared Godot Frontend

Both POCs use identical rendering, input handling, and HUD code. The difference is where game state comes from:

```
Godot Scene
├── GameRenderer.gd    (shared — draws grid, enemies, towers, projectiles, HUD)
├── InputHandler.gd    (shared — click detection → tower placement actions)
└── StateProvider       (swappable per POC)
    ├── WebSocketStateProvider.gd   (POC 1 — receives JSON over WebSocket)
    └── NativeStateProvider.gd      (POC 2 — calls Rust singleton via FFI)
```

The state provider abstraction exposes:
- `get_state() -> Dictionary` — current game snapshot
- `place_tower(x: int, y: int, type: String)` — send action to engine
- `sell_tower(tower_id: int)` — send action to engine
- `upgrade_tower(tower_id: int)` — send action to engine
- `signal state_updated` — emitted when new state is available

## POC 1: Godot + Kotlin/Ktor (WebSocket)

### Directory Structure

```
godot-ws-kotlin/
├── server/
│   ├── build.gradle.kts
│   └── src/main/kotlin/
│       ├── Main.kt
│       ├── engine/
│       │   ├── GameEngine.kt        # Copied from kotlin-compose/
│       │   ├── PathGenerator.kt
│       │   └── Types.kt
│       └── server/
│           └── Server.kt            # Ktor: WebSocket + REST endpoints
└── client/
    ├── project.godot
    ├── scenes/game.tscn
    └── scripts/
        ├── game_renderer.gd
        ├── input_handler.gd
        └── ws_state_provider.gd
```

### Communication Protocol

**Server → Client (push, 60 ticks/sec):**
- Full game state as JSON text frame over WebSocket
- Payload: ~8-10 KB per tick (grid, enemies, towers, projectiles, scalars)
- Total bandwidth: ~600 KB/sec on localhost (trivial)

**Client → Server (event-driven):**
- Player actions as JSON text frames:
  ```json
  {"type": "place_tower", "x": 5, "y": 3, "tower_type": "gatling"}
  {"type": "sell_tower", "tower_id": 42}
  {"type": "upgrade_tower", "tower_id": 7}
  ```

**REST endpoints preserved** for debugging:
- `GET /state` — current game snapshot
- `POST /tower` — place a tower
- `GET /swagger` — OpenAPI spec

### Server Architecture

Ktor application with:
1. WebSocket endpoint at `/ws` — pushes state every tick, receives actions
2. REST endpoints at `/state`, `/tower` — for curl/Postman debugging
3. Game loop as a Kotlin coroutine running at 60 ticks/sec
4. Engine state shared via `Mutex<GameEngine>` between WS handler and game loop

### Godot Client

```gdscript
# ws_state_provider.gd
extends Node

signal state_updated

var socket = WebSocketPeer.new()
var game_state: Dictionary = {}

func _ready():
    socket.inbound_buffer_size = 1048576   # 1 MB
    socket.max_queued_packets = 8192
    socket.connect_to_url("ws://127.0.0.1:8080/ws")

func _process(_delta):
    socket.poll()
    if socket.get_ready_state() == WebSocketPeer.STATE_OPEN:
        while socket.get_available_packet_count() > 0:
            var json = socket.get_packet().get_string_from_utf8()
            game_state = JSON.parse_string(json)
        state_updated.emit()

func place_tower(x: int, y: int, type: String):
    var action = JSON.stringify({"type": "place_tower", "x": x, "y": y, "tower_type": type})
    socket.send(action.to_utf8_buffer(), WebSocketPeer.WRITE_MODE_TEXT)
```

### Kotlin Engine Reuse

The game engine from `kotlin-compose/src/main/kotlin/engine/` is pure logic with no LibGDX dependency. It transfers directly with minimal changes (remove LibGDX-specific imports if any).

## POC 2: Godot + Rust/gdext (GDExtension)

### Directory Structure

```
godot-gdext-rust/
├── rust/
│   ├── Cargo.toml                   # crate-type = ["cdylib"], depends on godot = "0.4"
│   └── src/
│       ├── lib.rs                   # ExtensionLibrary init
│       ├── game_engine_ext.rs       # #[derive(GodotClass)] wrapper
│       ├── engine/
│       │   ├── mod.rs
│       │   ├── game.rs              # Pure Rust game logic (from rust-iced/)
│       │   ├── path.rs
│       │   └── types.rs
│       └── server/
│           └── http_server.rs       # Axum HTTP on Tokio background thread
└── godot/
    ├── project.godot
    ├── tower_defence.gdextension
    ├── scenes/game.tscn
    └── scripts/
        ├── game_renderer.gd
        ├── input_handler.gd
        └── native_state_provider.gd
```

### Rust GDExtension Wrapper

```rust
#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct GameEngineExt {
    base: Base<Node>,
    engine: GameEngine,  // Pure Rust, no Godot dependency
}

#[godot_api]
impl GameEngineExt {
    #[func]
    fn tick(&mut self, delta: f64) {
        self.engine.tick(delta);
    }

    #[func]
    fn place_tower(&mut self, x: i32, y: i32, tower_type: GString) -> bool {
        // Convert GString → Rust enum, call engine
    }

    #[func]
    fn get_state(&self) -> Dictionary {
        // Convert Rust GameSnapshot → Godot Dictionary
    }
}
```

### Godot Client

```gdscript
# native_state_provider.gd
extends Node

signal state_updated

var engine: GameEngineExt
var game_state: Dictionary = {}

func _ready():
    engine = GameEngineExt.new()
    add_child(engine)

func _process(delta):
    engine.tick(delta)
    game_state = engine.get_state()
    state_updated.emit()

func place_tower(x: int, y: int, type: String):
    engine.place_tower(x, y, type)
```

### Rust Engine Reuse

The engine from `rust-iced/src/engine/` is pure logic (no Bevy dependency). The `engine/` module transfers directly. The only new code is `game_engine_ext.rs` — the thin gdext wrapper that converts between Rust types and Godot Variant/Dictionary.

### HTTP Server (Optional)

An Axum HTTP server runs on a Tokio background thread, started in `_ready()`. It shares engine state via `Arc<Mutex<GameEngine>>`. This preserves REST API debugging while the game runs natively in Godot.

### Build Workflow

1. `cd rust/ && cargo build --release`
2. Output: `target/release/libtower_defence.so` (Linux), `.dll` (Windows), `.dylib` (macOS)
3. `.gdextension` file maps platform → library path
4. Open Godot project — `GameEngineExt` class appears in editor
5. Hot reload: rebuild Rust, Godot picks up changes automatically (Godot 4.2+)

## Comparison Criteria

| Criterion | What we measure |
|---|---|
| Code size | Total lines (engine, client, server) |
| Dev speed | Time from start to working game |
| Latency | Input → render delay (measured) |
| Frame consistency | Frame time variance at 60fps under load |
| Build complexity | Steps from clean checkout to running game |
| Debug experience | Inspecting game state, setting breakpoints |
| Engine reuse | Percentage of existing code transferred directly |
| Deployment | Artifact count, startup sequence |

## Game Features (Both POCs)

Both implement the full spec from `2026-02-13-tower-defence-design.md`:

- 20×15 grid with procedurally generated winding path
- 3 tower types: Gatling (range 3, dmg 8, rate 2/s, cost 50), Sniper (range 6, dmg 25, rate 0.5/s, cost 75), Cannon (range 3.5, dmg 15, rate 0.8/s, cost 80, splash 1.5)
- Tower upgrades (max 3 levels)
- Enemies with HP scaling per wave, moving along path
- Projectiles traveling to targets, splash damage for Cannon
- Wave auto-advance when all enemies dead/exited
- Death rewind: on 0 lives → rewind 10 waves, restore 10 lives, keep towers & gold
- REST API for debugging (`GET /state`, `POST /tower`)

## Build Order

1. **WebSocket POC first** — Kotlin engine already proven, Godot rendering can iterate without Rust compilation cycles
2. **GDExtension POC second** — reuse Godot rendering layer from POC 1, wrap Rust engine with gdext

## Known Risks

### WebSocket POC
- Godot WebSocket buffer overflow bug (#70738) — mitigate with large buffer sizes
- No auto-reconnect — implement manually
- JSON at 60Hz = ~600 KB/sec — fine for localhost, consider MessagePack for production

### GDExtension POC
- gdext is pre-1.0 — occasional breaking changes
- Rust ↔ Godot type conversion boilerplate (Dictionary marshalling)
- Two-language debugging across FFI boundary
- Mobile/web support experimental
