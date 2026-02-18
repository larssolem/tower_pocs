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
