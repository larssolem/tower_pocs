use std::collections::HashSet;
use rand::Rng;
use crate::engine::types::{Position, TileType};

pub fn generate_path(
    width: usize,
    height: usize,
    rng: &mut impl Rng,
) -> Vec<Position> {
    loop {
        let num_waypoints = rng.gen_range(3..6);
        let section_width = width / (num_waypoints + 1);

        let mut waypoints = Vec::new();
        waypoints.push(Position { x: 0, y: rng.gen_range(1..height - 1) });

        for i in 1..=num_waypoints {
            waypoints.push(Position {
                x: (i * section_width).min(width - 2),
                y: rng.gen_range(1..height - 1),
            });
        }
        waypoints.push(Position { x: width - 1, y: rng.gen_range(1..height - 1) });

        let path = connect_waypoints(&waypoints);
        let set: HashSet<_> = path.iter().collect();
        if set.len() == path.len()
            && path.len() >= (width + height)
            && path_avoids_edges(&path, width, height)
        {
            return path;
        }
    }
}

fn connect_waypoints(waypoints: &[Position]) -> Vec<Position> {
    let mut path = Vec::new();

    for window in waypoints.windows(2) {
        let from = window[0];
        let to = window[1];

        // Horizontal segment
        let mut x = from.x;
        while x != to.x {
            path.push(Position { x, y: from.y });
            if to.x > x { x += 1; } else { x -= 1; }
        }

        // Vertical segment
        let mut y = from.y;
        while y != to.y {
            path.push(Position { x: to.x, y });
            if to.y > y { y += 1; } else { y -= 1; }
        }
    }

    path.push(*waypoints.last().unwrap());
    path.dedup();
    path
}

fn path_avoids_edges(path: &[Position], width: usize, height: usize) -> bool {
    for (i, pos) in path.iter().enumerate() {
        let is_entry = i == 0;
        let is_exit = i == path.len() - 1;
        if pos.y == 0 || pos.y == height - 1 {
            return false;
        }
        if pos.x == 0 && !is_entry {
            return false;
        }
        if pos.x == width - 1 && !is_exit {
            return false;
        }
    }
    true
}

pub fn build_grid(
    width: usize,
    height: usize,
    path: &[Position],
) -> Vec<Vec<TileType>> {
    let mut grid = vec![vec![TileType::Blocked; width]; height];
    let path_set: HashSet<Position> = path.iter().copied().collect();

    for &pos in path {
        grid[pos.y][pos.x] = TileType::Path;
    }

    let deltas: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    for &pos in path {
        for (dx, dy) in deltas {
            let nx = pos.x as isize + dx;
            let ny = pos.y as isize + dy;
            if nx >= 0 && nx < width as isize && ny >= 0 && ny < height as isize {
                let (nx, ny) = (nx as usize, ny as usize);
                if !path_set.contains(&Position { x: nx, y: ny }) && grid[ny][nx] == TileType::Blocked {
                    grid[ny][nx] = TileType::Buildable;
                }
            }
        }
    }

    grid
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    fn seeded_rng() -> StdRng {
        StdRng::seed_from_u64(42)
    }

    #[test]
    fn path_starts_at_left_edge() {
        let path = generate_path(20, 15, &mut seeded_rng());
        assert_eq!(path.first().unwrap().x, 0);
    }

    #[test]
    fn path_ends_at_right_edge() {
        let path = generate_path(20, 15, &mut seeded_rng());
        assert_eq!(path.last().unwrap().x, 19);
    }

    #[test]
    fn path_has_no_duplicates() {
        let path = generate_path(20, 15, &mut seeded_rng());
        let set: std::collections::HashSet<_> = path.iter().collect();
        assert_eq!(set.len(), path.len());
    }

    #[test]
    fn path_positions_are_adjacent() {
        let path = generate_path(20, 15, &mut seeded_rng());
        for pair in path.windows(2) {
            let dx = (pair[0].x as isize - pair[1].x as isize).unsigned_abs();
            let dy = (pair[0].y as isize - pair[1].y as isize).unsigned_abs();
            assert_eq!(dx + dy, 1, "non-adjacent: {:?} -> {:?}", pair[0], pair[1]);
        }
    }

    #[test]
    fn path_minimum_length() {
        let path = generate_path(20, 15, &mut seeded_rng());
        assert!(path.len() >= 25, "path too short: {}", path.len());
    }

    #[test]
    fn path_avoids_map_edges() {
        for seed in 0..20 {
            let mut rng = StdRng::seed_from_u64(seed);
            let path = generate_path(20, 15, &mut rng);
            for (i, pos) in path.iter().enumerate() {
                assert!(pos.y > 0 && pos.y < 14, "seed {seed}: tile {i} at y={} is on top/bottom edge", pos.y);
                if i > 0 {
                    assert!(pos.x > 0, "seed {seed}: tile {i} at x=0 is on left edge (not entry)");
                }
                if i < path.len() - 1 {
                    assert!(pos.x < 19, "seed {seed}: tile {i} at x=19 is on right edge (not exit)");
                }
            }
        }
    }

    #[test]
    fn grid_marks_path_tiles() {
        let path = generate_path(20, 15, &mut seeded_rng());
        let grid = build_grid(20, 15, &path);
        for pos in &path {
            assert_eq!(grid[pos.y][pos.x], TileType::Path);
        }
    }

    #[test]
    fn grid_has_buildable_tiles() {
        let path = generate_path(20, 15, &mut seeded_rng());
        let grid = build_grid(20, 15, &path);
        let has_buildable = grid.iter().any(|row| row.iter().any(|t| *t == TileType::Buildable));
        assert!(has_buildable);
    }
}
