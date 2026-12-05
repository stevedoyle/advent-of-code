use aoc2026::*;
use std::collections::HashSet;
use std::str::FromStr;

const DAY: u8 = 5;
/// The largest value the four-digit screen can show in part 2.
const SCREEN_MAX: usize = 9999;

#[derive(Debug, PartialEq)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Oct,
    Bksp,
}

impl FromStr for Button {
    type Err = String;

    /// Parse one bracketed button, e.g. `[*9]` or `[1->9]`.
    fn from_str(token: &str) -> Result<Self, Self::Err> {
        let error = || format!("unknown button: {token}");
        let num = |s: &str| s.parse::<u8>().map_err(|_| error());
        let label = token
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(error)?;

        Ok(match label {
            "oct" => Self::Oct,
            "bksp" => Self::Bksp,
            _ => {
                if let Some((from, to)) = label.split_once("->") {
                    let digit =
                        |s: &str| num(s).and_then(|n| if n < 10 { Ok(n) } else { Err(error()) });
                    Self::Replace(digit(from)?, digit(to)?)
                } else if let Some(n) = label.strip_prefix('*') {
                    Self::Multiply(num(n)?)
                } else if let Some(n) = label.strip_prefix('/') {
                    Self::Divide(num(n)?)
                } else {
                    Self::Append(num(label)?)
                }
            }
        })
    }
}

impl Button {
    /// The value on screen after pressing this button while it shows `value`.
    fn press(&self, value: usize) -> usize {
        match *self {
            Self::Append(n) => {
                let digits = n.checked_ilog10().unwrap_or(0) + 1;
                value * 10_usize.pow(digits) + usize::from(n)
            }
            Self::Multiply(n) => value * usize::from(n),
            Self::Divide(n) => value / usize::from(n),
            Self::Replace(from, to) => map_digits(value, 10, |digit| {
                if digit == usize::from(from) {
                    usize::from(to)
                } else {
                    digit
                }
            }),
            Self::Oct => map_digits(value, 8, |digit| digit),
            Self::Bksp => value / 10,
        }
    }
}

/// Split `value` into digits of `base`, apply `f` to each, and reassemble them as
/// decimal digits. Zero counts as having the single digit 0.
fn map_digits(value: usize, base: usize, f: impl Fn(usize) -> usize) -> usize {
    let mut rest = value;
    let mut place = 1;
    let mut result = f(rest % base) * place;
    while rest >= base {
        rest /= base;
        place *= 10;
        result += f(rest % base) * place;
    }
    result
}

fn parse_input(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|token| token.parse().expect("failed to parse button"))
        .collect()
}

/// Every value that can be shown after at most `depth` presses, starting from 0.
/// A press that would take the value above `limit` does nothing.
fn reachable(buttons: &[Button], depth: usize, limit: usize) -> HashSet<usize> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];

    for _ in 0..depth {
        if frontier.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for value in frontier {
            for button in buttons {
                let result = button.press(value);
                // A value seen before was reached in as few presses, so skip it.
                if result <= limit && seen.insert(result) {
                    next.push(result);
                }
            }
        }
        frontier = next;
    }
    seen
}

fn solve_p1(input: &str) -> usize {
    reachable(&parse_input(input), 3, usize::MAX).iter().sum()
}

fn solve_p2(input: &str) -> usize {
    reachable(&parse_input(input), usize::MAX, SCREEN_MAX)
        .iter()
        .sum()
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_buttons() {
        let cases = [
            ("[9]", Some(Button::Append(9))),
            ("[*9]", Some(Button::Multiply(9))),
            ("[/2]", Some(Button::Divide(2))),
            ("[1->9]", Some(Button::Replace(1, 9))),
            ("[oct]", Some(Button::Oct)),
            ("[bksp]", Some(Button::Bksp)),
            ("9", None),
            ("[*]", None),
            ("[1->]", None),
            ("[12->3]", None),
            ("[1->23]", None),
        ];
        for (token, expected) in cases {
            assert_eq!(token.parse::<Button>().ok(), expected, "token {token}");
        }
    }

    #[test]
    fn presses_buttons() {
        let cases = [
            (Button::Append(3), 0, 3),
            (Button::Append(3), 3, 33),
            (Button::Append(0), 0, 0),
            (Button::Append(0), 3, 30),
            (Button::Append(11), 3, 311),
            (Button::Multiply(11), 0, 0),
            (Button::Multiply(11), 123, 1353),
            (Button::Divide(7), 118, 16),
            (Button::Divide(7), 16, 2),
            (Button::Replace(1, 8), 101, 808),
            (Button::Replace(0, 8), 0, 8),
            (Button::Replace(1, 0), 100, 0),
            (Button::Oct, 123, 173),
            (Button::Oct, 173, 255),
            (Button::Bksp, 26, 2),
            (Button::Bksp, 2, 0),
            (Button::Bksp, 0, 0),
        ];
        for (button, value, expected) in cases {
            assert_eq!(button.press(value), expected, "{button:?} on {value}");
        }
    }

    #[test]
    fn part1() {
        let test_input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(solve_p1(test_input), 4268);
    }

    #[test]
    fn part2() {
        let test_input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(solve_p2(test_input), 35332647);
    }
}
