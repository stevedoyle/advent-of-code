use aoc2026::*;
use std::collections::HashMap;

const DAY: u8 = 7;

/// How one line describes where a location is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Location<'a> {
    /// `is at 123,456`
    At(Point),
    /// `is -2,+8 from X`
    Offset { from: &'a str, delta: Point },
    /// `is between X and Y`
    Between(&'a str, &'a str),
}

/// Every description of each name, in input order. The real input gives some
/// names more than one, so none are discarded here.
type Locations<'a> = HashMap<&'a str, Vec<Location<'a>>>;

fn parse_line(line: &str) -> (&str, Location<'_>) {
    let (name, description) = line.split_once(" is ").expect("missing ' is ' in line");
    let point = |s: &str| s.parse::<Point>().expect("failed to parse coordinates");

    let location = if let Some(coords) = description.strip_prefix("at ") {
        Location::At(point(coords))
    } else if let Some(names) = description.strip_prefix("between ") {
        let (a, b) = names.split_once(" and ").expect("missing ' and ' in line");
        Location::Between(a, b)
    } else {
        let (delta, from) = description
            .split_once(" from ")
            .expect("unknown location description");
        Location::Offset {
            from,
            delta: point(delta),
        }
    };
    (name, location)
}

fn parse_input(input: &str) -> Locations<'_> {
    let mut locations = Locations::new();
    for (name, location) in input.lines().map(parse_line) {
        locations.entry(name).or_default().push(location);
    }
    locations
}

fn resolve(locations: &Locations<'_>, name: &str) -> Point {
    match locations.get(name) {
        Some(descriptions) => {
            // Placeholder: just return the first description as a string.
            // The real implementation would resolve the location properly.
            match descriptions[0] {
                Location::At(point) => point,
                Location::Offset { from, delta } => {
                    let base = resolve(locations, from);
                    Point::new(base.x + delta.x, base.y + delta.y)
                }
                Location::Between(a, b) => {
                    let pa = resolve(locations, a);
                    let pb = resolve(locations, b);
                    Point::new((pa.x + pb.x) / 2, (pa.y + pb.y) / 2)
                }
            }
        }
        None => Point::ORIGIN,
    }
}

fn solve_p1(input: &str) -> String {
    let locations = parse_input(input);
    format!(
        "{},{}",
        resolve(&locations, "SHOVEL").x,
        resolve(&locations, "SHOVEL").y
    )
}

/// Coefficients smaller than this are floating point noise.
const EPSILON: f64 = 1e-9;

/// `sum(coefficient * name) = rhs`. The x and y axes share coefficients, so
/// one equation carries both.
#[derive(Debug, Default)]
struct Equation<'a> {
    terms: HashMap<&'a str, f64>,
    rhs: [f64; 2],
}

impl<'a> Equation<'a> {
    fn new(name: &'a str, location: Location<'a>) -> Self {
        let mut equation = Equation::default();
        equation.add_term(name, 1.0);
        match location {
            Location::At(point) => equation.rhs = [point.x as f64, point.y as f64],
            Location::Offset { from, delta } => {
                equation.add_term(from, -1.0);
                equation.rhs = [delta.x as f64, delta.y as f64];
            }
            Location::Between(a, b) => {
                equation.add_term(a, -0.5);
                equation.add_term(b, -0.5);
            }
        }
        equation
    }

    fn add_term(&mut self, name: &'a str, coefficient: f64) {
        let total = self.terms.entry(name).or_default();
        *total += coefficient;
        if total.abs() < EPSILON {
            self.terms.remove(name);
        }
    }

    /// Eliminate `name` by subtracting a multiple of `pivot`, in which `name`
    /// has a coefficient of 1.
    fn eliminate(&mut self, name: &str, pivot: &Equation<'a>) {
        let Some(&factor) = self.terms.get(name) else {
            return;
        };
        for (&other, &coefficient) in &pivot.terms {
            self.add_term(other, -factor * coefficient);
        }
        for (value, pivot_value) in self.rhs.iter_mut().zip(pivot.rhs) {
            *value -= factor * pivot_value;
        }
    }
}

/// Gauss-Jordan elimination over every line of the input. Returns `None` if
/// the lines don't pin down `target`; other names may remain unsolved.
fn locate(locations: &Locations<'_>, target: &str) -> Option<Point> {
    // Each row is keyed by its pivot name, which appears in no other row.
    let mut rows: HashMap<&str, Equation> = HashMap::new();

    for (&name, descriptions) in locations {
        for &location in descriptions {
            let mut equation = Equation::new(name, location);

            let solved: Vec<&str> = equation
                .terms
                .keys()
                .copied()
                .filter(|term| rows.contains_key(term))
                .collect();
            for term in solved {
                equation.eliminate(term, &rows[term]);
            }

            // The largest coefficient makes the most stable pivot.
            let Some((&pivot, &scale)) = equation
                .terms
                .iter()
                .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            else {
                // No names left: the line repeats (or contradicts) earlier ones.
                continue;
            };
            equation.terms.values_mut().for_each(|c| *c /= scale);
            equation.rhs = equation.rhs.map(|value| value / scale);

            for row in rows.values_mut() {
                row.eliminate(pivot, &equation);
            }
            rows.insert(pivot, equation);
        }
    }

    let row = rows.get(target).filter(|row| row.terms.len() == 1)?;
    let [x, y] = row.rhs.map(|value| value.round() as i64);
    Some(Point::new(x, y))
}

fn solve_p2(input: &str) -> String {
    let point = locate(&parse_input(input), "X").expect("X is not determined");
    format!("{},{}", point.x, point.y)
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_each_kind_of_line() {
        assert_eq!(
            parse_line("A is at 10606,13707"),
            ("A", Location::At(Point::new(10606, 13707)))
        );
        assert_eq!(
            parse_line("B is +17,-161 from A"),
            (
                "B",
                Location::Offset {
                    from: "A",
                    delta: Point::new(17, -161)
                }
            )
        );
        assert_eq!(
            parse_line("SHOVEL is between F and C"),
            ("SHOVEL", Location::Between("F", "C"))
        );
    }

    #[test]
    fn parses_example() {
        let input = read_test_input(DAY, 1);
        let locations = parse_input(&input);
        assert_eq!(locations.len(), 8);
        assert_eq!(
            locations["G"],
            [Location::Offset {
                from: "H",
                delta: Point::ORIGIN
            }]
        );
    }

    #[test]
    fn parse_keeps_repeated_names() {
        let locations = parse_input("X is at 1,2\nX is between Y and Z");
        assert_eq!(
            locations["X"],
            [Location::At(Point::new(1, 2)), Location::Between("Y", "Z")]
        );
    }

    #[test]
    fn part1() {
        assert_eq!(solve_p1(&read_test_input(DAY, 1)), "10185,13797");
    }

    #[test]
    fn part1_absolute_position() {
        assert_eq!(solve_p1("SHOVEL is at 123,456"), "123,456");
    }

    #[test]
    fn part1_offset() {
        let input = "X is at 123,456\nSHOVEL is -2,+8 from X";
        assert_eq!(solve_p1(input), "121,464");
    }

    #[test]
    fn part1_between() {
        let input = "X is at 123,456\nY is at 121,464\nSHOVEL is between X and Y";
        assert_eq!(solve_p1(input), "122,460");
    }

    /// A line may refer to names which are only defined further down.
    #[test]
    fn part1_forward_references() {
        let input = "SHOVEL is between Y and X\nY is -2,+8 from X\nX is at 123,456";
        assert_eq!(solve_p1(input), "122,460");
    }

    /// Unrelated lines may refer to undefined names, or to each other.
    #[test]
    fn part1_ignores_unresolvable_distractors() {
        let input = "G is +0,-0 from H\nP is +1,+1 from Q\nQ is +1,+1 from P\nSHOVEL is at 1,2";
        assert_eq!(solve_p1(input), "1,2");
    }

    /// Neither line mentioning `X` can be solved on its own.
    #[test]
    fn part2_simultaneous_equations() {
        let input = "A is at 0,0\nM is between A and X\nM is +3,+4 from X";
        assert_eq!(solve_p2(input), "-6,-8");
    }

    #[test]
    fn locate_solves_example_shovel() {
        let input = read_test_input(DAY, 1);
        assert_eq!(
            locate(&parse_input(&input), "SHOVEL"),
            Some(Point::new(10185, 13797))
        );
    }

    #[test]
    fn locate_tolerates_redundant_lines() {
        let input = "A is at 1,2\nX is +1,+1 from A\nX is +1,+1 from A\nA is at 1,2";
        assert_eq!(solve_p2(input), "2,3");
    }

    #[test]
    fn locate_reports_undetermined_target() {
        let locations = parse_input("A is at 0,0\nX is +1,+1 from B");
        assert_eq!(locate(&locations, "X"), None);
        assert_eq!(locate(&locations, "MISSING"), None);
    }
}
