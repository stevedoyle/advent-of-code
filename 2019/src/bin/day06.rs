use std::collections::HashMap;
use std::iter::successors;

use aoc2019::*;

const DAY: u8 = 6;

/// Map each object to the one it directly orbits.
fn parse_input(input: &str) -> HashMap<&str, &str> {
    input
        .lines()
        .map(|line| {
            let (parent, child) = line.split_once(')').expect("orbit without ')'");
            (child, parent)
        })
        .collect()
}

/// Everything `object` orbits, directly or indirectly, nearest first and ending at COM.
fn ancestors<'a>(
    parents: &HashMap<&'a str, &'a str>,
    object: &str,
) -> impl Iterator<Item = &'a str> {
    successors(parents.get(object).copied(), |p| parents.get(p).copied())
}

fn solve_p1(input: &str) -> usize {
    let parents = parse_input(input);
    parents
        .keys()
        .map(|object| ancestors(&parents, object).count())
        .sum()
}

fn solve_p2(input: &str) -> usize {
    let parents = parse_input(input);
    let santa: Vec<_> = ancestors(&parents, "SAN").collect();
    // Climb from YOU to the first object SAN also orbits, then descend to SAN's parent.
    ancestors(&parents, "YOU")
        .enumerate()
        .find_map(|(up, object)| {
            let down = santa.iter().position(|&s| s == object)?;
            Some(up + down)
        })
        .expect("YOU and SAN share no ancestor")
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    // Part 1 counts every direct and indirect orbit. `A)B` means B orbits A.

    #[test]
    fn part1() {
        assert_eq!(solve_p1(&read_test_input(DAY, 1)), 42);
    }

    #[test]
    fn part1_single_orbit() {
        assert_eq!(solve_p1("COM)B"), 1);
    }

    #[test]
    fn part1_chain_counts_indirect_orbits() {
        // B has 1 orbit, C has 2.
        assert_eq!(solve_p1("COM)B\nB)C"), 3);
    }

    #[test]
    fn part1_branches_share_ancestors() {
        // B has 1 orbit, C and D have 2 each.
        assert_eq!(solve_p1("COM)B\nB)C\nB)D"), 5);
    }

    #[test]
    fn part1_line_order_does_not_matter() {
        // A child is listed before its parent is connected to COM.
        assert_eq!(solve_p1("C)D\nB)C\nCOM)B"), 6);
    }

    // Part 2 counts the transfers needed to move from the object YOU orbit
    // to the object SAN orbits.

    #[test]
    fn part2() {
        assert_eq!(solve_p2(&read_test_input(DAY, 2)), 4);
    }

    #[test]
    fn part2_already_orbiting_the_same_object() {
        assert_eq!(solve_p2("COM)B\nB)YOU\nB)SAN"), 0);
    }

    #[test]
    fn part2_santa_is_further_out() {
        // YOU orbit B, SAN orbits D: B -> C -> D.
        assert_eq!(solve_p2("COM)B\nB)C\nC)D\nB)YOU\nD)SAN"), 2);
    }
}
