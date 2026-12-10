use aoc2026::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::hash::{BuildHasherDefault, Hasher};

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

/// Most robots per region the compact search state supports.
const MAX_ROBOTS: usize = 16;

/// Sorted robot cell indices (`y * width + x`), padded with `u16::MAX`.
type State = [u16; MAX_ROBOTS];

/// Cheap multiplicative hasher (FxHash-style); states are small fixed arrays of integers.
#[derive(Default, Clone, Copy)]
struct FxHasher(u64);

impl Hasher for FxHasher {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(b as u64);
        }
    }
    fn write_u16(&mut self, n: u16) {
        self.write_u64(n as u64);
    }
    fn write_usize(&mut self, n: usize) {
        self.write_u64(n as u64);
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

type FxMap<K, V> = HashMap<K, V, BuildHasherDefault<FxHasher>>;

/// A region flattened for fast simulation: cells are indices, moves are table lookups.
struct Board {
    /// `neighbors[cell][dir]` is the open cell reached by moving `DIRS4[dir]`, or `NONE`.
    neighbors: Vec<[u16; 4]>,
    /// Shortest distance from each cell to its nearest shelter (`u16::MAX` if unreachable).
    to_shelter: Vec<u16>,
    robots: usize,
}

const NONE: u16 = u16::MAX;

impl Board {
    fn new(region: &Region) -> Self {
        let grid = &region.grid;
        assert!(region.robots.len() <= MAX_ROBOTS, "too many robots");
        assert!(grid.cells.len() < NONE as usize, "grid too large");
        let index = |p: Point| (p.y * grid.width + p.x) as usize;
        let mut neighbors = vec![[NONE; 4]; grid.cells.len()];
        for p in grid.points().filter(|&p| grid[p] == Tile::Open) {
            for (d, dir) in DIRS4.iter().enumerate() {
                let n = p + *dir;
                if grid.get(n) == Some(&Tile::Open) {
                    neighbors[index(p)][d] = index(n) as u16;
                }
            }
        }
        let mut to_shelter = vec![u16::MAX; grid.cells.len()];
        let mut queue = VecDeque::new();
        for &s in &region.shelters {
            to_shelter[index(s)] = 0;
            queue.push_back(index(s));
        }
        while let Some(c) = queue.pop_front() {
            for &n in neighbors[c].iter().filter(|&&n| n != NONE) {
                if to_shelter[n as usize] == u16::MAX {
                    to_shelter[n as usize] = to_shelter[c] + 1;
                    queue.push_back(n as usize);
                }
            }
        }
        Board { neighbors, to_shelter, robots: region.robots.len() }
    }

    fn state(&self, points: &[Point], width: i64) -> State {
        let mut state = [NONE; MAX_ROBOTS];
        for (slot, p) in state.iter_mut().zip(points) {
            *slot = (p.y * width + p.x) as u16;
        }
        state[..points.len()].sort_unstable();
        state
    }

    /// Admissible lower bound: the farthest any robot is from its nearest shelter.
    fn heuristic(&self, state: &State) -> usize {
        state[..self.robots]
            .iter()
            .map(|&c| self.to_shelter[c as usize] as usize)
            .max()
            .unwrap_or(0)
    }

    /// Broadcast one instruction (`dir` indexes `DIRS4`). Robots are resolved front-most first;
    /// a robot moves only if its target is open and unoccupied at that moment.
    /// `occupied` is scratch space of one flag per cell, all false on entry and exit.
    fn broadcast(&self, state: &State, dir: usize, occupied: &mut [bool]) -> State {
        let n = self.robots;
        for &c in &state[..n] {
            occupied[c as usize] = true;
        }
        // Cells are row-major, so "front-most first" is descending index for right/down and
        // ascending for up/left. Robots only ever block others along their own line of travel.
        let descending = matches!(DIRS4[dir], Point::RIGHT | Point::DOWN);
        let mut next = [NONE; MAX_ROBOTS];
        for i in 0..n {
            let c = state[if descending { n - 1 - i } else { i }];
            let target = self.neighbors[c as usize][dir];
            next[i] = if target != NONE && !occupied[target as usize] {
                occupied[c as usize] = false;
                occupied[target as usize] = true;
                target
            } else {
                c
            };
        }
        for &c in &next[..n] {
            occupied[c as usize] = false;
        }
        next[..n].sort_unstable();
        next
    }
}

/// Fewest broadcast instructions to put every robot on a shelter at the same time.
///
/// A* over sorted robot-position tuples. The heuristic is the largest distance from any robot
/// to its nearest shelter: each instruction moves a robot at most one tile, so it never
/// overestimates.
fn min_broadcast_moves(region: &Region) -> usize {
    let board = Board::new(region);
    let width = region.grid.width;
    let start = board.state(&region.robots, width);
    let goal = board.state(&region.shelters, width);

    let mut occupied = vec![false; board.neighbors.len()];
    let mut best: FxMap<State, usize> = FxMap::default();
    best.insert(start, 0);
    // Max-heap: smallest f first, then deepest g.
    let mut heap = BinaryHeap::from([(Reverse(board.heuristic(&start)), 0usize, start)]);
    while let Some((_, cost, state)) = heap.pop() {
        if state == goal {
            return cost;
        }
        if best[&state] < cost {
            continue;
        }
        for dir in 0..4 {
            let next = board.broadcast(&state, dir, &mut occupied);
            if next == state || best.get(&next).is_some_and(|&c| c <= cost + 1) {
                continue;
            }
            best.insert(next, cost + 1);
            heap.push((Reverse(cost + 1 + board.heuristic(&next)), cost + 1, next));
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
        let board = Board::new(&r);
        let w = r.grid.width;
        let d = DIRS4.iter().position(|&x| x == dir).unwrap();
        let mut occupied = vec![false; board.neighbors.len()];
        let next = board.broadcast(&board.state(&r.robots, w), d, &mut occupied);
        assert!(occupied.iter().all(|&o| !o), "scratch must be left clean");
        next[..r.robots.len()]
            .iter()
            .map(|&c| Point::new(c as i64 % w, c as i64 / w))
            .collect()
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
