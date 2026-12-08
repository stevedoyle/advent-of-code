use aoc2026::*;

const DAY: u8 = 8;

#[derive(Debug, PartialEq, Eq)]
struct Puzzle<'a> {
    seed: &'a str,
    /// 1-indexed position of the password's first letter.
    start: usize,
    length: usize,
}

fn parse_input(input: &str) -> Puzzle<'_> {
    let mut lines = input.lines();
    let mut field = |label: &str| {
        lines
            .next()
            .and_then(|line| line.strip_prefix(label))
            .and_then(|rest| rest.strip_prefix(':'))
            .map(str::trim)
            .unwrap_or_else(|| panic!("missing '{label}:' line"))
    };
    let number = |s: &str| s.parse::<usize>().expect("failed to parse number");

    Puzzle {
        seed: field("Seed"),
        start: number(field("Password start")),
        length: number(field("Password length")),
    }
}

fn solve_p1(input: &str) -> String {
    let params = parse_input(input);
    let mut material = params.seed.to_string();
    let target_min_len = params.start + params.length - 1;
    let mut n = 1;

    while target_min_len > material.len() {
        let reversed: String = material[n - 1..n - 1 + n].chars().rev().collect();
        material.push_str(&reversed);
        n += 1;
    }
    let password = &material[params.start - 1..params.start - 1 + params.length];
    password.to_string()
}

/// The letter at 0-indexed `position` of the infinitely extended seed, found
/// by following the copies back to the seed instead of building the string.
fn letter_at(seed: &str, mut position: usize) -> char {
    while position >= seed.len() {
        // Step `n` appends `n` letters, after the `n(n-1)/2` appended before it.
        let appended = position - seed.len();
        let n = (8 * appended + 1).isqrt().div_ceil(2);
        let offset = appended - n * (n - 1) / 2;
        // It copied the letters at `n - 1..=2n - 2`, in reverse.
        position = 2 * n - 2 - offset;
    }
    char::from(seed.as_bytes()[position])
}

/// Added to "Password start" in part 2.
const P2_OFFSET: usize = 100_000_000_000_000;

fn solve_p2(input: &str) -> String {
    let params = parse_input(input);
    let first = params.start - 1 + P2_OFFSET;
    (first..first + params.length)
        .map(|position| letter_at(params.seed, position))
        .collect()
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Part 1 for the example seed, `abcde`.
    fn password(start: usize, length: usize) -> String {
        solve_p1(&format!(
            "Seed: abcde\nPassword start: {start}\nPassword length: {length}\n"
        ))
    }

    #[test]
    fn parses_example() {
        assert_eq!(
            parse_input(&read_test_input(DAY, 1)),
            Puzzle {
                seed: "abcde",
                start: 60,
                length: 8
            }
        );
    }

    #[test]
    #[should_panic(expected = "missing 'Password length:' line")]
    fn parse_rejects_missing_line() {
        parse_input("Seed: abcde\nPassword start: 60\n");
    }

    #[test]
    fn part1() {
        assert_eq!(solve_p1(&read_test_input(DAY, 1)), "dceacbed");
    }

    #[test]
    fn part1_within_seed() {
        assert_eq!(password(2, 3), "bcd");
    }

    #[test]
    fn part1_first_steps() {
        assert_eq!(password(1, 6), "abcdea");
        assert_eq!(password(1, 8), "abcdeacb");
        assert_eq!(password(1, 11), "abcdeacbedc");
    }

    /// Step 10 ends at exactly 60 letters, so position 61 needs step 11.
    #[test]
    fn part1_step_boundary() {
        assert_eq!(password(60, 1), "d");
        assert_eq!(password(61, 1), "c");
    }

    #[test]
    fn part2() {
        assert_eq!(solve_p2(&read_test_input(DAY, 1)), "edebcaac");
    }

    /// Other positions and lengths, so the example answer can't be hardcoded.
    #[test]
    fn part2_other_parameters() {
        let solve = |start: usize, length: usize| {
            solve_p2(&format!(
                "Seed: abcde\nPassword start: {start}\nPassword length: {length}\n"
            ))
        };
        assert_eq!(solve(1, 8), "cdebcaed");
        assert_eq!(solve(60, 16), "edebcaaccdebcdea");
    }
}
