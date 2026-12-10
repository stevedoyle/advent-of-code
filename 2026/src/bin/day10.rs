use aoc2026::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

const DAY: u8 = 10;

/// A single map tile. Robots and shelters sit on walkable tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    /// `#`: a crystal; nothing may enter.
    Crystal,
    /// `.`, `@` or `S`: robots may stand here.
    Open,
}

/// One isolated region of the lakebed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Region {
    grid: Grid<Tile>,
    /// Starting positions of the robots, in row-major order.
    robots: Vec<Point>,
    /// Shelter positions, in row-major order.
    shelters: Vec<Point>,
}

/// Parse one region (a block of map lines). Panics on an unknown tile character.
fn parse_region(input: &str) -> Region {
    let raw = Grid::parse(input);
    let grid = Grid {
        width: raw.width,
        height: raw.height,
        cells: raw
            .cells
            .iter()
            .map(|&b| match b {
                b'#' => Tile::Crystal,
                b'.' | b'@' | b'S' => Tile::Open,
                _ => panic!("unknown tile {:?}", b as char),
            })
            .collect(),
    };
    let positions = |tile: u8| -> Vec<Point> {
        raw.iter()
            .filter(|&(_, &b)| b == tile)
            .map(|(p, _)| p)
            .collect()
    };
    Region {
        grid,
        robots: positions(b'@'),
        shelters: positions(b'S'),
    }
}

/// Parse the whole input: regions separated by blank lines.
fn parse_input(input: &str) -> Vec<Region> {
    input
        .split("\n\n")
        .filter(|r| !r.trim().is_empty())
        .map(parse_region)
        .collect()
}

/// Distance used for unreachable shelters; large but safe to add up.
const UNREACHABLE: usize = usize::MAX / 64;

/// BFS distance from `start` to every shelter, in `region.shelters` order.
fn shelter_distances(region: &Region, start: Point) -> Vec<usize> {
    let grid = &region.grid;
    let mut dist: Grid<Option<usize>> = Grid::new(grid.width, grid.height, None);
    dist[start] = Some(0);
    let mut queue = VecDeque::from([start]);
    while let Some(p) = queue.pop_front() {
        let d = dist[p].unwrap();
        for n in p.neighbors4() {
            if grid.get(n) == Some(&Tile::Open) && dist[n].is_none() {
                dist[n] = Some(d + 1);
                queue.push_back(n);
            }
        }
    }
    region
        .shelters
        .iter()
        .map(|&s| dist[s].unwrap_or(UNREACHABLE))
        .collect()
}

/// Cheapest one-to-one assignment of rows to columns of a square cost matrix (bitmask DP).
fn min_assignment(cost: &[Vec<usize>]) -> usize {
    let n = cost.len();
    let mut dp = vec![usize::MAX; 1 << n];
    dp[0] = 0;
    for mask in 0..(1usize << n) {
        if dp[mask] == usize::MAX {
            continue;
        }
        let robot = mask.count_ones() as usize;
        if robot == n {
            continue;
        }
        for shelter in (0..n).filter(|s| mask & (1 << s) == 0) {
            let next = mask | (1 << shelter);
            dp[next] = dp[next].min(dp[mask] + cost[robot][shelter]);
        }
    }
    dp[(1 << n) - 1]
}

/// Fewest instructions to move every robot in one region onto its own shelter.
///
/// Robots move one at a time, so the total is the sum of path lengths: a minimum-cost
/// matching of robots to shelters over BFS distances.
fn min_moves(region: &Region) -> usize {
    assert_eq!(
        region.robots.len(),
        region.shelters.len(),
        "robots and shelters must pair up"
    );
    let cost: Vec<Vec<usize>> = region
        .robots
        .iter()
        .map(|&r| shelter_distances(region, r))
        .collect();
    min_assignment(&cost)
}

fn solve_p1(input: &str) -> usize {
    parse_input(input).iter().map(min_moves).product()
}

/// Broadcast one instruction to every robot. Robots are resolved front-most first; a robot
/// moves only if its target is open and unoccupied at that moment. Returns sorted positions.
fn broadcast(grid: &Grid<Tile>, robots: &[Point], dir: Point) -> Vec<Point> {
    let mut order = robots.to_vec();
    order.sort_by_key(|p| Reverse(p.x * dir.x + p.y * dir.y));
    let mut occupied: HashSet<Point> = robots.iter().copied().collect();
    let mut next: Vec<Point> = order
        .into_iter()
        .map(|p| {
            let target = p + dir;
            if grid.get(target) == Some(&Tile::Open) && !occupied.contains(&target) {
                occupied.remove(&p);
                occupied.insert(target);
                target
            } else {
                p
            }
        })
        .collect();
    next.sort();
    next
}

/// Fewest broadcast instructions to put every robot on a shelter at the same time.
///
/// A* over sorted robot-position tuples. The heuristic is the largest distance from any robot
/// to its nearest shelter (multi-source BFS ignoring robots): each instruction moves a robot
/// at most one tile, so it never overestimates.
fn min_broadcast_moves(region: &Region) -> usize {
    let grid = &region.grid;
    let mut to_shelter: Grid<Option<usize>> = Grid::new(grid.width, grid.height, None);
    let mut queue = VecDeque::new();
    for &s in &region.shelters {
        to_shelter[s] = Some(0);
        queue.push_back(s);
    }
    while let Some(p) = queue.pop_front() {
        let d = to_shelter[p].unwrap();
        for n in p.neighbors4() {
            if grid.get(n) == Some(&Tile::Open) && to_shelter[n].is_none() {
                to_shelter[n] = Some(d + 1);
                queue.push_back(n);
            }
        }
    }
    let heuristic = |robots: &[Point]| {
        robots
            .iter()
            .map(|&p| to_shelter[p].unwrap_or(UNREACHABLE))
            .max()
            .unwrap_or(0)
    };

    let mut start = region.robots.clone();
    start.sort();
    let mut goal = region.shelters.clone();
    goal.sort();

    let mut best: HashMap<Vec<Point>, usize> = HashMap::from([(start.clone(), 0)]);
    let mut heap = BinaryHeap::from([(Reverse(heuristic(&start)), Reverse(0), start)]);
    while let Some((_, Reverse(cost), state)) = heap.pop() {
        if state == goal {
            return cost;
        }
        if best[&state] < cost {
            continue;
        }
        for dir in DIRS4 {
            let next = broadcast(grid, &state, dir);
            if next == state || best.get(&next).is_some_and(|&c| c <= cost + 1) {
                continue;
            }
            best.insert(next.clone(), cost + 1);
            heap.push((Reverse(cost + 1 + heuristic(&next)), Reverse(cost + 1), next));
        }
    }
    panic!("no way to shelter every robot");
}

fn solve_p2(input: &str) -> usize {
    parse_input(input).iter().map(min_broadcast_moves).product()
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_regions() -> Vec<Region> {
        parse_input(&read_test_input(DAY, 1))
    }

    #[test]
    fn parses_three_regions() {
        assert_eq!(example_regions().len(), 3);
    }

    #[test]
    fn parses_region_dimensions_and_counts() {
        let r = example_regions();
        assert_eq!((r[0].grid.width, r[0].grid.height), (19, 7));
        assert_eq!((r[0].robots.len(), r[0].shelters.len()), (3, 3));
        assert_eq!((r[1].grid.width, r[1].grid.height), (25, 7));
        assert_eq!((r[1].robots.len(), r[1].shelters.len()), (4, 4));
        assert_eq!((r[2].grid.width, r[2].grid.height), (25, 9));
        assert_eq!((r[2].robots.len(), r[2].shelters.len()), (3, 3));
    }

    #[test]
    fn parses_positions_row_major() {
        let r = parse_region("#####\n#@.S#\n#.#.#\n#S.@#\n#####");
        assert_eq!(r.robots, vec![Point::new(1, 1), Point::new(3, 3)]);
        assert_eq!(r.shelters, vec![Point::new(3, 1), Point::new(1, 3)]);
        assert_eq!(r.grid[Point::new(0, 0)], Tile::Crystal);
        assert_eq!(r.grid[Point::new(1, 1)], Tile::Open);
        assert_eq!(r.grid[Point::new(2, 2)], Tile::Crystal);
    }

    #[test]
    #[should_panic(expected = "unknown tile")]
    fn rejects_unknown_tile() {
        parse_region("#?#");
    }

    #[test]
    fn robot_next_to_shelter() {
        assert_eq!(min_moves(&parse_region("####\n#@S#\n####")), 1);
    }

    #[test]
    fn matching_beats_greedy() {
        // Row: S1 . A S2 B. Robot A is nearest S2 (1) but B can only reach S2 cheaply (1).
        // Greedy: A->S2 (1) then B->S1 (4) = 5. Optimal: A->S1 (2), B->S2 (1) = 3.
        let r = parse_region("#######\n#S.@S@#\n#######");
        assert_eq!(min_moves(&r), 3);
    }

    #[test]
    fn part1_region1() {
        assert_eq!(min_moves(&example_regions()[0]), 28);
    }

    #[test]
    fn part1_region2() {
        assert_eq!(min_moves(&example_regions()[1]), 36);
    }

    #[test]
    fn part1_region3() {
        assert_eq!(min_moves(&example_regions()[2]), 48);
    }

    #[test]
    fn part1() {
        assert_eq!(solve_p1(&read_test_input(DAY, 1)), 28 * 36 * 48);
    }

    fn step(map: &str, dir: Point) -> Vec<Point> {
        let r = parse_region(map);
        broadcast(&r.grid, &r.robots, dir)
    }

    #[test]
    fn broadcast_blocked_by_wall() {
        assert_eq!(step("####\n#@.#\n####", Point::LEFT), vec![Point::new(1, 1)]);
    }

    #[test]
    fn broadcast_moves_column_together() {
        let moved = step("#####\n#@@.#\n#####", Point::RIGHT);
        assert_eq!(moved, vec![Point::new(2, 1), Point::new(3, 1)]);
    }

    #[test]
    fn broadcast_blocked_by_stuck_robot() {
        let moved = step("####\n#@@#\n####", Point::RIGHT);
        assert_eq!(moved, vec![Point::new(1, 1), Point::new(2, 1)]);
    }

    #[test]
    fn single_robot_broadcast_matches_walking_distance() {
        let r = parse_region("#####\n#@.S#\n#####");
        assert_eq!(min_broadcast_moves(&r), 2);
    }

    #[test]
    fn part2_region1() {
        assert_eq!(min_broadcast_moves(&example_regions()[0]), 21);
    }

    #[test]
    fn part2_region2() {
        assert_eq!(min_broadcast_moves(&example_regions()[1]), 16);
    }

    #[test]
    fn part2_region3() {
        assert_eq!(min_broadcast_moves(&example_regions()[2]), 34);
    }

    #[test]
    fn part2() {
        assert_eq!(solve_p2(&read_test_input(DAY, 1)), 21 * 16 * 34);
    }
}
