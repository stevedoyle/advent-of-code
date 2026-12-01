use aoc2026::*;
use itertools::Itertools;

const DAY: u8 = 1;

fn parse_input(input: &str) -> Vec<i64> {
    nums(input)
}

fn freq_pairs(data: &[i64]) -> Vec<(i64, usize)> {
    let mut entries: Vec<_> = data
        .iter()
        .counts()
        .into_iter()
        .map(|(v, c)| (*v, c))
        .collect();
    entries.sort_unstable_by_key(|&(v, c)| (std::cmp::Reverse(c), v));
    entries
}

fn solve_p1(input: &str) -> i64 {
    let data = parse_input(input);
    freq_pairs(&data)
        .into_iter()
        .take(3)
        .map(|(value, _)| value)
        .product::<i64>()
}

fn solve_p2(input: &str) -> i64 {
    let data = parse_input(input);
    freq_pairs(&data)
        .into_iter()
        .rev()
        .take(3)
        .map(|(value, _)| value)
        .product::<i64>()
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(solve_p1(&read_test_input(DAY, 1)), 186276);
    }

    #[test]
    fn part2() {
        assert_eq!(solve_p2(&read_test_input(DAY, 1)), 193050);
    }
}
