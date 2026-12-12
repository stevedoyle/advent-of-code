use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::str::FromStr;

use aoc2026::*;

const DAY: u8 = 12;

/// The puzzle states the workshop is always a single instance of this room.
const ROOT: char = 'T';

type Grid<T> = Vec<Vec<T>>;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Room {
    /// Room names making up this room when deployed in recursive mode.
    recursive: Grid<char>,
    /// Open (`.`) cells when deployed in mundane mode.
    mundane: Grid<bool>,
}

#[derive(Debug, Clone)]
struct Workshop {
    /// Name of the room the whole workshop is a single instance of.
    root: char,
    rooms: HashMap<char, Room>,
}

fn parse_name(header: &str) -> Result<char, String> {
    let inner = header
        .trim()
        .strip_prefix("Room \"")
        .and_then(|s| s.strip_suffix("\":"))
        .ok_or_else(|| format!("bad room header: {header:?}"))?;
    let mut chars = inner.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => Ok(c),
        _ => Err(format!("room name must be one character: {header:?}")),
    }
}

fn parse_mundane(block: &str) -> Result<Grid<bool>, String> {
    block
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '.' => Ok(true),
                    '#' => Ok(false),
                    _ => Err(format!("bad mundane cell {c:?}")),
                })
                .collect()
        })
        .collect()
}

impl FromStr for Workshop {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let blocks: Vec<&str> = s
            .split("\n\n")
            .map(str::trim)
            .filter(|b| !b.is_empty())
            .collect();
        if blocks.len() % 3 != 0 {
            return Err(format!("expected 3 blocks per room, got {}", blocks.len()));
        }
        let mut rooms = HashMap::new();
        for chunk in blocks.chunks(3) {
            let name = parse_name(chunk[0])?;
            let recursive = chunk[1].lines().map(|l| l.chars().collect()).collect();
            let mundane = parse_mundane(chunk[2])?;
            if rooms.insert(name, Room { recursive, mundane }).is_some() {
                return Err(format!("duplicate room {name:?}"));
            }
        }
        if !rooms.contains_key(&ROOT) {
            return Err(format!("missing root room {ROOT:?}"));
        }
        Ok(Workshop { root: ROOT, rooms })
    }
}

fn parse_input(input: &str) -> Workshop {
    input.parse().expect("invalid input")
}

/// Brute-force expansion, only practical for small cases; used to cross-check the summaries.
#[cfg(test)]
impl Workshop {
    /// Replace every room name in `grid` with a full copy of that room's recursive grid.
    fn expand(&self, grid: &Grid<char>) -> Result<Grid<char>, String> {
        let mut out = Grid::new();
        for row in grid {
            let rooms = row
                .iter()
                .map(|c| {
                    self.rooms
                        .get(c)
                        .map(|r| &r.recursive)
                        .ok_or_else(|| format!("unknown room {c:?}"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let height = rooms.first().map_or(0, |r| r.len());
            for y in 0..height {
                out.push(rooms.iter().flat_map(|r| r[y].iter().copied()).collect());
            }
        }
        Ok(out)
    }

    /// Start from the root room's recursive grid and expand it `times` times.
    fn expand_root(&self, times: usize) -> Result<Grid<char>, String> {
        let mut grid = self.rooms[&self.root].recursive.clone();
        for _ in 0..times {
            grid = self.expand(&grid)?;
        }
        Ok(grid)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Side {
    N,
    E,
    S,
    W,
}

/// An opening on one side of a block; `usize` is the room index along that side.
type Port = (Side, usize);
/// Shortest step counts between pairs of connected ports of a block.
type Summary = HashMap<(Port, Port), u64>;
/// A port of the sub-block at (row, col) inside a larger block.
type Node = (usize, usize, Side, usize);

/// Distances between the four edge-centre openings of a single mundane room.
fn room_summary(room: &Room) -> Summary {
    let m = &room.mundane;
    let (n, c) = (m.len(), m.len() / 2);
    let cells = [
        (Side::N, (0, c)),
        (Side::E, (c, n - 1)),
        (Side::S, (n - 1, c)),
        (Side::W, (c, 0)),
    ];
    let mut out = Summary::new();
    for &(from, start) in &cells {
        let mut dist = vec![vec![u64::MAX; n]; n];
        dist[start.0][start.1] = 0;
        let mut queue = VecDeque::from([start]);
        while let Some((y, x)) = queue.pop_front() {
            let d = dist[y][x];
            let neighbours = [
                (y.wrapping_sub(1), x),
                (y + 1, x),
                (y, x.wrapping_sub(1)),
                (y, x + 1),
            ];
            for (ny, nx) in neighbours {
                if ny < n && nx < n && m[ny][nx] && dist[ny][nx] == u64::MAX {
                    dist[ny][nx] = d + 1;
                    queue.push_back((ny, nx));
                }
            }
        }
        for &(to, end) in &cells {
            if from != to && dist[end.0][end.1] != u64::MAX {
                out.insert(((from, 0), (to, 0)), dist[end.0][end.1]);
            }
        }
    }
    out
}

/// Which side of the enclosing block (and at which index) a sub-block port lies on, if any.
fn boundary_port((i, j, side, idx): Node, rooms_per_side: usize, sub_size: usize) -> Option<Port> {
    let last = rooms_per_side - 1;
    match side {
        Side::N if i == 0 => Some((Side::N, j * sub_size + idx)),
        Side::S if i == last => Some((Side::S, j * sub_size + idx)),
        Side::W if j == 0 => Some((Side::W, i * sub_size + idx)),
        Side::E if j == last => Some((Side::E, i * sub_size + idx)),
        _ => None,
    }
}

/// Summarise a block made of `grid` of sub-blocks, each `sub_size` rooms wide, given each
/// sub-block's own summary. Adjacent sub-blocks' openings line up, so they join with a 1-step edge.
fn combine(grid: &Grid<char>, subs: &HashMap<char, Summary>, sub_size: usize) -> Summary {
    let size = grid.len();
    let mut adj: HashMap<Node, Vec<(Node, u64)>> = HashMap::new();
    for (i, row) in grid.iter().enumerate() {
        for (j, name) in row.iter().enumerate() {
            for (&((s1, i1), (s2, i2)), &d) in &subs[name] {
                adj.entry((i, j, s1, i1))
                    .or_default()
                    .push(((i, j, s2, i2), d));
            }
        }
    }
    let nodes: Vec<Node> = adj.keys().copied().collect();
    for (i, j, side, idx) in nodes {
        let neighbour = match side {
            Side::E if j + 1 < size => (i, j + 1, Side::W, idx),
            Side::S if i + 1 < size => (i + 1, j, Side::N, idx),
            _ => continue,
        };
        if adj.contains_key(&neighbour) {
            adj.entry((i, j, side, idx))
                .or_default()
                .push((neighbour, 1));
            adj.entry(neighbour)
                .or_default()
                .push(((i, j, side, idx), 1));
        }
    }
    let boundary: HashMap<Node, Port> = adj
        .keys()
        .filter_map(|&n| boundary_port(n, size, sub_size).map(|p| (n, p)))
        .collect();
    let mut out = Summary::new();
    for (&start, &from) in &boundary {
        let mut dist: HashMap<Node, u64> = HashMap::from([(start, 0)]);
        let mut heap = BinaryHeap::from([Reverse((0u64, start))]);
        while let Some(Reverse((d, u))) = heap.pop() {
            if dist[&u] < d {
                continue;
            }
            for &(v, w) in &adj[&u] {
                let nd = d + w;
                if dist.get(&v).is_none_or(|&old| nd < old) {
                    dist.insert(v, nd);
                    heap.push(Reverse((nd, v)));
                }
            }
        }
        for (&end, &to) in &boundary {
            if end != start
                && let Some(&d) = dist.get(&end)
            {
                out.insert((from, to), d);
            }
        }
    }
    out
}

impl Workshop {
    /// Fewest steps from the left column to the right column after `expansions` recursive
    /// expansions and a mundane deployment. Works on per-block port summaries instead of the map.
    fn shortest_crossing(&self, expansions: usize) -> Option<u64> {
        let root = &self.rooms[&self.root].recursive;
        let mut subs: HashMap<char, Summary> = self
            .rooms
            .iter()
            .map(|(&name, room)| (name, room_summary(room)))
            .collect();
        let mut sub_size = 1;
        for _ in 0..expansions {
            subs = self
                .rooms
                .iter()
                .map(|(&name, room)| (name, combine(&room.recursive, &subs, sub_size)))
                .collect();
            sub_size *= root.len();
        }
        combine(root, &subs, sub_size)
            .into_iter()
            .filter(|&(((from, _), (to, _)), _)| from == Side::W && to == Side::E)
            .map(|(_, d)| d)
            .min()
    }
}

const EXPANSIONS: usize = 8;

fn solve_p1(input: &str) -> usize {
    let workshop = parse_input(input);
    workshop
        .shortest_crossing(EXPANSIONS)
        .expect("no path across the workshop") as usize
}

fn solve_p2(input: &str) -> usize {
    let _data = parse_input(input);
    0
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_example() {
        let w = parse_input(&read_test_input(DAY, 1));
        assert_eq!(w.root, 'T');
        assert_eq!(w.rooms.len(), 4);
        let t = &w.rooms[&'T'];
        assert_eq!(t.recursive.len(), 5);
        assert_eq!(t.recursive[2], "TTt2T".chars().collect::<Vec<_>>());
        assert_eq!(t.mundane[0], vec![false, false, true, false, false]);
        assert!(t.mundane.iter().all(|r| r.len() == 5));
    }

    #[test]
    fn expand_once_example() {
        let w = parse_input(&read_test_input(DAY, 1));
        let g = w.expand_root(1).unwrap();
        assert_eq!(g.len(), 25);
        assert!(g.iter().all(|r| r.len() == 25));
        // Each 5x5 block is the recursive grid of the room named at that spot in T.
        let t = &w.rooms[&'T'].recursive;
        for (by, trow) in t.iter().enumerate() {
            for (bx, name) in trow.iter().enumerate() {
                let room = &w.rooms[name].recursive;
                for (y, rrow) in room.iter().enumerate() {
                    assert_eq!(&g[by * 5 + y][bx * 5..bx * 5 + 5], rrow.as_slice());
                }
            }
        }
    }

    #[test]
    fn expand_zero_is_root_grid() {
        let w = parse_input(&read_test_input(DAY, 1));
        assert_eq!(w.expand_root(0).unwrap(), w.rooms[&'T'].recursive);
    }

    #[test]
    fn expand_unknown_room_errors() {
        let w = parse_input(&read_test_input(DAY, 1));
        assert!(w.expand(&vec![vec!['?']]).is_err());
    }

    #[test]
    fn parses_real_input() {
        let w = parse_input(&read_input(DAY));
        assert_eq!(w.root, 'T');
        assert_eq!(w.rooms.len(), 36);
        assert!(
            w.rooms
                .values()
                .all(|r| r.recursive.len() == 19 && r.mundane.len() == 19)
        );
    }

    #[test]
    fn part1() {
        assert_eq!(solve_p1(&read_test_input(DAY, 1)), 19472200);
    }

    #[test]
    fn crossing_without_expansion() {
        let w = parse_input(&read_test_input(DAY, 1));
        assert_eq!(w.shortest_crossing(0), Some(40));
    }

    #[test]
    fn part2() {
        assert_eq!(solve_p2(&read_test_input(DAY, 1)), 0);
    }
}
