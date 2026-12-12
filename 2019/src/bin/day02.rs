use aoc2019::intcode::execute;
use aoc2019::*;

const DAY: u8 = 2;

fn parse_input(input: &str) -> Vec<isize> {
    nums(input)
}

/// Run a copy of `program` with the given noun and verb, returning address 0.
fn run_with(program: &[isize], noun: isize, verb: isize) -> isize {
    let mut memory = program.to_vec();
    memory[1] = noun;
    memory[2] = verb;
    execute(&mut memory, &[]);
    memory[0]
}

fn solve_p1(input: &str) -> isize {
    run_with(&parse_input(input), 12, 2)
}

fn solve_p2(input: &str) -> isize {
    let program = parse_input(input);
    (0..100)
        .flat_map(|noun| (0..100).map(move |verb| (noun, verb)))
        .find(|&(noun, verb)| run_with(&program, noun, verb) == 19690720)
        .map(|(noun, verb)| 100 * noun + verb)
        .expect("no noun/verb pair gives the target")
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let mut memory: Vec<isize> = nums(&read_test_input(DAY, 1));
        execute(&mut memory, &[]);
        assert_eq!(memory, [3500, 9, 10, 70, 2, 3, 11, 0, 99, 30, 40, 50]);
    }
}
