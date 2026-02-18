# Rust + Iced vs Kotlin + LibGDX — Comparison

Both POCs implement the same tower defence game from the same design doc. Same features: procedural map, 3 tower types with upgrades, waves, projectiles with splash damage, HTTP API with Swagger, keyboard/mouse input.

> **Note:** Kotlin originally used Compose Desktop, but it had a fundamental game loop problem — `withFrameNanos` and coroutine `delay` only achieved 1–5 fps. A `Thread.sleep(16)` workaround on a dedicated thread was needed. Kotlin was switched to LibGDX which provides a proper `render(delta)` loop at screen refresh rate.

## Code Size

| Layer | Rust | Kotlin | Ratio |
|-------|------|--------|-------|
| Engine (game logic) | 344 | 282 | 1.22x |
| Types/models | 149 | 115 | 1.30x |
| Path generation | 108 | 90 | 1.20x |
| UI/rendering | 268 | 197 | 1.36x |
| HTTP server | 126 | 50 | 2.52x |
| Main/entry | 23+3 | 17 | 1.53x |
| **Production total** | **1021** | **751** | **1.36x** |
| Test code | 387 | 323 | 1.20x |
| Tests (count) | 28 | 23 | — |
| **Grand total** | **1408** | **1074** | **1.31x** |

Kotlin is ~36% less production code. The gap is largest in the HTTP server (Ktor is 50 lines vs Axum+utoipa at 126) and UI rendering. Rust's verbosity comes from explicit types, `as f32` casts, borrow-checker-friendly patterns, and utoipa annotations.

## 1. Developer Experience

### Rust + Iced
- **Strengths:** Iced's Elm architecture (`update`/`view`/`subscription`) is clean and predictable. Pattern matching on messages is satisfying. The `canvas::Program` trait gives full control over drawing. Compile-time guarantees catch real bugs.
- **Pain points:** The borrow checker forced a `enemy_pos_static` workaround (can't borrow `self.path` while iterating `self.enemies`). Lots of `as f32`/`as usize` casts. Iced's `canvas::Action::publish().and_capture()` API is unintuitive. Server setup requires manually spawning a tokio runtime on a separate thread.

### Kotlin + LibGDX
- **Strengths:** LibGDX is battle-tested for games — `render()` called every frame, `ShapeRenderer` for shapes, `InputAdapter` for mouse/keyboard. No ceremony. Data classes with defaults eliminate constructor boilerplate. The engine code reads almost like pseudocode.
- **Pain points:** LibGDX's Y-axis is Y-up by default; needed `camera.setToOrtho(true)` and `BitmapFont(true)` for Y-down grid convention. `viewport.unproject()` for mouse coordinates is a minor gotcha. The original Compose Desktop attempt was a dead end for game loops.

**Verdict:** Kotlin is faster to write and iterate. Rust catches more bugs at compile time but demands more upfront investment. For a game POC, Kotlin/LibGDX wins on velocity.

## 2. Rendering Performance

### Rust + Iced
- Iced uses `time::every(Duration::from_millis(16))` subscription for ticks — effectively 60 fps.
- The `Cache` widget avoids redrawing when state hasn't changed, which is clever but means the cache must be cleared every tick for a game (so the optimization doesn't help here).
- Iced renders through wgpu — GPU-accelerated.

### Kotlin + LibGDX
- LibGDX's `render()` is called by LWJGL3 at `setForegroundFPS(60)` — native game loop, no workarounds.
- `ShapeRenderer` and `SpriteBatch` are OpenGL-backed.
- No frame timing hacks needed (unlike the Compose Desktop predecessor).

**Verdict:** Both achieve 60 fps comfortably for this workload. LibGDX's game loop is purpose-built; Iced's subscription-based approach works but isn't designed for games.

## 3. State Management

### Rust + Iced
- Engine behind `Arc<Mutex<GameEngine>>` shared between UI and HTTP server.
- Iced's Elm architecture: immutable view of snapshot, mutations only in `update()`. Clean separation.
- `snapshot()` clones the full state — the borrow checker makes it hard to share references across threads, so clone is the pragmatic choice.
- The `#[serde(skip)]` on `Tower.cooldown` shows fine-grained serialization control.

### Kotlin + LibGDX
- Engine owned by main thread, passed by reference to LibGDX game and HTTP server.
- `@Synchronized` on `tick()` and `snapshot()` — simple mutex equivalent.
- `ConcurrentLinkedQueue` for cross-thread events — lock-free for the common case (event push from HTTP).
- `var` fields on data classes (e.g., `Enemy.hp`) allow direct mutation — convenient but less safe than Rust's ownership model.

**Verdict:** Rust's approach is more rigorous — the type system enforces thread safety. Kotlin's approach is simpler and works fine for this scale. Rust wins on correctness guarantees; Kotlin wins on simplicity.

## 4. Code Clarity

### Rust
```rust
// Pattern matching is expressive
match event {
    GameEvent::PlaceTower { x, y, tower_type } => { ... }
    GameEvent::UpgradeTower { x, y } => { ... }
}

// But casting is noisy
let tx = tower.pos.x as f32 + 0.5;
let ty = tower.pos.y as f32 + 0.5;
```

### Kotlin
```kotlin
// Destructuring is clean
val (x, y, towerType) = event
when (event) {
    is GameEvent.PlaceTower -> { ... }
    is GameEvent.UpgradeTower -> { ... }
}

// No casting needed (Int → Float is implicit in arithmetic)
val tx = tower.pos.x + 0.5f
```

Key differences:
- Rust's `impl` blocks separate data from behavior clearly. Kotlin's properties-with-getters (e.g., `TowerType.baseCost`) are more compact.
- Rust tests are inline (`#[cfg(test)]` modules). Kotlin tests are in separate files. Both approaches have merits.
- Rust's server code is ~2.5x longer because utoipa annotations add significant boilerplate for Swagger/OpenAPI generation. Kotlin uses a YAML file for the same purpose.
- Kotlin's data classes with default parameters (`Projectile(x, y, targetId, damage)`) are significantly more concise than Rust struct initialization.

**Verdict:** Kotlin is more readable for game logic. Rust is more explicit, which helps in larger codebases but adds noise at this scale.

## 5. Ecosystem Maturity

| Aspect | Rust + Iced | Kotlin + LibGDX |
|--------|-------------|-----------------|
| UI framework age | ~4 years, v0.14 | ~12 years, v1.14 (stable) |
| Game-specific | Not designed for games | Purpose-built game framework |
| HTTP server | Axum — mature, excellent docs | Ktor — mature, excellent docs |
| OpenAPI/Swagger | utoipa — works but verbose | YAML file + ktor-swagger plugin |
| Serialization | serde — gold standard | kotlinx.serialization — solid |
| Testing | Built-in `#[test]` | JUnit/kotlin.test — standard |
| IDE support | rust-analyzer (good) | IntelliJ (excellent) |
| Compile times | ~30s incremental | ~3s incremental |
| Build system | Cargo (simple, reliable) | Gradle (complex, reliable) |

- **Iced** is under active development but not yet 1.0. API changes between versions. Canvas API is capable but documentation is sparse — the examples are the documentation.
- **LibGDX** is a mature, stable game framework with extensive documentation, tutorials, and a large community. The KTX extensions exist but some artifacts are missing from Maven Central (we had to drop `ktx-graphics-ext`).
- **Compose Desktop** (the original Kotlin UI choice) was unsuitable for game loops — a cautionary tale about using UI frameworks for real-time rendering.

**Verdict:** LibGDX wins for games — it's purpose-built and battle-tested. Iced is promising but immature for this use case. Both HTTP stacks are solid.

## Summary

| Criterion | Winner | Notes |
|-----------|--------|-------|
| Developer experience | **Kotlin** | Faster iteration, less boilerplate |
| Rendering performance | **Tie** | Both hit 60fps; LibGDX's loop is more natural |
| State management | **Rust** | Compile-time thread safety; Kotlin is simpler |
| Code clarity | **Kotlin** | 36% less code, less type casting noise |
| Ecosystem maturity | **Kotlin** | LibGDX is a mature game framework; Iced is pre-1.0 |

**Overall: Kotlin + LibGDX** is the better choice for this tower defence game. It produces cleaner, more concise code with a purpose-built game framework. Rust + Iced offers stronger correctness guarantees and would shine in a larger, more complex system — but for a game POC, the extra rigour doesn't pay for itself.
