package engine

import java.util.concurrent.ConcurrentLinkedQueue
import kotlin.math.sqrt
import kotlin.math.max

const val MAX_TOWER_LEVEL = 3

class GameEngine {
    val gridWidth = 20
    val gridHeight = 15
    val path: List<Position>
    var grid: List<List<TileType>>
    val towers = mutableListOf<Tower>()
    val enemies = mutableListOf<Enemy>()
    val projectiles = mutableListOf<Projectile>()
    var gold = 150
    var lives = 10
    var wave = 1

    private val eventQueue = ConcurrentLinkedQueue<GameEvent>()
    var enemiesToSpawn = 0
    var spawnTimer = 0.0f
    var spawnInterval = 0.8f
    var waveDelayTimer = 2.0f
    private var nextEnemyId = 1L

    init {
        path = PathGenerator.generatePath(gridWidth, gridHeight)
        grid = PathGenerator.buildGrid(gridWidth, gridHeight, path)
    }

    fun pushEvent(event: GameEvent) {
        eventQueue.add(event)
    }

    @Synchronized
    fun tick(dt: Float) {
        processEvents()
        checkDeath()
        spawnEnemies(dt)
        moveEnemies(dt)
        towerTargeting(dt)
        moveProjectiles(dt)
        checkWaveComplete(dt)
    }

    private fun processEvents() {
        while (true) {
            val event = eventQueue.poll() ?: break
            when (event) {
                is GameEvent.PlaceTower -> {
                    val (x, y, towerType) = event
                    val towerCost = towerType.baseCost
                    if (x in 0 until gridWidth
                        && y in 0 until gridHeight
                        && grid[y][x] == TileType.BUILDABLE
                        && gold >= towerCost
                        && towers.none { it.pos == Position(x, y) }) {
                        val tower = Tower(pos = Position(x, y), towerType = towerType)
                        gold -= tower.cost
                        val mutableGrid = grid.map { it.toMutableList() }.toMutableList()
                        mutableGrid[y][x] = TileType.BLOCKED
                        grid = mutableGrid
                        towers.add(tower)
                    }
                }
                is GameEvent.UpgradeTower -> {
                    val (x, y) = event
                    val tower = towers.find { it.pos == Position(x, y) }
                    if (tower != null && tower.level < MAX_TOWER_LEVEL && gold >= tower.upgradeCost()) {
                        gold -= tower.upgradeCost()
                        tower.upgrade()
                    }
                }
            }
        }
    }

    private fun checkDeath() {
        if (lives == 0) {
            wave = if (wave > 10) wave - 10 else 1
            lives = 10
            enemies.clear()
            projectiles.clear()
            enemiesToSpawn = 0
            waveDelayTimer = 2.0f
        }
    }

    private fun spawnEnemies(dt: Float) {
        if (enemiesToSpawn == 0) return

        spawnTimer -= dt
        if (spawnTimer <= 0.0f) {
            val w = wave
            enemies.add(Enemy(
                id = nextEnemyId++,
                pathIndex = 0.0f,
                hp = 50.0f + w * 15.0f,
                maxHp = 50.0f + w * 15.0f,
                speed = 1.5f + w * 0.1f,
            ))
            enemiesToSpawn--
            spawnTimer = spawnInterval
        }
    }

    private fun moveEnemies(dt: Float) {
        val pathLen = path.size.toFloat()
        val exited = mutableListOf<Long>()

        for (enemy in enemies) {
            enemy.pathIndex += enemy.speed * dt
            if (enemy.pathIndex >= pathLen - 1.0f) {
                exited.add(enemy.id)
            }
        }

        for (id in exited) {
            enemies.removeAll { it.id == id }
            if (lives > 0) lives--
        }
    }

    private fun towerTargeting(dt: Float) {
        // Phase 1: Update cooldowns
        for (tower in towers) {
            tower.cooldown = maxOf(tower.cooldown - dt, 0.0f)
        }

        // Phase 2: Find targets
        data class FireAction(val towerIdx: Int, val targetId: Long, val damage: Float, val splashRadius: Float)
        val fireActions = mutableListOf<FireAction>()

        for ((i, tower) in towers.withIndex()) {
            if (tower.cooldown > 0.0f) continue

            val tx = tower.pos.x + 0.5f
            val ty = tower.pos.y + 0.5f
            val rangeSq = tower.range * tower.range

            val target = enemies
                .filter { enemy ->
                    val (ex, ey) = enemyWorldPos(enemy)
                    (ex - tx) * (ex - tx) + (ey - ty) * (ey - ty) <= rangeSq
                }
                .minByOrNull { enemy ->
                    val (ex, ey) = enemyWorldPos(enemy)
                    (ex - tx) * (ex - tx) + (ey - ty) * (ey - ty)
                }

            if (target != null) {
                fireActions.add(FireAction(i, target.id, tower.damage, tower.splashRadius))
            }
        }

        // Phase 3: Apply fire actions
        for (action in fireActions) {
            val tower = towers[action.towerIdx]
            projectiles.add(Projectile(
                x = tower.pos.x + 0.5f,
                y = tower.pos.y + 0.5f,
                targetId = action.targetId,
                damage = action.damage,
                splashRadius = action.splashRadius,
            ))
            tower.cooldown = 1.0f / tower.fireRate
        }
    }

    fun enemyWorldPos(enemy: Enemy): Pair<Float, Float> {
        val idx = enemy.pathIndex
        val i = idx.toInt()
        val frac = idx - i

        if (i + 1 >= path.size) {
            val p = path.last()
            return (p.x + 0.5f) to (p.y + 0.5f)
        }

        val a = path[i]
        val b = path[i + 1]
        val x = a.x + (b.x - a.x) * frac + 0.5f
        val y = a.y + (b.y - a.y) * frac + 0.5f
        return x to y
    }

    private fun moveProjectiles(dt: Float) {
        data class Hit(val targetId: Long, val damage: Float, val splashRadius: Float, val impactX: Float, val impactY: Float)
        val hits = mutableListOf<Hit>()
        val removeIndices = mutableListOf<Int>()

        for ((pi, proj) in projectiles.withIndex()) {
            val target = enemies.find { it.id == proj.targetId }
            if (target != null) {
                val (ex, ey) = enemyWorldPos(target)
                val dx = ex - proj.x
                val dy = ey - proj.y
                val dist = sqrt(dx * dx + dy * dy)

                if (dist < 0.3f) {
                    hits.add(Hit(proj.targetId, proj.damage, proj.splashRadius, ex, ey))
                    removeIndices.add(pi)
                } else {
                    val speed = proj.speed * dt
                    proj.x += (dx / dist) * speed
                    proj.y += (dy / dist) * speed
                }
            } else {
                removeIndices.add(pi)
            }
        }

        // Apply damage
        for (hit in hits) {
            if (hit.splashRadius > 0.0f) {
                // Splash damage: hit all enemies within splash radius of impact point
                val splashSq = hit.splashRadius * hit.splashRadius
                for (enemy in enemies) {
                    val (ex, ey) = enemyWorldPos(enemy)
                    val dx = ex - hit.impactX
                    val dy = ey - hit.impactY
                    if (dx * dx + dy * dy <= splashSq) {
                        enemy.hp -= hit.damage
                        if (enemy.hp <= 0.0f) {
                            gold += (enemy.maxHp * 0.5f).toInt()
                        }
                    }
                }
            } else {
                // Single-target damage
                val enemy = enemies.find { it.id == hit.targetId }
                if (enemy != null) {
                    enemy.hp -= hit.damage
                    if (enemy.hp <= 0.0f) {
                        gold += (enemy.maxHp * 0.5f).toInt()
                    }
                }
            }
        }

        // Remove projectiles (reverse order)
        for (pi in removeIndices.sortedDescending()) {
            projectiles.removeAt(pi)
        }

        // Remove dead enemies
        enemies.removeAll { it.hp <= 0.0f }
    }

    private fun checkWaveComplete(dt: Float) {
        if (enemies.isEmpty() && enemiesToSpawn == 0) {
            waveDelayTimer -= dt
            if (waveDelayTimer <= 0.0f) {
                startWave()
            }
        }
    }

    private fun startWave() {
        enemiesToSpawn = 5 + wave * 2
        spawnTimer = 0.0f
        spawnInterval = max(0.2f, 0.8f - wave * 0.02f)
        wave++
        waveDelayTimer = 3.0f
    }

    @Synchronized
    fun snapshot(): GameSnapshot = GameSnapshot(
        grid = grid,
        path = path,
        towers = towers.toList(),
        enemies = enemies.toList(),
        projectiles = projectiles.toList(),
        gold = gold,
        lives = lives,
        wave = wave,
        gridWidth = gridWidth,
        gridHeight = gridHeight,
    )
}
