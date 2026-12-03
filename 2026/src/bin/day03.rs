use aoc2026::*;
use itertools::Itertools;

const DAY: u8 = 3;

fn parse_input(input: &str) -> Grid<char> {
    Grid::parse_with(input, |b| b as char)
}

fn solve_p1(input: &str) -> usize {
    // Detect squares of '#' characters.
    // There may be multiple squares in the grid.
    // There may be spaces between the squares.
    // A square is defined as a # character at each corner and the corners aliging on columns and rows.
    // Squares can overlap.

    // Algorithm:
    // For each row, take every pair of # columns x1 < x2 and set d = x2 - x1. Then check (x1, y+d) and (x2, y+d).
    // The top edge fixes the whole square, so empty positions are never tried as a second corner.
    let map = parse_input(input);
    let mut count = 0;

    for row in 0..map.height {
        for col1 in 0..map.width {
            if map[Point { x: col1, y: row }] != '#' {
                continue;
            }
            for col2 in col1 + 1..map.width {
                if map[Point { x: col2, y: row }] != '#' {
                    continue;
                }
                let d = col2 - col1;
                if row + d < map.height
                    && map[Point {
                        x: col1,
                        y: row + d,
                    }] == '#'
                    && map[Point {
                        x: col2,
                        y: row + d,
                    }] == '#'
                {
                    // Found a square.
                    count += 1;
                }
            }
        }
    }

    count
}

fn solve_p2(input: &str) -> usize {
    // Extension of part 1 but the squares may not be aligned to the grid.
    let map = parse_input(input);
    let trees = map.find_all(|x| *x == '#');
    let is_tree = |p: Point| map.get(p) == Some(&'#');

    trees
        .iter()
        .cartesian_product(trees.iter())
        .filter(|&(&a, &b)| {
            let v = b - a;
            let side = v.turn_right();
            v.x > 0 && v.y >= 0 && is_tree(a + side) && is_tree(b + side)
        })
        .count()
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let test_input = "#...#
.....
.....
.....
#...#";
        assert_eq!(solve_p1(&test_input), 1);

        let test_input = ".#..#
.....
.....
.#..#
.....";
        assert_eq!(solve_p1(&test_input), 1);

        let test_input = ".....
.....
.##..
.##..
.....";
        assert_eq!(solve_p1(&test_input), 1);

        let test_input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(solve_p1(&test_input), 1);

        let test_input = "#..#
.##.
.##.
#..#";
        assert_eq!(solve_p1(&test_input), 2);

        let test_input = "#...#
.....
..#.#
.....
#.#.#";
        assert_eq!(solve_p1(&test_input), 2);

        let test_input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        assert_eq!(solve_p1(&test_input), 2);

        let test_input = ".##..
.##.#
.....
#.##.
..##.";
        assert_eq!(solve_p1(&test_input), 2);

        let test_input = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(solve_p1(&test_input), 5);

        let test_input = "#####
#####
#####
#####
#####";
        assert_eq!(solve_p1(&test_input), 30);
    }

    #[test]
    fn part2() {
        let test_input = "#...#
.....
.....
.....
#...#";
        assert_eq!(solve_p2(&test_input), 1);

        let test_input = ".#...
....#
.....
#....
...#.";
        assert_eq!(solve_p2(&test_input), 1);

        let test_input = "..#..
.....
#...#
.....
..#..";
        assert_eq!(solve_p2(&test_input), 1);

        let test_input = "....#..
.......
#......
.......
......#
.......
..#....";
        assert_eq!(solve_p2(&test_input), 1);

        let test_input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        assert_eq!(solve_p2(&test_input), 6);

        let test_input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        assert_eq!(solve_p2(&test_input), 6);

        let test_input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(solve_p2(&test_input), 5);

        let test_input = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(solve_p2(&test_input), 196);
    }
}
