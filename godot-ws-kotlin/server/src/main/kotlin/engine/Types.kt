package engine

import kotlinx.serialization.Serializable

@Serializable
data class Position(val x: Int, val y: Int)

@Serializable
enum class TileType { PATH, BUILDABLE, BLOCKED }

@Serializable
enum class TowerType {
    GATLING, SNIPER, CANNON;

    val baseRange: Float
        get() = when (this) {
            GATLING -> 3.0f
            SNIPER -> 6.0f
            CANNON -> 3.5f
        }

    val baseDamage: Float
        get() = when (this) {
            GATLING -> 8.0f
            SNIPER -> 25.0f
            CANNON -> 15.0f
        }

    val baseFireRate: Float
        get() = when (this) {
            GATLING -> 2.0f
            SNIPER -> 0.5f
            CANNON -> 0.8f
        }

    val baseCost: Int
        get() = when (this) {
            GATLING -> 50
            SNIPER -> 75
            CANNON -> 80
        }

    val baseSplashRadius: Float
        get() = when (this) {
            GATLING -> 0.0f
            SNIPER -> 0.0f
            CANNON -> 1.5f
        }
}

@Serializable
data class Tower(
    val pos: Position,
    val towerType: TowerType = TowerType.GATLING,
    var range: Float = towerType.baseRange,
    var damage: Float = towerType.baseDamage,
    var fireRate: Float = towerType.baseFireRate,
    var cooldown: Float = 0.0f,
    val cost: Int = towerType.baseCost,
    var splashRadius: Float = towerType.baseSplashRadius,
    var level: Int = 1,
) {
    fun upgradeCost(): Int = cost * level

    fun upgrade() {
        level++
        damage = towerType.baseDamage * (1.0f + 0.5f * (level - 1))
        range = towerType.baseRange * (1.0f + 0.1f * (level - 1))
        fireRate = towerType.baseFireRate * (1.0f + 0.2f * (level - 1))
        if (towerType == TowerType.CANNON) {
            splashRadius = towerType.baseSplashRadius * (1.0f + 0.15f * (level - 1))
        }
    }
}

@Serializable
data class Enemy(
    val id: Long,
    var pathIndex: Float,
    var hp: Float,
    val maxHp: Float,
    val speed: Float,
)

@Serializable
data class Projectile(
    var x: Float,
    var y: Float,
    val targetId: Long,
    val damage: Float,
    val speed: Float = 8.0f,
    val splashRadius: Float = 0.0f,
)

@Serializable
sealed class GameEvent {
    @Serializable
    data class PlaceTower(val x: Int, val y: Int, val towerType: TowerType = TowerType.GATLING) : GameEvent()
    @Serializable
    data class UpgradeTower(val x: Int, val y: Int) : GameEvent()
}

@Serializable
data class GameSnapshot(
    val grid: List<List<TileType>>,
    val path: List<Position>,
    val towers: List<Tower>,
    val enemies: List<Enemy>,
    val projectiles: List<Projectile>,
    val gold: Int,
    val lives: Int,
    val wave: Int,
    val gridWidth: Int,
    val gridHeight: Int,
)
