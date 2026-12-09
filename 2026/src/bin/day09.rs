use aoc2026::*;

const DAY: u8 = 9;

/// A single mainboard tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    /// `#`: an obstruction.
    Obstruction,
    /// `.`: a damaged trace whose shape is unknown.
    Damaged,
    /// `|`
    Vertical,
    /// `-`
    Horizontal,
    /// `F`: connects south and east.
    SouthEast,
    /// `7`: connects south and west.
    SouthWest,
    /// `L`: connects north and east.
    NorthEast,
    /// `J`: connects north and west.
    NorthWest,
}

impl Tile {
    fn from_char(c: char) -> Option<Tile> {
        Some(match c {
            '#' => Tile::Obstruction,
            '.' => Tile::Damaged,
            '|' => Tile::Vertical,
            '-' => Tile::Horizontal,
            'F' => Tile::SouthEast,
            '7' => Tile::SouthWest,
            'L' => Tile::NorthEast,
            'J' => Tile::NorthWest,
            _ => return None,
        })
    }
}

/// Connection bits, indexed like [`DIRS4`]: up, right, down, left.
const UP: u8 = 1 << 0;
const RIGHT: u8 = 1 << 1;
const DOWN: u8 = 1 << 2;
const LEFT: u8 = 1 << 3;

/// Every shape a damaged trace could have.
const TRACES: [Tile; 6] = [
    Tile::Vertical,
    Tile::Horizontal,
    Tile::SouthEast,
    Tile::SouthWest,
    Tile::NorthEast,
    Tile::NorthWest,
];

impl Tile {
    /// Directions this tile connects to, as a bitmask. Non-traces connect nowhere.
    fn connections(self) -> u8 {
        match self {
            Tile::Obstruction | Tile::Damaged => 0,
            Tile::Vertical => UP | DOWN,
            Tile::Horizontal => LEFT | RIGHT,
            Tile::SouthEast => DOWN | RIGHT,
            Tile::SouthWest => DOWN | LEFT,
            Tile::NorthEast => UP | RIGHT,
            Tile::NorthWest => UP | LEFT,
        }
    }

    /// The trace shape connecting exactly the directions in `mask`, if there is one.
    fn from_connections(mask: u8) -> Option<Tile> {
        TRACES.into_iter().find(|t| t.connections() == mask)
    }

    /// Base print time in microseconds. Obstructions and damaged tiles print nothing.
    fn base_time(self) -> usize {
        match self {
            Tile::Obstruction | Tile::Damaged => 0,
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::SouthEast => 5,
            Tile::SouthWest => 7,
            Tile::NorthEast => 11,
            Tile::NorthWest => 13,
        }
    }
}

/// Shapes the damaged tile at `p` could take, given its known neighbours.
///
/// A neighbour that is off the board, an obstruction, or a trace that does not point
/// at `p` rules out connecting that way; a trace that does point at `p` requires it.
/// Damaged neighbours impose no constraint.
fn candidates(board: &Grid<Tile>, p: Point) -> Vec<Tile> {
    let (mut required, mut forbidden) = (0u8, 0u8);
    for (i, &dir) in DIRS4.iter().enumerate() {
        let bit = 1u8 << i;
        let facing_back = 1u8 << ((i + 2) % 4);
        match board.get(p + dir) {
            None | Some(Tile::Obstruction) => forbidden |= bit,
            Some(Tile::Damaged) => {}
            Some(neighbour) if neighbour.connections() & facing_back != 0 => required |= bit,
            Some(_) => forbidden |= bit,
        }
    }
    TRACES
        .into_iter()
        .filter(|t| t.connections() & required == required && t.connections() & forbidden == 0)
        .collect()
}

/// Repeatedly fixes damaged tiles that only one shape can fit, until none change.
fn deduce(board: &mut Grid<Tile>) {
    loop {
        let mut changed = false;
        for p in board.find_all(|&t| t == Tile::Damaged) {
            if let [tile] = candidates(board, p)[..] {
                board[p] = tile;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
}

/// Edge state: not yet decided, part of the loop, or not part of the loop.
const UNKNOWN: u8 = 0;
const ON: u8 = 1;
const OFF: u8 = 2;

/// The fixed shape of the board: which tiles are traces, and how they are laid out.
///
/// The loop is modelled as a choice of edges between adjacent traces. Edge `2 * i` joins
/// tile `i` to the tile on its right and edge `2 * i + 1` joins it to the tile below.
/// Every trace needs exactly two edges, and together they must form a single cycle.
struct Circuit {
    width: usize,
    height: usize,
    active: Vec<bool>,
    traces: usize,
}

impl Circuit {
    fn new(board: &Grid<Tile>) -> Circuit {
        Circuit {
            width: board.width as usize,
            height: board.height as usize,
            active: board
                .cells
                .iter()
                .map(|&t| t != Tile::Obstruction)
                .collect(),
            traces: board
                .cells
                .iter()
                .filter(|&&t| t != Tile::Obstruction)
                .count(),
        }
    }

    /// The edge leaving tile `i` in direction `d` (an index into [`DIRS4`]), if on the board.
    fn edge(&self, i: usize, d: usize) -> Option<usize> {
        let (x, y) = (i % self.width, i / self.width);
        match d {
            0 => (y > 0).then(|| 2 * (i - self.width) + 1),
            1 => (x + 1 < self.width).then(|| 2 * i),
            2 => (y + 1 < self.height).then(|| 2 * i + 1),
            _ => (x > 0).then(|| 2 * (i - 1)),
        }
    }

    fn ends(&self, e: usize) -> (usize, usize) {
        let i = e / 2;
        (i, if e % 2 == 0 { i + 1 } else { i + self.width })
    }

    /// Edges between two traces start undecided; every other edge is off.
    fn initial_edges(&self) -> Vec<u8> {
        (0..2 * self.active.len())
            .map(|e| {
                let (a, b) = self.ends(e);
                let on_board = if e % 2 == 0 {
                    a % self.width + 1 < self.width
                } else {
                    b < self.active.len()
                };
                if on_board && self.active[a] && self.active[b] {
                    UNKNOWN
                } else {
                    OFF
                }
            })
            .collect()
    }

    /// Decides edge `e`, queueing its end tiles for checking. False on a contradiction.
    fn set(&self, edges: &mut [u8], work: &mut Vec<usize>, e: usize, state: u8) -> bool {
        if edges[e] != UNKNOWN {
            return edges[e] == state;
        }
        edges[e] = state;
        let (a, b) = self.ends(e);
        work.extend([a, b]);
        true
    }

    /// Every trace needs exactly two edges: once it has two, the rest are off, and once only
    /// two remain possible, both are on.
    fn propagate(&self, edges: &mut [u8], work: &mut Vec<usize>) -> bool {
        while let Some(i) = work.pop() {
            let (mut on, mut unknown) = (0, 0);
            for d in 0..4 {
                match self.edge(i, d).map(|e| edges[e]) {
                    Some(ON) => on += 1,
                    Some(UNKNOWN) => unknown += 1,
                    _ => {}
                }
            }
            if on > 2 || on + unknown < 2 {
                return false;
            }
            if unknown == 0 {
                continue;
            }
            let state = if on == 2 {
                OFF
            } else if on + unknown == 2 {
                ON
            } else {
                continue;
            };
            for d in 0..4 {
                if let Some(e) = self.edge(i, d)
                    && edges[e] == UNKNOWN
                    && !self.set(edges, work, e, state)
                {
                    return false;
                }
            }
        }
        true
    }

    /// Rules out edges that would close a loop before it covers every trace, and fails if
    /// one is already closed. Newly decided edges are queued in `work`.
    fn prune_loops(&self, edges: &mut [u8], work: &mut Vec<usize>) -> bool {
        let mut parent: Vec<usize> = (0..self.active.len()).collect();
        let mut size = vec![1usize; self.active.len()];
        fn find(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        for e in (0..edges.len()).filter(|&e| edges[e] == ON) {
            let (a, b) = self.ends(e);
            let (a, b) = (find(&mut parent, a), find(&mut parent, b));
            if a == b {
                if size[a] < self.traces {
                    return false;
                }
            } else {
                parent[b] = a;
                size[a] += size[b];
            }
        }
        for e in 0..edges.len() {
            if edges[e] != UNKNOWN {
                continue;
            }
            let (a, b) = self.ends(e);
            let (a, b) = (find(&mut parent, a), find(&mut parent, b));
            if a == b && size[a] < self.traces && !self.set(edges, work, e, OFF) {
                return false;
            }
        }
        true
    }

    /// Propagates, then branches on an undecided edge until every trace is in one loop.
    fn search(&self, mut edges: Vec<u8>, mut work: Vec<usize>) -> Option<Vec<u8>> {
        loop {
            if !self.propagate(&mut edges, &mut work) || !self.prune_loops(&mut edges, &mut work) {
                return None;
            }
            if work.is_empty() {
                break;
            }
        }
        let Some(e) = edges.iter().position(|&s| s == UNKNOWN) else {
            return Some(edges);
        };
        [ON, OFF].into_iter().find_map(|state| {
            let (mut next, mut work) = (edges.clone(), Vec::new());
            self.set(&mut next, &mut work, e, state);
            self.search(next, work)
        })
    }

    /// Finds a single loop through every trace that agrees with the known tiles.
    fn solve(&self, board: &Grid<Tile>) -> Option<Vec<u8>> {
        let mut edges = self.initial_edges();
        let mut work = Vec::new();
        for (i, &tile) in board.cells.iter().enumerate() {
            if tile == Tile::Obstruction {
                continue;
            }
            work.push(i);
            if tile == Tile::Damaged {
                continue;
            }
            for d in 0..4 {
                let state = if tile.connections() & (1 << d) != 0 {
                    ON
                } else {
                    OFF
                };
                match self.edge(i, d) {
                    Some(e) => {
                        if !self.set(&mut edges, &mut work, e, state) {
                            return None;
                        }
                    }
                    None if state == ON => return None,
                    None => {}
                }
            }
        }
        self.search(edges, work)
    }

    /// The tile at `i` implied by the chosen edges.
    fn tile(&self, edges: &[u8], i: usize) -> Tile {
        if !self.active[i] {
            return Tile::Obstruction;
        }
        let mask = (0..4)
            .filter(|&d| self.edge(i, d).is_some_and(|e| edges[e] == ON))
            .fold(0, |mask, d| mask | 1 << d);
        Tile::from_connections(mask).expect("every trace has exactly two connections")
    }
}

/// Repairs every damaged trace so that all traces form a single closed loop.
///
/// Panics if no such repair exists.
fn repair(board: &Grid<Tile>) -> Grid<Tile> {
    let circuit = Circuit::new(board);
    let edges = circuit
        .solve(board)
        .expect("no repair forms a single closed loop");
    let mut repaired = board.clone();
    for (i, cell) in repaired.cells.iter_mut().enumerate() {
        *cell = circuit.tile(&edges, i);
    }
    repaired
}

/// Total print time in microseconds.
///
/// Each tile's base time is multiplied by `1 + row + 1000 * column`.
fn print_time(board: &Grid<Tile>) -> usize {
    board
        .iter()
        .map(|(p, tile)| tile.base_time() * (1 + p.y + 1000 * p.x) as usize)
        .sum()
}

/// Parses the mainboard into a grid of tiles.
///
/// Panics on an unknown character or a ragged (non-rectangular) board.
fn parse_input(input: &str) -> Grid<Tile> {
    Grid::parse_with(input, |b| {
        Tile::from_char(b as char).unwrap_or_else(|| panic!("invalid tile {:?}", b as char))
    })
}

fn solve_p1(input: &str) -> usize {
    let mut board = parse_input(input);
    deduce(&mut board);
    print_time(&board)
}

fn solve_p2(input: &str) -> usize {
    print_time(&repair(&parse_input(input)))
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_tile_kind() {
        use Tile::*;
        let grid = parse_input("#.|-\nF7LJ\n");
        assert_eq!((grid.width, grid.height), (4, 2));
        assert_eq!(
            grid.cells,
            vec![
                Obstruction,
                Damaged,
                Vertical,
                Horizontal, //
                SouthEast,
                SouthWest,
                NorthEast,
                NorthWest,
            ]
        );
    }

    #[test]
    fn parses_empty_input_as_empty_grid() {
        let grid = parse_input("");
        assert_eq!((grid.width, grid.height), (0, 0));
        assert!(grid.cells.is_empty());
    }

    #[test]
    fn indexes_by_point() {
        let grid = parse_input("#.\n|-\n");
        assert_eq!(grid[Point::new(0, 0)], Tile::Obstruction);
        assert_eq!(grid[Point::new(1, 1)], Tile::Horizontal);
    }

    #[test]
    #[should_panic(expected = "invalid tile 'x'")]
    fn parse_rejects_unknown_tile() {
        parse_input("...\n..x\n");
    }

    #[test]
    #[should_panic(expected = "grid rows have different lengths")]
    fn parse_rejects_ragged_board() {
        parse_input("...\n..\n");
    }

    #[test]
    fn print_time_of_repaired_board() {
        // Worked example from the puzzle text.
        assert_eq!(print_time(&parse_input("F-7\n|#|\nL-J\n")), 50104);
    }

    #[test]
    fn print_time_ignores_obstructions_and_damaged_tiles() {
        assert_eq!(print_time(&parse_input("#.\n.#\n")), 0);
    }

    #[test]
    fn print_time_of_empty_board_is_zero() {
        assert_eq!(print_time(&parse_input("")), 0);
    }

    #[test]
    fn print_time_applies_column_factor() {
        // `J` (13) in row 25, column 2 has factor 1 + 25 + 2000 = 2026.
        let mut rows = vec!["###"; 26];
        rows[25] = "##J";
        assert_eq!(print_time(&parse_input(&rows.join("\n"))), 13 * 2026);
    }

    #[test]
    fn deduce_fills_corners_from_the_board_edge() {
        let mut grid = parse_input("..\n..\n");
        deduce(&mut grid);
        use Tile::*;
        assert_eq!(grid.cells, vec![SouthEast, SouthWest, NorthEast, NorthWest]);
    }

    #[test]
    fn deduce_chains_through_newly_fixed_tiles() {
        // The top row resolves left to right: F, then `-` between F and 7, then 7.
        let mut grid = parse_input("...\n|#|\n...\n");
        deduce(&mut grid);
        assert_eq!(
            grid.cells[..3],
            [Tile::SouthEast, Tile::Horizontal, Tile::SouthWest]
        );
    }

    #[test]
    fn deduce_leaves_ambiguous_tiles_alone() {
        let mut grid = parse_input("#.#\n...\n#.#\n");
        let before = grid.clone();
        deduce(&mut grid);
        assert_eq!(grid, before);
    }

    // Examples from the puzzle text (https://adventofcode.com/2026/day/9).
    // Expected values are print times in microseconds.

    #[test]
    fn part1_example_with_deductions() {
        let input = "\
...#..
......
F...F.
L..7..
......
...#..
";
        assert_eq!(solve_p1(input), 290521);
    }

    #[test]
    fn part1_tiny_board_already_repaired() {
        let input = "\
F-7
|#|
L-J
";
        assert_eq!(solve_p1(input), 50104);
    }

    #[test]
    fn part1_larger_board() {
        let input = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";
        assert_eq!(solve_p1(input), 1853455);
    }

    #[test]
    fn part1_obstructions_and_undeducible_tiles_cost_nothing() {
        assert_eq!(solve_p1("#.#\n...\n#.#\n"), 0);
    }

    #[test]
    fn part1_position_factor_is_one_plus_row_plus_1000_per_column() {
        // `|` costs 2: (row 0, col 0) -> 2 * 1; (row 1, col 0) -> 2 * 2.
        assert_eq!(solve_p1("|\n|\n"), 2 + 4);
        // `-` costs 3: (row 0, col 1) -> 3 * 1001.
        assert_eq!(solve_p1("#-\n"), 3003);
    }

    // Part 2 examples from https://adventofcode.com/2026/day/9#part2.
    // All traces must form a single closed loop.

    const EXAMPLE_1: &str = "\
...#..
......
F...F.
L..7..
......
...#..
";

    const EXAMPLE_1_LOOP: &str = "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ
";

    const LARGER: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    const LARGER_LOOP: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J
";

    #[test]
    fn part2_example_forms_single_loop() {
        assert_eq!(solve_p2(EXAMPLE_1), 662985);
    }

    #[test]
    fn part2_larger_example_forms_single_loop() {
        assert_eq!(solve_p2(LARGER), 2663193);
    }

    #[test]
    fn part2_already_a_single_loop_is_unchanged() {
        // No damaged tiles: the board is its own repair.
        assert_eq!(solve_p2("F-7\n|#|\nL-J\n"), 50104);
        assert_eq!(
            solve_p2(EXAMPLE_1_LOOP),
            print_time(&parse_input(EXAMPLE_1_LOOP))
        );
    }

    #[test]
    fn print_time_matches_puzzle_totals_for_repaired_loops() {
        assert_eq!(print_time(&parse_input(EXAMPLE_1_LOOP)), 662985);
        assert_eq!(print_time(&parse_input(LARGER_LOOP)), 2663193);
    }

    #[test]
    fn part2_is_at_least_part1() {
        // Repairing every damaged trace only adds printed tiles.
        for input in [EXAMPLE_1, LARGER] {
            assert!(solve_p2(input) >= solve_p1(input));
        }
    }
}
