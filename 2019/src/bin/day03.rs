use aoc2019::*;
use std::collections::{HashMap, HashSet};

const DAY: u8 = 3;

/// A straight run of wire: unit direction and number of steps.
type Segment = (Point, i64);

/// One wire per line, e.g. `"R8,U5"`.
fn parse_input(input: &str) -> Vec<Vec<Segment>> {
    input.lines().map(parse_wire).collect()
}

fn parse_wire(line: &str) -> Vec<Segment> {
    line.trim().split(',').map(parse_segment).collect()
}

fn parse_segment(segment: &str) -> Segment {
    let (dir, len) = segment.split_at(1);
    let dir = match dir {
        "U" => Point::UP,
        "D" => Point::DOWN,
        "L" => Point::LEFT,
        "R" => Point::RIGHT,
        other => panic!("unknown direction {other:?} in {segment:?}"),
    };
    (dir, len.parse().expect("bad segment length"))
}

fn wire_points(wire: &[Segment]) -> Vec<Point> {
    let mut points = Vec::new();
    let mut current = Point::ORIGIN;
    for &(dir, len) in wire {
        for _ in 0..len {
            current += dir;
            points.push(current);
        }
    }
    points
}

fn manhattan_distance(p: Point) -> usize {
    (p.x.abs() + p.y.abs()) as usize
}

fn solve_p1(input: &str) -> usize {
    let wires = parse_input(input);
    let wire_points: Vec<Vec<Point>> = wires.iter().map(|w| wire_points(w)).collect();
    let second: HashSet<Point> = wire_points[1].iter().copied().collect();
    let intersections: Vec<Point> = wire_points[0]
        .iter()
        .filter(|&p| second.contains(p))
        .copied()
        .collect();
    intersections
        .into_iter()
        .map(manhattan_distance)
        .min()
        .unwrap()
}

/// Steps the wire takes to first reach each point it passes through.
fn first_steps(wire: &[Segment]) -> HashMap<Point, usize> {
    let mut steps = HashMap::new();
    for (i, p) in wire_points(wire).into_iter().enumerate() {
        steps.entry(p).or_insert(i + 1);
    }
    steps
}

/// Fewest combined steps the two wires take to reach a point where they cross.
fn solve_p2(input: &str) -> usize {
    let wires = parse_input(input);
    let first = first_steps(&wires[0]);
    let second = first_steps(&wires[1]);
    first
        .iter()
        .filter_map(|(p, a)| second.get(p).map(|b| a + b))
        .min()
        .unwrap()
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_wires() {
        assert_eq!(
            parse_input("R8,U5\nL12,D3\n"),
            [
                [(Point::RIGHT, 8), (Point::UP, 5)],
                [(Point::LEFT, 12), (Point::DOWN, 3)],
            ]
        );
    }

    #[test]
    fn part1() {
        for (n, expected) in [(1, 6), (2, 159), (3, 135)] {
            assert_eq!(solve_p1(&read_test_input(DAY, n)), expected, "example {n}");
        }
    }

    #[test]
    fn part2() {
        for (n, expected) in [(1, 30), (2, 610), (3, 410)] {
            assert_eq!(solve_p2(&read_test_input(DAY, n)), expected, "example {n}");
        }
    }
}
