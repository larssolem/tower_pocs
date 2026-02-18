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
    fun `place tower on buildable tile`() {
        val engine = GameEngine()
        val buildable = findBuildableTile(engine)
        engine.pushEvent(GameEvent.PlaceTower(buildable.x, buildable.y, TowerType.GATLING))
        engine.tick(0.0f)
        assertEquals(1, engine.towers.size)
        assertTrue(engine.gold < 150)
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
    fun `cannot place tower without gold`() {
        val engine = GameEngine()
        engine.gold = 0
        val buildable = findBuildableTile(engine)
        engine.pushEvent(GameEvent.PlaceTower(buildable.x, buildable.y, TowerType.GATLING))
        engine.tick(0.0f)
        assertEquals(0, engine.towers.size)
    }

    @Test
    fun `enemy moves along path`() {
        val engine = GameEngine()
        engine.enemies.add(Enemy(
            id = 1, pathIndex = 0.0f,
            hp = 100.0f, maxHp = 100.0f, speed = 2.0f,
        ))
        engine.tick(0.5f)
        assertTrue(engine.enemies[0].pathIndex > 0.0f)
    }

    @Test
    fun `enemy reaching exit costs a life`() {
        val engine = GameEngine()
        val pathEnd = (engine.path.size - 1).toFloat()
        engine.enemies.add(Enemy(
            id = 1, pathIndex = pathEnd - 0.1f,
            hp = 100.0f, maxHp = 100.0f, speed = 10.0f,
        ))
        val livesBefore = engine.lives
        engine.tick(1.0f)
        assertEquals(livesBefore - 1, engine.lives)
        assertTrue(engine.enemies.isEmpty())
    }

    @Test
    fun `death rewinds ten waves`() {
        val engine = GameEngine()
        engine.wave = 25
        engine.lives = 0
        engine.tick(0.1f)
        assertEquals(15, engine.wave)
        assertEquals(10, engine.lives)
    }

    @Test
    fun `death at low wave rewinds to one`() {
        val engine = GameEngine()
        engine.wave = 5
        engine.lives = 0
        engine.tick(0.1f)
        assertEquals(1, engine.wave)
        assertEquals(10, engine.lives)
    }

    @Test
    fun `killing enemy awards gold`() {
        val engine = GameEngine()
        val goldBefore = engine.gold
        engine.enemies.add(Enemy(
            id = 1, pathIndex = 2.0f,
            hp = 1.0f, maxHp = 50.0f, speed = 0.0f,
        ))
        val targetPos = engine.path[2]
        engine.projectiles.add(Projectile(
            x = targetPos.x + 0.5f,
            y = targetPos.y + 0.3f,
            targetId = 1,
            damage = 100.0f,
        ))
        engine.tick(0.1f)
        assertTrue(engine.enemies.isEmpty())
        assertTrue(engine.gold > goldBefore)
    }

    @Test
    fun `snapshot reflects state`() {
        val engine = GameEngine()
        val snap = engine.snapshot()
        assertEquals(engine.gold, snap.gold)
        assertEquals(engine.wave, snap.wave)
        assertEquals(engine.lives, snap.lives)
    }

    @Test
    fun `place different tower types`() {
        val engine = GameEngine()
        engine.gold = 1000
        val tiles = findBuildableTiles(engine, 3)

        engine.pushEvent(GameEvent.PlaceTower(tiles[0].x, tiles[0].y, TowerType.GATLING))
        engine.pushEvent(GameEvent.PlaceTower(tiles[1].x, tiles[1].y, TowerType.SNIPER))
        engine.pushEvent(GameEvent.PlaceTower(tiles[2].x, tiles[2].y, TowerType.CANNON))
        engine.tick(0.0f)

        assertEquals(3, engine.towers.size)
        val gatling = engine.towers.find { it.towerType == TowerType.GATLING }!!
        val sniper = engine.towers.find { it.towerType == TowerType.SNIPER }!!
        val cannon = engine.towers.find { it.towerType == TowerType.CANNON }!!

        assertEquals(TowerType.GATLING, gatling.towerType)
        assertEquals(TowerType.SNIPER, sniper.towerType)
        assertEquals(TowerType.CANNON, cannon.towerType)
        assertTrue(cannon.splashRadius > 0.0f, "Cannon should have splash radius")
        assertEquals(0.0f, gatling.splashRadius, "Gatling should have no splash")
        assertEquals(0.0f, sniper.splashRadius, "Sniper should have no splash")
    }

    @Test
    fun `upgrade tower`() {
        val engine = GameEngine()
        engine.gold = 1000
        val buildable = findBuildableTile(engine)
        engine.pushEvent(GameEvent.PlaceTower(buildable.x, buildable.y, TowerType.GATLING))
        engine.tick(0.0f)

        val damageBefore = engine.towers[0].damage
        engine.pushEvent(GameEvent.UpgradeTower(buildable.x, buildable.y))
        engine.tick(0.0f)

        assertEquals(2, engine.towers[0].level)
        assertTrue(engine.towers[0].damage > damageBefore, "Damage should increase after upgrade")
    }

    @Test
    fun `cannot upgrade past max level`() {
        val engine = GameEngine()
        engine.gold = 100000
        val buildable = findBuildableTile(engine)
        engine.pushEvent(GameEvent.PlaceTower(buildable.x, buildable.y, TowerType.GATLING))
        engine.tick(0.0f)

        // Try to upgrade 10 times
        for (i in 0 until 10) {
            engine.pushEvent(GameEvent.UpgradeTower(buildable.x, buildable.y))
            engine.tick(0.0f)
        }

        assertEquals(MAX_TOWER_LEVEL, engine.towers[0].level, "Tower level should be capped at $MAX_TOWER_LEVEL")
    }

    @Test
    fun `cannot upgrade without gold`() {
        val engine = GameEngine()
        engine.gold = 50 // Just enough to place a gatling tower
        val buildable = findBuildableTile(engine)
        engine.pushEvent(GameEvent.PlaceTower(buildable.x, buildable.y, TowerType.GATLING))
        engine.tick(0.0f)

        engine.gold = 0
        engine.pushEvent(GameEvent.UpgradeTower(buildable.x, buildable.y))
        engine.tick(0.0f)

        assertEquals(1, engine.towers[0].level, "Tower should stay at level 1 without gold")
    }

    @Test
    fun `cannon splash hits multiple enemies`() {
        val engine = GameEngine()
        // Place two enemies very close together on the path
        val pathIdx = 5.0f
        engine.enemies.add(Enemy(
            id = 1, pathIndex = pathIdx,
            hp = 100.0f, maxHp = 100.0f, speed = 0.0f,
        ))
        engine.enemies.add(Enemy(
            id = 2, pathIndex = pathIdx + 0.2f,
            hp = 100.0f, maxHp = 100.0f, speed = 0.0f,
        ))

        // Get the world position of enemy 1 (impact point)
        val (impactX, impactY) = engine.enemyWorldPos(engine.enemies[0])

        // Fire a splash projectile right at enemy 1
        engine.projectiles.add(Projectile(
            x = impactX,
            y = impactY - 0.1f, // Very close so it hits immediately
            targetId = 1,
            damage = 30.0f,
            splashRadius = 1.5f,
        ))

        engine.tick(0.1f)

        // Both enemies should have taken damage
        val enemy1 = engine.enemies.find { it.id == 1L }
        val enemy2 = engine.enemies.find { it.id == 2L }
        assertTrue(enemy1 == null || enemy1.hp < 100.0f, "Enemy 1 should have taken splash damage")
        assertTrue(enemy2 == null || enemy2.hp < 100.0f, "Enemy 2 should have taken splash damage")
    }

    private fun findBuildableTile(engine: GameEngine): Position {
        for (y in 0 until engine.gridHeight) {
            for (x in 0 until engine.gridWidth) {
                if (engine.grid[y][x] == TileType.BUILDABLE) {
                    return Position(x, y)
                }
            }
        }
        error("no buildable tile found")
    }

    private fun findBuildableTiles(engine: GameEngine, count: Int): List<Position> {
        val tiles = mutableListOf<Position>()
        for (y in 0 until engine.gridHeight) {
            for (x in 0 until engine.gridWidth) {
                if (engine.grid[y][x] == TileType.BUILDABLE) {
                    tiles.add(Position(x, y))
                    if (tiles.size >= count) return tiles
                }
            }
        }
        error("not enough buildable tiles found (need $count, found ${tiles.size})")
    }
}

class PathGeneratorTest {

    @Test
    fun `path starts at left edge`() {
        val path = PathGenerator.generatePath(20, 15, kotlin.random.Random(42))
        assertEquals(0, path.first().x)
    }

    @Test
    fun `path ends at right edge`() {
        val path = PathGenerator.generatePath(20, 15, kotlin.random.Random(42))
        assertEquals(19, path.last().x)
    }

    @Test
    fun `path has no duplicates`() {
        val path = PathGenerator.generatePath(20, 15, kotlin.random.Random(42))
        assertEquals(path.size, path.toSet().size)
    }

    @Test
    fun `path positions are adjacent`() {
        val path = PathGenerator.generatePath(20, 15, kotlin.random.Random(42))
        for (i in 0 until path.size - 1) {
            val dx = kotlin.math.abs(path[i].x - path[i + 1].x)
            val dy = kotlin.math.abs(path[i].y - path[i + 1].y)
            assertEquals(1, dx + dy, "non-adjacent: ${path[i]} -> ${path[i + 1]}")
        }
    }

    @Test
    fun `path has minimum length`() {
        val path = PathGenerator.generatePath(20, 15, kotlin.random.Random(42))
        assertTrue(path.size >= 25, "path too short: ${path.size}")
    }

    @Test
    fun `path avoids map edges`() {
        for (seed in 0..19) {
            val path = PathGenerator.generatePath(20, 15, kotlin.random.Random(seed))
            for ((i, pos) in path.withIndex()) {
                assertTrue(pos.y > 0 && pos.y < 14, "seed $seed: tile $i at y=${pos.y} is on top/bottom edge")
                if (i > 0) {
                    assertTrue(pos.x > 0, "seed $seed: tile $i at x=0 is on left edge (not entry)")
                }
                if (i < path.size - 1) {
                    assertTrue(pos.x < 19, "seed $seed: tile $i at x=19 is on right edge (not exit)")
                }
            }
        }
    }

    @Test
    fun `grid marks path tiles`() {
        val path = PathGenerator.generatePath(20, 15, kotlin.random.Random(42))
        val grid = PathGenerator.buildGrid(20, 15, path)
        for (pos in path) {
            assertEquals(TileType.PATH, grid[pos.y][pos.x])
        }
    }

    @Test
    fun `grid has buildable tiles`() {
        val path = PathGenerator.generatePath(20, 15, kotlin.random.Random(42))
        val grid = PathGenerator.buildGrid(20, 15, path)
        val hasBuildable = grid.any { row -> row.any { it == TileType.BUILDABLE } }
        assertTrue(hasBuildable)
    }
}
