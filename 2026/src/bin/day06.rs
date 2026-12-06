use aoc2026::*;

const DAY: u8 = 6;

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Each light ID mapped to the IDs of the lights wired to it.
type Lights = BTreeMap<usize, BTreeSet<usize>>;

/// Parse lines like `6-9,8` (light 6 is wired to 9 and 8). Connections are
/// undirected, so each one is recorded in both directions.
fn parse_input(input: &str) -> Lights {
    let mut lights = Lights::new();
    for line in input.lines().filter(|line| !line.trim().is_empty()) {
        let (id, neighbours) = line.split_once('-').expect("missing '-' in line");
        let id: usize = id.trim().parse().expect("failed to parse light ID");
        lights.entry(id).or_default();
        for neighbour in neighbours.split(',').filter(|s| !s.trim().is_empty()) {
            let neighbour: usize = neighbour.trim().parse().expect("failed to parse light ID");
            lights.entry(id).or_default().insert(neighbour);
            lights.entry(neighbour).or_default().insert(id);
        }
    }
    lights
}

/// Number of edges on the shortest path from `start` to every light (BFS).
/// In a square grid this is the Manhattan distance.
fn distances_from(lights: &Lights, start: usize) -> BTreeMap<usize, usize> {
    let mut distances = BTreeMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(current) = queue.pop_front() {
        let next = distances[&current] + 1;
        for &neighbour in &lights[&current] {
            if let Entry::Vacant(entry) = distances.entry(neighbour) {
                entry.insert(next);
                queue.push_back(neighbour);
            }
        }
    }
    distances
}

/// A position on the oriented grid.
type Coord = (i64, i64);

/// Where lights 1, 2 and 3 must be placed to orient the grid.
type Anchors = [(usize, Coord); 3];

/// Place every light on a square grid, with one corner at (0, 0). The grid's
/// orientation is arbitrary; only the layout is meaningful.
fn grid_positions(lights: &Lights) -> BTreeMap<usize, Coord> {
    // The 4 corners are the lights with only 2 neighbours.
    let mut corners = lights
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&id, _)| id);
    let origin = corners.next().expect("No corners found");
    let from_origin = distances_from(lights, origin);

    // The corner nearest the origin is adjacent to it, `side` steps away.
    let adjacent = corners
        .min_by_key(|corner| from_origin[corner])
        .expect("Fewer than 2 corners");
    let from_adjacent = distances_from(lights, adjacent);
    let side = from_origin[&adjacent] as i64;

    // With the origin at (0, 0) and the adjacent corner at (0, side):
    //   from_origin = row + col, from_adjacent = row + (side - col).
    lights
        .keys()
        .map(|&id| {
            let (d0, d1) = (from_origin[&id] as i64, from_adjacent[&id] as i64);
            (id, ((d0 + d1 - side) / 2, (d0 - d1 + side) / 2))
        })
        .collect()
}

fn solve_p1(input: &str) -> usize {
    let positions = grid_positions(&parse_input(input));
    let middle = positions.values().map(|&(row, _)| row).max().unwrap() / 2;
    positions
        .into_iter()
        .find_map(|(id, position)| (position == (middle, middle)).then_some(id))
        .expect("No middle light found")
}

/// The 8 ways to rotate and/or flip a grid: the images of the row and column
/// axes.
const ORIENTATIONS: [(Coord, Coord); 8] = [
    ((1, 0), (0, 1)),
    ((1, 0), (0, -1)),
    ((-1, 0), (0, 1)),
    ((-1, 0), (0, -1)),
    ((0, 1), (1, 0)),
    ((0, 1), (-1, 0)),
    ((0, -1), (1, 0)),
    ((0, -1), (-1, 0)),
];

/// Orient the grid (flipping and rotating as needed) so the anchor lights sit at
/// their coordinates, then return the coordinates of `target`.
fn locate(input: &str, anchors: Anchors, target: usize) -> Coord {
    let positions = grid_positions(&parse_input(input));
    let place = |(row_axis, col_axis): (Coord, Coord), (id, anchor): (usize, Coord), light| {
        let (r, c) = positions[&light];
        let (r0, c0) = positions[&id];
        let (dr, dc) = (r - r0, c - c0);
        (
            anchor.0 + dr * row_axis.0 + dc * col_axis.0,
            anchor.1 + dr * row_axis.1 + dc * col_axis.1,
        )
    };

    let orientation = ORIENTATIONS
        .into_iter()
        .find(|&orientation| {
            anchors
                .iter()
                .all(|&(id, coord)| place(orientation, anchors[0], id) == coord)
        })
        .expect("No orientation matches the anchors");
    place(orientation, anchors[0], target)
}

/// Coordinates of light 2026 on the grid oriented by lights 1, 2 and 3.
fn solve_p2(input: &str) -> String {
    let anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let (x, y) = locate(input, anchors, 2026);
    format!("{x},{y}")
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_example() {
        let lights = parse_input(&read_test_input(DAY, 1));
        assert_eq!(lights.len(), 9);
        let neighbours = |id: usize| lights[&id].iter().copied().collect::<Vec<_>>();
        assert_eq!(neighbours(6), [1, 5, 8, 9]);
        assert_eq!(neighbours(4), [1, 9]);
        assert_eq!(neighbours(3), [1, 8]);
        // 12 undirected edges in a 3x3 grid, each stored twice.
        assert_eq!(lights.values().map(BTreeSet::len).sum::<usize>(), 24);
    }

    #[test]
    fn parse_is_symmetric_and_tolerates_blank_lines() {
        let lights = parse_input("1-2,3\n\n2-3\n");
        assert_eq!(lights[&1], BTreeSet::from([2, 3]));
        assert_eq!(lights[&2], BTreeSet::from([1, 3]));
        assert_eq!(lights[&3], BTreeSet::from([1, 2]));
    }

    #[test]
    fn part1() {
        assert_eq!(solve_p1(&read_test_input(DAY, 1)), 6);
    }

    /// Connections are undirected, so listing each edge once in either
    /// direction must give the same answer as the example.
    #[test]
    fn part1_edge_direction_does_not_matter() {
        let reversed = "8-7\n9-6\n8-6\n1-4\n6-1\n7-5\n2-5\n6-5\n4-9\n9-2\n3-1\n3-8\n";
        assert_eq!(solve_p1(reversed), 6);
    }

    /// Example anchors from the puzzle text.
    const EXAMPLE_ANCHORS: Anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

    #[test]
    fn part2_example_target() {
        let input = read_test_input(DAY, 1);
        assert_eq!(locate(&input, EXAMPLE_ANCHORS, 7), (12, 22));
    }

    /// The example grid is
    /// ```text
    /// 4--9--2
    /// 1--6--5
    /// 3--8--7
    /// ```
    /// and light 1 is at (11,20), so rows run along +x and columns along +y.
    #[test]
    fn part2_example_every_light() {
        let input = read_test_input(DAY, 1);
        let expected = [
            (4, (10, 20)),
            (9, (10, 21)),
            (2, (10, 22)),
            (1, (11, 20)),
            (6, (11, 21)),
            (5, (11, 22)),
            (3, (12, 20)),
            (8, (12, 21)),
            (7, (12, 22)),
        ];
        for (id, coord) in expected {
            assert_eq!(locate(&input, EXAMPLE_ANCHORS, id), coord, "light {id}");
        }
    }

    /// The anchors fix the orientation: here rows run along +y and columns along
    /// +x, which needs a different rotation/flip than the puzzle's example.
    #[test]
    fn part2_other_orientation() {
        let input = read_test_input(DAY, 1);
        let anchors: Anchors = [(1, (5, 5)), (2, (7, 4)), (3, (5, 6))];
        assert_eq!(locate(&input, anchors, 7), (7, 6));
        assert_eq!(locate(&input, anchors, 4), (5, 4));
        assert_eq!(locate(&input, anchors, 6), (6, 5));
    }

    #[test]
    fn part2_anchors_map_to_themselves() {
        let input = read_test_input(DAY, 1);
        for (id, coord) in EXAMPLE_ANCHORS {
            assert_eq!(locate(&input, EXAMPLE_ANCHORS, id), coord, "light {id}");
        }
    }
}
