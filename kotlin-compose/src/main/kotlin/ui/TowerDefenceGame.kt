package ui

import com.badlogic.gdx.ApplicationAdapter
import com.badlogic.gdx.Gdx
import com.badlogic.gdx.Input
import com.badlogic.gdx.InputAdapter
import com.badlogic.gdx.graphics.Color
import com.badlogic.gdx.graphics.GL20
import com.badlogic.gdx.graphics.OrthographicCamera
import com.badlogic.gdx.graphics.g2d.BitmapFont
import com.badlogic.gdx.graphics.g2d.SpriteBatch
import com.badlogic.gdx.graphics.glutils.ShapeRenderer
import com.badlogic.gdx.math.Vector3
import com.badlogic.gdx.utils.viewport.FitViewport
import engine.*

private const val TILE_SIZE = 36f

class TowerDefenceGame(private val engine: GameEngine) : ApplicationAdapter() {
    private lateinit var shapeRenderer: ShapeRenderer
    private lateinit var batch: SpriteBatch
    private lateinit var font: BitmapFont
    private lateinit var camera: OrthographicCamera
    private lateinit var viewport: FitViewport

    private var selectedTower = TowerType.GATLING

    private val worldWidth = engine.gridWidth * TILE_SIZE
    private val worldHeight = engine.gridHeight * TILE_SIZE + 24f // grid + HUD

    override fun create() {
        camera = OrthographicCamera()
        camera.setToOrtho(true, worldWidth, worldHeight) // Y-down
        viewport = FitViewport(worldWidth, worldHeight, camera)

        shapeRenderer = ShapeRenderer()
        batch = SpriteBatch()
        font = BitmapFont(true) // Y-down compatible

        Gdx.input.inputProcessor = object : InputAdapter() {
            override fun touchDown(screenX: Int, screenY: Int, pointer: Int, button: Int): Boolean {
                val worldCoords = viewport.unproject(Vector3(screenX.toFloat(), screenY.toFloat(), 0f))
                val gx = (worldCoords.x / TILE_SIZE).toInt()
                val gy = (worldCoords.y / TILE_SIZE).toInt()

                if (gx < 0 || gx >= engine.gridWidth || gy < 0 || gy >= engine.gridHeight) return false

                when (button) {
                    Input.Buttons.LEFT -> engine.pushEvent(GameEvent.PlaceTower(gx, gy, selectedTower))
                    Input.Buttons.RIGHT -> engine.pushEvent(GameEvent.UpgradeTower(gx, gy))
                }
                return true
            }
        }
    }

    override fun render() {
        // Keyboard polling for tower selection
        if (Gdx.input.isKeyJustPressed(Input.Keys.NUM_1)) selectedTower = TowerType.GATLING
        if (Gdx.input.isKeyJustPressed(Input.Keys.NUM_2)) selectedTower = TowerType.SNIPER
        if (Gdx.input.isKeyJustPressed(Input.Keys.NUM_3)) selectedTower = TowerType.CANNON

        // Tick engine
        val dt = Gdx.graphics.deltaTime.coerceIn(0f, 0.1f)
        engine.tick(dt)
        val snapshot = engine.snapshot()

        // Clear
        Gdx.gl.glClearColor(0f, 0f, 0f, 1f)
        Gdx.gl.glClear(GL20.GL_COLOR_BUFFER_BIT)

        camera.update()

        // --- Shape rendering ---
        shapeRenderer.projectionMatrix = camera.combined
        shapeRenderer.begin(ShapeRenderer.ShapeType.Filled)

        drawGrid(snapshot)
        drawTowers(snapshot)
        drawEnemies(snapshot)
        drawProjectiles(snapshot)

        shapeRenderer.end()

        // --- Text rendering ---
        batch.projectionMatrix = camera.combined
        batch.begin()
        font.draw(
            batch,
            "Wave: ${snapshot.wave} | Gold: ${snapshot.gold} | Lives: ${snapshot.lives}" +
                " | Tower: ${selectedTower.name} (\$${selectedTower.baseCost})" +
                " | [1] Gatling [2] Sniper [3] Cannon | Right-click to upgrade",
            4f,
            worldHeight - 20f,
        )
        batch.end()
    }

    private fun drawGrid(snapshot: GameSnapshot) {
        for (y in 0 until snapshot.gridHeight) {
            for (x in 0 until snapshot.gridWidth) {
                shapeRenderer.color = when (snapshot.grid[y][x]) {
                    TileType.PATH -> Color(0.8f, 0.8f, 0.7f, 1f)
                    TileType.BUILDABLE -> Color(0.5f, 0.7f, 0.5f, 1f)
                    TileType.BLOCKED -> Color(0.3f, 0.3f, 0.3f, 1f)
                }
                shapeRenderer.rect(x * TILE_SIZE, y * TILE_SIZE, TILE_SIZE - 1f, TILE_SIZE - 1f)
            }
        }
    }

    private fun drawTowers(snapshot: GameSnapshot) {
        for (tower in snapshot.towers) {
            val levelBrighten = 0.15f * (tower.level - 1)
            shapeRenderer.color = when (tower.towerType) {
                TowerType.GATLING -> Color(
                    (0.2f + levelBrighten).coerceAtMost(1.0f),
                    (0.4f + levelBrighten).coerceAtMost(1.0f),
                    (0.9f + levelBrighten).coerceAtMost(1.0f),
                    1f,
                )
                TowerType.SNIPER -> Color(
                    (0.2f + levelBrighten).coerceAtMost(1.0f),
                    (0.8f + levelBrighten).coerceAtMost(1.0f),
                    (0.3f + levelBrighten).coerceAtMost(1.0f),
                    1f,
                )
                TowerType.CANNON -> Color(
                    (0.9f + levelBrighten).coerceAtMost(1.0f),
                    (0.5f + levelBrighten).coerceAtMost(1.0f),
                    (0.1f + levelBrighten).coerceAtMost(1.0f),
                    1f,
                )
            }
            shapeRenderer.rect(
                tower.pos.x * TILE_SIZE + 4f,
                tower.pos.y * TILE_SIZE + 4f,
                TILE_SIZE - 8f,
                TILE_SIZE - 8f,
            )

            // Level indicator dots
            shapeRenderer.color = Color.WHITE
            for (dot in 0 until tower.level) {
                val dotX = tower.pos.x * TILE_SIZE + TILE_SIZE / 2f +
                    (dot - (tower.level - 1) / 2.0f) * 6f
                val dotY = tower.pos.y * TILE_SIZE + TILE_SIZE - 6f
                shapeRenderer.circle(dotX, dotY, 2.5f)
            }
        }
    }

    private fun drawEnemies(snapshot: GameSnapshot) {
        shapeRenderer.color = Color(0.9f, 0.2f, 0.2f, 1f)
        for (enemy in snapshot.enemies) {
            val (ex, ey) = interpolatePath(snapshot.path, enemy.pathIndex)
            shapeRenderer.circle(ex * TILE_SIZE, ey * TILE_SIZE, TILE_SIZE * 0.3f)
        }
    }

    private fun drawProjectiles(snapshot: GameSnapshot) {
        for (proj in snapshot.projectiles) {
            shapeRenderer.color = if (proj.splashRadius > 0.0f) {
                Color(1.0f, 0.6f, 0.0f, 1f)
            } else {
                Color(1.0f, 1.0f, 0.0f, 1f)
            }
            shapeRenderer.circle(proj.x * TILE_SIZE, proj.y * TILE_SIZE, 3f)
        }
    }

    override fun resize(width: Int, height: Int) {
        viewport.update(width, height, true)
    }

    override fun dispose() {
        shapeRenderer.dispose()
        batch.dispose()
        font.dispose()
    }
}

private fun interpolatePath(path: List<Position>, index: Float): Pair<Float, Float> {
    val i = index.toInt()
    val frac = index - i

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
