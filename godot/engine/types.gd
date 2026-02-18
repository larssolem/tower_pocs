class_name Types
## Shared constants and enums for the tower defence engine.

enum TileType { PATH, BUILDABLE, BLOCKED }

enum TowerType { GATLING, SNIPER, CANNON }

const MAX_TOWER_LEVEL := 3

## Tower base stats: {range, damage, fire_rate, cost, splash_radius}
const TOWER_STATS := {
	Types.TowerType.GATLING: {
		"range": 3.0,
		"damage": 8.0,
		"fire_rate": 2.0,
		"cost": 50,
		"splash_radius": 0.0,
	},
	Types.TowerType.SNIPER: {
		"range": 6.0,
		"damage": 25.0,
		"fire_rate": 0.5,
		"cost": 75,
		"splash_radius": 0.0,
	},
	Types.TowerType.CANNON: {
		"range": 3.5,
		"damage": 15.0,
		"fire_rate": 0.8,
		"cost": 80,
		"splash_radius": 1.5,
	},
}
