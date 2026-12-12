use aoc2019::*;
use std::ops::RangeInclusive;

const DAY: u8 = 4;

/// The candidate passwords, given as `"low-high"` with both ends included.
fn parse_input(input: &str) -> RangeInclusive<u32> {
    let (low, high) = input.trim().split_once('-').expect("expected low-high");
    let parse = |n: &str| n.parse().expect("bad range bound");
    parse(low)..=parse(high)
}

fn valid_password_part2(password: u32) -> bool {
    let digits: Vec<_> = password.to_string().chars().collect();
    let mut has_double = false;
    let mut i = 0;
    while i < digits.len() - 1 {
        if digits[i] == digits[i + 1] {
            let mut run_length = 2;
            while i + run_length < digits.len() && digits[i] == digits[i + run_length] {
                run_length += 1;
            }
            if run_length == 2 {
                has_double = true;
            }
            i += run_length - 1;
            // A run that ends the password leaves no next digit to compare.
            if i == digits.len() - 1 {
                break;
            }
        }
        if digits[i] > digits[i + 1] {
            return false;
        }
        i += 1;
    }
    has_double
}

fn valid_password(password: u32) -> bool {
    let digits: Vec<_> = password.to_string().chars().collect();
    let mut has_double = false;
    for i in 0..digits.len() - 1 {
        if digits[i] == digits[i + 1] {
            has_double = true;
        }
        if digits[i] > digits[i + 1] {
            return false;
        }
    }
    has_double
}

fn solve_p1(input: &str) -> usize {
    let range = parse_input(input);
    range.filter(|&p| valid_password(p)).count()
}

fn solve_p2(input: &str) -> usize {
    let range = parse_input(input);
    range.filter(|&p| valid_password_part2(p)).count()
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_range() {
        assert_eq!(parse_input("123456-654321\n"), 123456..=654321);
    }

    #[test]
    fn part1() {
        // The puzzle's examples are single passwords, so each is a range of one.
        for (range, expected) in [
            ("111111-111111", 1), // double digits, never decreases
            ("223450-223450", 0), // decreasing pair 50
            ("123789-123789", 0), // no double
        ] {
            assert_eq!(solve_p1(range), expected, "range {range}");
        }
    }

    #[test]
    fn part2() {
        for (range, expected) in [
            ("112233-112233", 1), // every double is exactly two long
            ("123444-123444", 0), // the only repeat is a triple
            ("111122-111122", 1), // 22 counts despite the run of four 1s
        ] {
            assert_eq!(solve_p2(range), expected, "range {range}");
        }
    }
}
