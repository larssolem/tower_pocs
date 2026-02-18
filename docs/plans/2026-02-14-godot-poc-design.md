# Godot 4.6 POC — Design Document

**Goal:** Build a third tower defence POC using Godot 4.6 with GDScript, matching the feature set of the Kotlin + Compose POC. Compare developer experience, rendering, state management, and code clarity against Rust + Iced and Kotlin + Compose.

**Parent design:** `docs/plans/2026-02-13-tower-defence-design.md`

---

## Approach

Pure GDScript. The game engine is a standalone `RefCounted` class with no scene tree dependency. The Godot UI renders state via `_draw()`. An HTTP server runs in the main thread via `TCPServer` polling. No extra threads or mutexes needed.

## Project Structure

```
tower_defence/
  godot/
    project.godot
    engine/
      game_engine.gd          — Pure game state machine (RefCounted)
      path_generator.gd       — Procedural path generation
      types.gd                — Constants, enums, tower type data
    ui/
      game.tscn               — Main game scene
      game.gd                 — Renders state, handles input
    server/
      http_server.gd          — TCPServer-based HTTP autoload
      openapi.yaml            — OpenAPI 3.0 spec
    tests/
      test_engine.gd          — GUT tests for game engine
      test_path_generator.gd  — GUT tests for path generation
    addons/gut/               — GUT testing addon
```

## Layer 1: Game Engine

`engine/game_engine.gd` — extends `RefCounted`.

**Interface:**
- `push_event(event: Dictionary)` — queue a game event
- `tick(dt: float)` — advance simulation
- `snapshot() -> Dictionary` — full state as a serializable dictionary

**State:** grid (2D array of tile types), path (ordered `Vector2i` list), towers, enemies, projectiles, gold, lives, wave, spawn state.

**Events:**
- `PlaceTower { x, y, tower_type }` — place a tower (GATLING, SNIPER, or CANNON)
- `UpgradeTower { x, y }` — upgrade tower at position (max level 3)

**Tick order:** process events → check death → spawn enemies → move enemies → tower targeting → move projectiles → check wave complete.

### Tower Types

| Type | Range | Damage | Fire Rate | Cost | Splash |
|------|-------|--------|-----------|------|--------|
| GATLING | 3.0 | 8.0 | 2.0/s | 50 | — |
| SNIPER | 6.0 | 25.0 | 0.5/s | 75 | — |
| CANNON | 3.5 | 15.0 | 0.8/s | 80 | 1.5 tiles |

**Upgrades (max level 3):**
- Cost: `base_cost * current_level`
- Damage: `base * (1.0 + 0.5 * (level - 1))`
- Range: `base * (1.0 + 0.1 * (level - 1))`
- Fire rate: `base * (1.0 + 0.2 * (level - 1))`
- Cannon splash: `base * (1.0 + 0.15 * (level - 1))`

### Enemies

- Spawn at path start, walk to exit
- Stats scale per wave: HP = `50 + wave * 15`, speed = `1.5 + wave * 0.1`
- Reaching exit: lose 1 life, enemy removed
- Killed: player gains `floor(max_hp * 0.5)` gold

### Waves

- Auto-advance: when all enemies dead/exited and spawn queue empty, countdown then start next wave
- Enemies per wave: `5 + wave * 2`
- Spawn interval: `max(0.2, 0.8 - wave * 0.02)` seconds
- Wave delay: 3 seconds between waves (2 seconds after death rewind)

### Death Rewind

- Lives reach 0: rewind wave by 10 (minimum wave 1), restore 10 lives, clear enemies and projectiles

### Path Generation

`engine/path_generator.gd` — static functions.

- `generate_path(width, height) -> Array[Vector2i]` — random waypoint-based winding path, left edge to right edge
- `build_grid(width, height, path) -> Array` — marks path, buildable (adjacent to path), blocked tiles

## Layer 2: UI (Godot 2D)

### Scene Tree

```
Game (Node2D)                     — game.gd
  ├── HUD (CanvasLayer)
  │     ├── WaveLabel (Label)
  │     ├── GoldLabel (Label)
  │     └── LivesLabel (Label)
  └── GameCanvas (Node2D)         — _draw() rendering
```

### Rendering

`TILE_SIZE = 36.0` pixels.

All rendering via `_draw()` on the GameCanvas node:
- **Grid:** `draw_rect()` per tile — path (light gray), buildable (green-ish), blocked (dark gray)
- **Towers:** Blue rectangle (Gatling), dark green rectangle (Sniper), orange rectangle (Cannon) with size indicating level
- **Enemies:** Red circle at interpolated path position
- **Projectiles:** Yellow dot (small circle)
- **HUD:** Label nodes updated from snapshot each frame

### Input

- `_input(event)` on left-click: convert mouse position to grid coords, push `PlaceTower` event
- Tower type selection: keyboard 1/2/3 to select GATLING/SNIPER/CANNON before clicking
- Right-click on existing tower: push `UpgradeTower` event

### Game Loop

Godot's `_process(delta)` calls `engine.tick(delta)` then `queue_redraw()`. No separate game loop thread.

## Layer 3: HTTP Server

`server/http_server.gd` — registered as autoload.

### Implementation

- `TCPServer` listening on port 3001
- Polls in `_process()`: accept connections, read data, parse HTTP, route, respond
- HTTP/1.0 style: respond then close connection (no keep-alive)
- Shares the same `GameEngine` instance as the UI (single-threaded, no synchronization needed)

### Endpoints

| Method | Path | Request Body | Response |
|--------|------|-------------|----------|
| `GET` | `/state` | — | `200` + `GameSnapshot` JSON |
| `POST` | `/tower` | `{"x": int, "y": int, "towerType": "GATLING"}` | `202` |
| `POST` | `/tower/upgrade` | `{"x": int, "y": int}` | `202` |

Invalid requests return `400 Bad Request`.

### OpenAPI Spec

`server/openapi.yaml` — matches the Kotlin POC spec with identical schemas and camelCase field naming.

### JSON Field Naming

Snapshot dictionary uses camelCase keys to match the Kotlin/Rust API responses: `gridWidth`, `gridHeight`, `pathIndex`, `maxHp`, `fireRate`, `towerType`, `splashRadius`, `targetId`.

## Testing (GUT)

**Framework:** GUT addon (Godot Unit Testing).

**Test files:**
- `tests/test_engine.gd` — engine initialization, tower placement, tower upgrades, enemy spawn/move, projectile damage, splash damage, wave advance, death rewind
- `tests/test_path_generator.gd` — path starts at left, ends at right, no duplicates, adjacency, minimum length, grid tile types

**Running:** From Godot editor (GUT panel) or CLI:
```bash
godot --headless -s addons/gut/gut_cmdln.gd
```

## Visual Style

Same as other POCs: colored rectangles and circles. Minimal.

| Element | Color |
|---------|-------|
| Path tiles | Light gray `Color(0.8, 0.8, 0.7)` |
| Buildable tiles | Green-ish `Color(0.5, 0.7, 0.5)` |
| Blocked tiles | Dark gray `Color(0.3, 0.3, 0.3)` |
| Gatling tower | Blue `Color(0.2, 0.4, 0.9)` |
| Sniper tower | Dark green `Color(0.1, 0.5, 0.2)` |
| Cannon tower | Orange `Color(0.9, 0.5, 0.1)` |
| Enemies | Red `Color(0.9, 0.2, 0.2)` |
| Projectiles | Yellow `Color(1.0, 1.0, 0.0)` |
