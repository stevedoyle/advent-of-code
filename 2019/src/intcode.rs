//! The Intcode computer (days 2 and 5).

/// Run the Intcode program in place until it halts, returning everything it outputs.
///
/// Each input instruction takes the next value from `inputs`.
pub fn execute(memory: &mut [isize], inputs: &[isize]) -> Vec<isize> {
    let mut inputs = inputs.iter().copied();
    let mut outputs = Vec::new();
    let mut ip = 0;
    loop {
        let instruction = memory[ip];
        match instruction % 100 {
            // Add, multiply, less than, equals.
            opcode @ (1 | 2 | 7 | 8) => {
                let a = read(memory, ip, 1);
                let b = read(memory, ip, 2);
                let dest = write_address(memory, ip, 3);
                memory[dest] = match opcode {
                    1 => a + b,
                    2 => a * b,
                    7 => isize::from(a < b),
                    _ => isize::from(a == b),
                };
                ip += 4;
            }
            3 => {
                let dest = write_address(memory, ip, 1);
                memory[dest] = inputs.next().expect("program wants more input");
                ip += 2;
            }
            4 => {
                outputs.push(read(memory, ip, 1));
                ip += 2;
            }
            // Jump if true, jump if false.
            opcode @ (5 | 6) => {
                let value = read(memory, ip, 1);
                ip = if (value != 0) == (opcode == 5) {
                    address(read(memory, ip, 2))
                } else {
                    ip + 3
                };
            }
            99 => return outputs,
            _ => panic!("unknown instruction {instruction} at {ip}"),
        }
    }
}

/// Value of the `n`th parameter (from 1) of the instruction at `ip`.
///
/// In position mode (0) the parameter holds the value's address. In immediate
/// mode (1) the parameter is the value itself.
fn read(memory: &[isize], ip: usize, n: u32) -> isize {
    let raw = memory[ip + n as usize];
    match mode(memory[ip], n) {
        0 => memory[address(raw)],
        1 => raw,
        mode => panic!("unknown parameter mode {mode} at {ip}"),
    }
}

/// Address that the `n`th parameter of the instruction at `ip` says to write to.
/// Only position mode makes sense for a destination.
fn write_address(memory: &[isize], ip: usize, n: u32) -> usize {
    match mode(memory[ip], n) {
        0 => address(memory[ip + n as usize]),
        mode => panic!("invalid parameter mode {mode} for a write at {ip}"),
    }
}

/// Mode digit for the `n`th parameter: the hundreds digit is the first.
fn mode(instruction: isize, n: u32) -> isize {
    instruction / 10_isize.pow(n + 1) % 10
}

/// Interpret a memory value as an address.
fn address(value: isize) -> usize {
    usize::try_from(value).unwrap_or_else(|_| panic!("negative address {value}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nums;

    #[test]
    fn small_programs() {
        for (program, expected) in [
            ("1,0,0,0,99", "2,0,0,0,99"),
            ("2,3,0,3,99", "2,3,0,6,99"),
            ("2,4,4,5,99,0", "2,4,4,5,99,9801"),
            ("1,1,1,4,99,5,6,0,99", "30,1,1,4,2,5,6,0,99"),
        ] {
            let mut memory: Vec<isize> = nums(program);
            execute(&mut memory, &[]);
            assert_eq!(memory, nums::<isize>(expected), "program {program}");
        }
    }

    #[test]
    fn comparisons_and_jumps() {
        // Each case: program, then the outputs for inputs 0, 7, 8 and 9.
        for (program, expected) in [
            // Equal to 8, position then immediate mode.
            ("3,9,8,9,10,9,4,9,99,-1,8", [0, 0, 1, 0]),
            ("3,3,1108,-1,8,3,4,3,99", [0, 0, 1, 0]),
            // Less than 8, position then immediate mode.
            ("3,9,7,9,10,9,4,9,99,-1,8", [1, 1, 0, 0]),
            ("3,3,1107,-1,8,3,4,3,99", [1, 1, 0, 0]),
            // Non-zero, position then immediate mode.
            ("3,12,6,12,15,1,13,14,13,4,13,99,-1,0,1,9", [0, 1, 1, 1]),
            ("3,3,1105,-1,9,1101,0,0,12,4,12,99,1", [0, 1, 1, 1]),
            // Below, equal to, or above 8.
            (
                "3,21,1008,21,8,20,1005,20,22,107,8,21,20,1006,20,31,\
                 1106,0,36,98,0,0,1002,21,125,20,4,20,1105,1,46,104,\
                 999,1105,1,46,1101,1000,1,20,4,20,1105,1,46,98,99",
                [999, 999, 1000, 1001],
            ),
        ] {
            for (input, output) in [0, 7, 8, 9].into_iter().zip(expected) {
                let outputs = execute(&mut nums(program), &[input]);
                assert_eq!(outputs, [output], "input {input}, program {program}");
            }
        }
    }

    #[test]
    #[should_panic(expected = "unknown instruction 42 at 0")]
    fn rejects_unknown_instruction() {
        execute(&mut [42], &[]);
    }

    #[test]
    #[should_panic(expected = "program wants more input")]
    fn rejects_missing_input() {
        execute(&mut [3, 0, 99], &[]);
    }

    #[test]
    #[should_panic(expected = "invalid parameter mode 1 for a write at 0")]
    fn rejects_immediate_mode_write() {
        execute(&mut [11101, 1, 1, 0, 99], &[]);
    }

    #[test]
    #[should_panic(expected = "invalid parameter mode 1 for a write at 0")]
    fn rejects_immediate_mode_input() {
        execute(&mut [103, 0, 99], &[1]);
    }
}
