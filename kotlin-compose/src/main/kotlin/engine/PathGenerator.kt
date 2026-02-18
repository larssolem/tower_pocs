package engine

import kotlin.random.Random

object PathGenerator {
    fun generatePath(width: Int, height: Int, random: Random = Random.Default): List<Position> {
        while (true) {
            val numWaypoints = random.nextInt(3, 6)
            val sectionWidth = width / (numWaypoints + 1)

            val waypoints = mutableListOf<Position>()
            waypoints.add(Position(0, random.nextInt(1, height - 1)))

            for (i in 1..numWaypoints) {
                waypoints.add(Position(
                    (i * sectionWidth).coerceAtMost(width - 2),
                    random.nextInt(1, height - 1),
                ))
            }
            waypoints.add(Position(width - 1, random.nextInt(1, height - 1)))

            val path = connectWaypoints(waypoints)
            if (path.toSet().size == path.size
                && path.size >= width + height
                && pathAvoidsEdges(path, width, height)
            ) {
                return path
            }
        }
    }

    private fun connectWaypoints(waypoints: List<Position>): List<Position> {
        val path = mutableListOf<Position>()

        for (i in 0 until waypoints.size - 1) {
            val from = waypoints[i]
            val to = waypoints[i + 1]

            // Horizontal segment
            var x = from.x
            while (x != to.x) {
                path.add(Position(x, from.y))
                x += if (to.x > x) 1 else -1
            }

            // Vertical segment
            var y = from.y
            while (y != to.y) {
                path.add(Position(to.x, y))
                y += if (to.y > y) 1 else -1
            }
        }

        path.add(waypoints.last())
        return path.distinct()
    }

    private fun pathAvoidsEdges(path: List<Position>, width: Int, height: Int): Boolean {
        for ((i, pos) in path.withIndex()) {
            if (pos.y == 0 || pos.y == height - 1) return false
            if (pos.x == 0 && i != 0) return false
            if (pos.x == width - 1 && i != path.size - 1) return false
        }
        return true
    }

    fun buildGrid(width: Int, height: Int, path: List<Position>): List<List<TileType>> {
        val grid = MutableList(height) { MutableList(width) { TileType.BLOCKED } }
        val pathSet = path.toSet()

        for (pos in path) {
            grid[pos.y][pos.x] = TileType.PATH
        }

        val deltas = listOf(-1 to 0, 1 to 0, 0 to -1, 0 to 1)
        for (pos in path) {
            for ((dx, dy) in deltas) {
                val nx = pos.x + dx
                val ny = pos.y + dy
                if (nx in 0 until width && ny in 0 until height
                    && Position(nx, ny) !in pathSet
                    && grid[ny][nx] == TileType.BLOCKED) {
                    grid[ny][nx] = TileType.BUILDABLE
                }
            }
        }

        return grid
    }
}
