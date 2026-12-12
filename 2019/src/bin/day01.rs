use aoc2019::*;

const DAY: u8 = 1;

fn parse_input(input: &str) -> Vec<usize> {
    nums(input)
}

fn solve_p1(input: &str) -> usize {
    let masses = parse_input(input);
    masses.iter().map(|&m| m / 3 - 2).sum()
}

fn solve_p2(input: &str) -> usize {
    let masses = parse_input(input);
    let mut total_fuel = 0;
    for &m in &masses {
        let mut fuel = m as isize / 3 - 2;
        while fuel > 0 {
            total_fuel += fuel as usize;
            fuel = fuel / 3 - 2;
        }
    }
    total_fuel
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_single_modules() {
        for (mass, fuel) in [("12", 2), ("14", 2), ("1969", 654), ("100756", 33583)] {
            assert_eq!(solve_p1(mass), fuel, "mass {mass}");
        }
    }

    #[test]
    fn part1() {
        assert_eq!(solve_p1(&read_test_input(DAY, 1)), 34241);
    }

    #[test]
    fn part2_single_modules() {
        for (mass, fuel) in [("14", 2), ("1969", 966), ("100756", 50346)] {
            assert_eq!(solve_p2(mass), fuel, "mass {mass}");
        }
    }

    #[test]
    fn part2() {
        assert_eq!(solve_p2(&read_test_input(DAY, 1)), 51316);
    }
}
