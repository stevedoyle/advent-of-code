use aoc2019::{intcode::execute, *};

const DAY: u8 = 5;

fn parse_input(input: &str) -> Vec<isize> {
    nums(input)
}

/// Run the diagnostics for the given system and return the diagnostic code.
fn diagnose(input: &str, system_id: isize) -> isize {
    let outputs = execute(&mut parse_input(input), &[system_id]);
    let (&code, checks) = outputs.split_last().expect("program gave no output");
    assert!(
        checks.iter().all(|&c| c == 0),
        "diagnostic tests failed: {checks:?}"
    );
    code
}

fn solve_p1(input: &str) -> isize {
    diagnose(input, 1)
}

fn solve_p2(input: &str) -> isize {
    diagnose(input, 5)
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    // Part 1 runs the program with input 1; the answer is the last value it outputs.

    #[test]
    fn part1_outputs_its_input() {
        assert_eq!(solve_p1("3,0,4,0,99"), 1);
    }

    #[test]
    fn part1_immediate_mode_output() {
        assert_eq!(solve_p1("104,42,99"), 42);
    }

    #[test]
    fn part1_mixed_parameter_modes() {
        // 33 * 3 is written to address 6, then output.
        assert_eq!(solve_p1("1002,6,3,6,4,6,33"), 99);
    }

    #[test]
    fn part1_negative_values() {
        // 100 + -1 is written to address 6, then output.
        assert_eq!(solve_p1("1101,100,-1,6,4,6,0"), 99);
    }

    #[test]
    fn part1_answer_is_the_last_output() {
        assert_eq!(solve_p1("104,0,104,0,104,7,99"), 7);
    }

    // Part 2 does the same with input 5.

    #[test]
    fn part2_comparisons() {
        // Is the input equal to 8? Is it less than 8?
        assert_eq!(solve_p2("3,9,8,9,10,9,4,9,99,-1,8"), 0);
        assert_eq!(solve_p2("3,9,7,9,10,9,4,9,99,-1,8"), 1);
    }

    #[test]
    fn part2_jumps() {
        // Is the input non-zero?
        assert_eq!(solve_p2("3,3,1105,-1,9,1101,0,0,12,4,12,99,1"), 1);
    }
}
