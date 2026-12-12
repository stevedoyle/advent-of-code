use aoc2019::*;

const DAY: u8 = 2;

fn parse_input(input: &str) -> Vec<usize> {
    nums(input)
}

/// Run the Intcode program in place until it halts.
fn execute(memory: &mut [usize]) {
    let mut ip = 0;
    loop {
        let op: fn(usize, usize) -> usize = match memory[ip] {
            1 => |a, b| a + b,
            2 => |a, b| a * b,
            99 => return,
            other => panic!("unknown opcode {other} at {ip}"),
        };
        let [a, b, c] = [memory[ip + 1], memory[ip + 2], memory[ip + 3]];
        memory[c] = op(memory[a], memory[b]);
        ip += 4;
    }
}

/// Run a copy of `program` with the given noun and verb, returning address 0.
fn run_with(program: &[usize], noun: usize, verb: usize) -> usize {
    let mut memory = program.to_vec();
    memory[1] = noun;
    memory[2] = verb;
    execute(&mut memory);
    memory[0]
}

fn solve_p1(input: &str) -> usize {
    run_with(&parse_input(input), 12, 2)
}

fn solve_p2(input: &str) -> usize {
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
    fn part1_small_programs() {
        for (program, expected) in [
            ("1,0,0,0,99", "2,0,0,0,99"),
            ("2,3,0,3,99", "2,3,0,6,99"),
            ("2,4,4,5,99,0", "2,4,4,5,99,9801"),
            ("1,1,1,4,99,5,6,0,99", "30,1,1,4,2,5,6,0,99"),
        ] {
            let mut memory: Vec<usize> = nums(program);
            execute(&mut memory);
            assert_eq!(memory, nums::<usize>(expected), "program {program}");
        }
    }

    #[test]
    fn part1() {
        let mut memory: Vec<usize> = nums(&read_test_input(DAY, 1));
        execute(&mut memory);
        assert_eq!(memory, [3500, 9, 10, 70, 2, 3, 11, 0, 99, 30, 40, 50]);
    }
}
