use aoc2026::*;
use std::collections::HashMap;

const DAY: u8 = 2;

fn parse_input(input: &str) -> String {
    input.trim().to_string()
}

fn distance(a: char, b: char) -> usize {
    let key: HashMap<char, isize> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let d = key[&b] - key[&a];
    if d <= 0 { (d + 6) as usize } else { d as usize }
}

fn solve_p1(input: &str) -> usize {
    let program = parse_input(input);
    let mut pos = 'r';
    let mut dist = 0;
    for c in program.chars() {
        dist += distance(pos, c);
        pos = c;
    }
    dist
}

fn solve_p2(input: &str) -> usize {
    let program = parse_input(input);
    let mut pos = 'r';
    let mut dist = 0;

    // sort the program characters to maximize the distance
    let mut sorted_program: Vec<char> = program.chars().collect();
    sorted_program.sort_by_key(|&c| -(distance(pos, c) as isize));
    for c in sorted_program {
        dist += distance(pos, c);
        pos = c;
    }
    dist
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(solve_p1("obbvb"), 16);
        assert_eq!(solve_p1("roygbv"), 11);
        assert_eq!(solve_p1("vbgyor"), 30);
        assert_eq!(solve_p1("vvvvvv"), 35);
    }

    #[test]
    fn part2() {
        assert_eq!(solve_p2("rybryb"), 32);
        assert_eq!(solve_p2("rvvvbg"), 33);
        assert_eq!(solve_p2("groovyyoyo"), 55);
        assert_eq!(solve_p2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn distance_test() {
        assert_eq!(distance('r', 'o'), 1);
        assert_eq!(distance('r', 'y'), 2);
        assert_eq!(distance('r', 'g'), 3);
        assert_eq!(distance('r', 'b'), 4);
        assert_eq!(distance('r', 'v'), 5);
        assert_eq!(distance('r', 'r'), 6);
        assert_eq!(distance('o', 'r'), 5);
    }
}
