use aoc2026::*;

const DAY: u8 = 2;
const WHEEL: &str = "roygbv";

fn parse_input(input: &str) -> &str {
    input.trim()
}

/// Steps forward around the colour wheel from `a` to `b`, in 1..=6.
/// A repeat of the same colour costs a full lap (6).
fn distance(a: char, b: char) -> usize {
    let idx = |c: char| {
        WHEEL
            .find(c)
            .unwrap_or_else(|| panic!("invalid colour {c:?}, expected one of {WHEEL}"))
            as isize
    };
    // Wrap the signed difference into 1..=6. Rust's `%` keeps the sign of the
    // left operand (-1 % 6 == -1), so use `rem_euclid`, which always returns
    // 0..=5 (-1 -> 5). The -1/+1 shift makes a repeat (diff 0) give 6, not 0.
    ((idx(b) - idx(a) - 1).rem_euclid(6) + 1) as usize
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

    // Maximize the distance: group identical colors (each repeat costs a full
    // lap of 6), then order the groups by distance from the start 'r',
    // descending.
    let mut sorted_program: Vec<char> = program.chars().collect();
    sorted_program.sort_by_key(|&c| std::cmp::Reverse(distance('r', c)));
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
        assert_eq!(solve_p1(""), 0);
        assert_eq!(solve_p1("o"), 1);
        assert_eq!(solve_p1("r"), 6);
    }

    #[test]
    fn part2() {
        assert_eq!(solve_p2("rybryb"), 32);
        assert_eq!(solve_p2("rvvvbg"), 33);
        assert_eq!(solve_p2("groovyyoyo"), 55);
        assert_eq!(solve_p2("roygbvroygbvroygbv"), 103);
        assert_eq!(solve_p2(""), 0);
        assert_eq!(solve_p2("o"), 1);
    }

    #[test]
    #[should_panic(expected = "invalid colour")]
    fn invalid_colour() {
        solve_p1("rox");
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
