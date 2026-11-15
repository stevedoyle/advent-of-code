use aoc2015::*;
use itertools::Itertools;

const DAY: u8 = 13;

struct Happiness {
    person1: String,
    person2: String,
    value: isize,
}

impl From<&str> for Happiness {
    fn from(s: &str) -> Self {
        let parts: Vec<&str> = s.split_whitespace().collect();
        let person1 = parts[0].to_string();
        let person2 = parts[10].trim_end_matches('.').to_string();
        let value = parts[3].parse::<isize>().unwrap();
        let value = if parts[2] == "lose" { -value } else { value };
        Happiness {
            person1,
            person2,
            value,
        }
    }
}

fn parse_input(input: &str) -> Vec<Happiness> {
    input.lines().map(|line| line.into()).collect()
}

fn best_arrangement(happiness: &[Happiness], names: &[String]) -> isize {
    let n = names.len();
    let index = |name: &String| names.iter().position(|x| x == name).unwrap();
    // pair[i][j]: combined happiness of i and j sitting side by side.
    let mut pair = vec![vec![0isize; n]; n];
    for h in happiness {
        let (i, j) = (index(&h.person1), index(&h.person2));
        pair[i][j] += h.value;
        pair[j][i] += h.value;
    }
    let Some((first, rest)) = (0..n).collect::<Vec<_>>().split_first().map(|(f, r)| (*f, r.to_vec()))
    else {
        return 0;
    };
    // The table is circular, so fix one person's seat and permute the others.
    let len = rest.len();
    rest.into_iter()
        .permutations(len)
        .map(|perm| {
            let seats = std::iter::once(first).chain(perm);
            seats
                .clone()
                .zip(seats.cycle().skip(1))
                .map(|(a, b)| pair[a][b])
                .sum::<isize>()
        })
        .max()
        .unwrap_or(0)
}

fn names_of(happiness: &[Happiness]) -> Vec<String> {
    happiness
        .iter()
        .flat_map(|h| [h.person1.clone(), h.person2.clone()])
        .unique()
        .collect()
}

fn solve_p1(input: &str) -> isize {
    let happiness = parse_input(input);
    best_arrangement(&happiness, &names_of(&happiness))
}

fn solve_p2(input: &str) -> isize {
    let happiness = parse_input(input);
    let mut names = names_of(&happiness);
    names.push("Me".to_string()); // no entries for "Me" => all pairings are 0
    best_arrangement(&happiness, &names)
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        let input = "Alice would gain 54 happiness units by sitting next to Bob.";
        let data = parse_input(input);
        assert_eq!(data.len(), 1);
        assert_eq!(data[0].person1, "Alice");
        assert_eq!(data[0].person2, "Bob");
        assert_eq!(data[0].value, 54);
    }

    #[test]
    fn part1() {
        assert_eq!(solve_p1(&read_test_input(DAY, 1)), 330);
    }

    #[test]
    fn part2() {
        assert_eq!(solve_p2(&read_test_input(DAY, 1)), 286);
    }
}
