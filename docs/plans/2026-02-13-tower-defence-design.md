# Tower Defence — Design Document

## Goal

Evaluate **Rust + Iced** vs **Kotlin + Compose Multiplatform Desktop** for building a tower defence game. Two proof-of-concept implementations of the same game, sharing a design spec but no code.

## Project Structure

```
tower_defence/
  docs/plans/          — design docs and implementation plans
  rust-iced/           — Rust + Iced POC (Cargo project)
  kotlin-compose/      — Kotlin + Compose Multiplatform Desktop POC (Gradle project)
```

## Architecture: 3 Layers

### Layer 1: Game State Engine (Core)

A pure state machine with no UI or network dependencies.

**State:** map, towers, enemies, projectiles, wave info, gold, lives.

**Events (inputs):**

| Event | Description |
|-------|-------------|
| `PlaceTower { x, y }` | Place a tower at grid position |
| `Tick { dt }` | Advance simulation by dt seconds (internal) |

**Queries (outputs):**

| Query | Returns |
|-------|---------|
| `GetState` | Full game state snapshot |

The engine receives events, updates state, and exposes state. It has no side effects and no knowledge of UI or HTTP.

### Layer 2: Player View (Desktop UI)

Iced (Rust) or Compose (Kotlin) desktop application.

- Renders the game state visually (grid, towers, enemies, projectiles)
- Translates user interactions (clicks) into game events
- Runs a game loop that sends `Tick` events to the engine
- Reads state from the engine to render each frame
- Target: 60 fps

### Layer 3: HTTP Server

An embedded HTTP server running alongside the game.

- Exposes the same events and queries as REST endpoints
- Feature parity: anything the UI can do, the API can do

**Endpoints:**

| Method | Path | Maps To |
|--------|------|---------|
| `POST` | `/tower` | `PlaceTower { x, y }` (body: `{ "x": 5, "y": 3 }`) |
| `GET` | `/state` | Full game state snapshot |

### Data Flow

```
  Player clicks grid tile             HTTP POST /tower
         |                                    |
         v                                    v
  [UI Event Handler]                  [HTTP Route Handler]
         |                                    |
         +--------> PlaceTower Event <--------+
                         |
                    [Event Queue]
                         |
                         v
                 [Game State Engine]
                         |
                         v
                    Updated State
                    /          \
                   v            v
           [UI Renderer]   [GET /state response]
```

### Threading

- **Game loop** runs in the UI thread (or a dedicated thread), processing ticks at 60 fps
- **HTTP server** runs on a separate thread
- Both push events into a **thread-safe event queue**
- The game loop drains the queue each tick before simulating
- State is accessed through a synchronized reference (`Arc<Mutex<GameState>>` in Rust, thread-safe holder in Kotlin)

## Map & Path Generation

- **Grid:** 2D grid of tiles (e.g., 20x15)
- **Tile types:** path, buildable (adjacent to path), blocked (everything else)
- **Procedural generation:** Random winding path from a left-edge entry to a right-edge exit, trending rightward with turns/switchbacks. Minimum path length constraint to prevent trivially short paths. Path must not cross itself.
- **Path representation:** Ordered list of grid coordinates. Enemies interpolate between tile centers.
- **New map generated each game.**

## Game Entities

### Enemies

- **Visual:** Colored square moving along the path
- **Properties:** HP, speed (tiles/second), position (float index into path)
- **Behavior:** Move along path. On reaching exit: player loses 1 life. On HP reaching 0: enemy dies, player gains gold.
- **Single type** for the POC. Stats scale per wave.

### Towers

- **Visual:** Colored rectangle on a buildable tile
- **Properties:** Range (tiles), damage per shot, fire rate (shots/second), cost (gold)
- **Behavior:** Each tick, target nearest enemy in range. Fire projectile if cooldown ready.
- **Single type** for the POC.

### Projectiles

- **Visual:** Small colored dot traveling from tower to target
- **Behavior:** Travel at a fixed speed toward target enemy. On arrival: deal damage. If target dies mid-flight, projectile disappears.

## Game Flow

1. Game starts with a procedurally generated map
2. Wave 1 begins automatically
3. Enemies spawn at intervals, walk the path
4. Towers (placed by player) shoot enemies
5. Wave clears (all enemies dead or exited) -> short delay -> next wave begins
6. Waves scale infinitely: more enemies, higher HP, faster speed
7. On death (lives reach 0): rewind 10 waves, restore lives, keep towers and gold
8. No end state — infinite escalation

## Economy

- **Starting gold:** Enough for 2-3 towers
- **Kill reward:** Gold proportional to enemy HP
- **Tower cost:** Fixed per tower type (single type in POC)
- **No selling towers** in POC

## Visual Style

Colored rectangles and circles. Minimal — the POC is about evaluating the stack, not art.

- **Path tiles:** Light gray
- **Buildable tiles:** Slightly different shade, subtle border
- **Blocked tiles:** Dark gray
- **Towers:** Blue rectangle
- **Enemies:** Red square
- **Projectiles:** Yellow dot
- **UI:** Gold counter, lives counter, wave number — simple text overlay

## Evaluation Criteria

After both POCs are complete, evaluate:

1. **Developer experience** — how pleasant was it to write game logic, handle state, render?
2. **Rendering performance** — smooth 60fps animation?
3. **State management** — how naturally does the framework handle game state updates?
4. **Code clarity** — which codebase is easier to read and extend?
5. **Ecosystem maturity** — docs, community, library stability
