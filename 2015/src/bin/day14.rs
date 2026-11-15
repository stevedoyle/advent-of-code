use aoc2015::*;

const DAY: u8 = 14;
const RACE_TIME: usize = 2503;

struct Reindeer {
    speed: usize,
    fly_time: usize,
    rest_time: usize,
}

impl Reindeer {
    fn distance_after(&self, time: usize) -> usize {
        let cycle_time = self.fly_time + self.rest_time;
        let full_cycles = time / cycle_time;
        let remaining_time = time % cycle_time;

        let distance_in_full_cycles = full_cycles * self.speed * self.fly_time;
        let distance_in_remaining_time = self.speed * remaining_time.min(self.fly_time);

        distance_in_full_cycles + distance_in_remaining_time
    }
}

impl std::str::FromStr for Reindeer {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        if parts.len() != 15 {
            return Err(format!("Invalid input: {}", s));
        }

        let speed = parts[3].parse::<usize>().map_err(|_| format!("Invalid speed: {}", parts[3]))?;
        let fly_time = parts[6].parse::<usize>().map_err(|_| format!("Invalid fly time: {}", parts[6]))?;
        let rest_time = parts[13].parse::<usize>().map_err(|_| format!("Invalid rest time: {}", parts[13]))?;

        Ok(Reindeer { speed, fly_time, rest_time })
    }
}

fn parse_input(input: &str) -> Vec<Reindeer> {
    input
        .lines()
        .map(|line| line.parse().unwrap_or_else(|e| panic!("{e}")))
        .collect()
}

fn furthest_distance(input: &str, time: usize) -> usize {
    parse_input(input)
        .iter()
        .map(|r| r.distance_after(time))
        .max()
        .unwrap_or(0)
}

fn solve_p1(input: &str) -> usize {
    furthest_distance(input, RACE_TIME)
}

fn most_points(input: &str, time: usize) -> usize {
    let reindeer = parse_input(input);
    let mut points = vec![0; reindeer.len()];
    for t in 1..=time {
        let distances: Vec<usize> = reindeer.iter().map(|r| r.distance_after(t)).collect();
        let lead = distances.iter().copied().max().unwrap_or(0);
        for (p, d) in points.iter_mut().zip(&distances) {
            if *d == lead {
                *p += 1;
            }
        }
    }
    points.into_iter().max().unwrap_or(0)
}

fn solve_p2(input: &str) -> usize {
    most_points(input, RACE_TIME)
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(furthest_distance(&read_test_input(DAY, 1), 1000), 1120);
    }

    const COMET: &str = "Comet can fly 14 km/s for 10 seconds, but then must rest for 127 seconds.";

    #[test]
    fn parses_reindeer() {
        let r: Reindeer = COMET.parse().unwrap();
        assert_eq!(r.speed, 14);
        assert_eq!(r.fly_time, 10);
        assert_eq!(r.rest_time, 127);
    }

    #[test]
    fn rejects_wrong_word_count() {
        assert!("Comet can fly".parse::<Reindeer>().is_err());
    }

    #[test]
    fn rejects_non_numeric_fields() {
        let bad = COMET.replace("14", "fast");
        assert!(bad.parse::<Reindeer>().is_err());
    }

    #[test]
    fn distance_during_flight_and_rest() {
        let r: Reindeer = COMET.parse().unwrap();
        assert_eq!(r.distance_after(0), 0);
        assert_eq!(r.distance_after(1), 14);
        assert_eq!(r.distance_after(10), 140);
        // Resting: distance holds steady.
        assert_eq!(r.distance_after(11), 140);
        assert_eq!(r.distance_after(137), 140);
        // Second cycle begins at t = 138.
        assert_eq!(r.distance_after(138), 154);
    }

    #[test]
    fn distance_over_many_cycles() {
        let r: Reindeer = COMET.parse().unwrap();
        // 1000 = 7 full cycles (137s each) + 41s remainder (10s flying).
        assert_eq!(r.distance_after(1000), 7 * 140 + 140);
    }

    #[test]
    fn empty_input_has_no_distance_or_points() {
        assert_eq!(furthest_distance("", 1000), 0);
        assert_eq!(most_points("", 1000), 0);
    }

    #[test]
    fn tied_leaders_both_score() {
        let input = format!("{COMET}\n{COMET}");
        // Identical reindeer lead together every second.
        assert_eq!(most_points(&input, 5), 5);
    }

    #[test]
    #[should_panic]
    fn parse_input_panics_on_bad_line() {
        parse_input("not a reindeer");
    }

    #[test]
    fn part2() {
        assert_eq!(most_points(&read_test_input(DAY, 1), 1000), 689);
    }
}
