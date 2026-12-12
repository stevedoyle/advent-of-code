use std::str::FromStr;

use aoc2026::*;

const DAY: u8 = 11;
const INF: i128 = 1 << 100;
const NEG_INF: i128 = -INF;

/// Inclusive interval of accumulator values.
type Iv = (i128, i128);

fn push_nonempty(v: &mut Vec<Iv>, iv: Iv) {
    if iv.0 <= iv.1 {
        v.push(iv);
    }
}

/// Sort and coalesce overlapping or adjacent intervals.
fn merge(mut v: Vec<Iv>) -> Vec<Iv> {
    v.sort_unstable();
    let mut out: Vec<Iv> = Vec::with_capacity(v.len());
    for (lo, hi) in v {
        match out.last_mut() {
            Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
            _ => out.push((lo, hi)),
        }
    }
    out
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Add(i64),
    RevSub(i64),
}

#[derive(Debug, Clone, Copy)]
enum Cond {
    Lt(i64),
    Gt(i64),
}

#[derive(Debug, Clone, Copy)]
struct Instr {
    op: Op,
    cond: Option<Cond>,
}

impl FromStr for Instr {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (body, guard) = match s.split_once(" if ") {
            Some((b, g)) => (b, Some(g)),
            None => (s, None),
        };
        let rhs = body
            .trim()
            .strip_prefix("acc = ")
            .ok_or("Missing 'acc = ' prefix")?;
        let op = if let Some(x) = rhs.strip_prefix("acc + ") {
            Op::Add(x.parse().map_err(|e| format!("{e}"))?)
        } else if let Some(x) = rhs.strip_suffix(" - acc") {
            Op::RevSub(x.parse().map_err(|e| format!("{e}"))?)
        } else {
            return Err(format!("Unknown operation: {rhs}"));
        };
        let cond = guard
            .map(|g| {
                let g = g.trim().strip_prefix("acc ").ok_or("bad guard)")?;
                let (c, y) = g.split_at(1);
                let y: i64 = y.trim().parse().map_err(|e| format!("{e}"))?;
                match c {
                    "<" => Ok(Cond::Lt(y)),
                    ">" => Ok(Cond::Gt(y)),
                    _ => Err(format!("Unknown condition: {c}")),
                }
            })
            .transpose()?;
        Ok(Instr { op, cond })
    }
}

impl Instr {
    fn runs(self, acc: i64) -> bool {
        match self.cond {
            Some(Cond::Lt(y)) => acc < y,
            Some(Cond::Gt(y)) => acc > y,
            None => true,
        }
    }

    /// Accumulator values (as inclusive intervals) for which the guard holds.
    fn run_range(self) -> Iv {
        match self.cond {
            Some(Cond::Lt(y)) => (NEG_INF, y as i128 - 1),
            Some(Cond::Gt(y)) => (y as i128 + 1, INF),
            None => (NEG_INF, INF),
        }
    }

    /// Accumulator values (as inclusive intervals) for which the guard fails.
    fn skip_range(self) -> Option<Iv> {
        match self.cond {
            Some(Cond::Lt(y)) => Some((y as i128, INF)),
            Some(Cond::Gt(y)) => Some((NEG_INF, y as i128)),
            None => None,
        }
    }

    /// Every accumulator value that this instruction maps into `out`,
    /// as a sorted list of disjoint inclusive intervals.
    fn predecessors(self, out: &[Iv]) -> Vec<Iv> {
        let mut res = Vec::new();
        // Ran: invert the operation, then keep values where the guard held.
        let (glo, ghi) = self.run_range();
        for &(lo, hi) in out {
            let (plo, phi) = match self.op {
                Op::Add(x) => (lo - x as i128, hi - x as i128),
                Op::RevSub(x) => (x as i128 - hi, x as i128 - lo),
            };
            push_nonempty(&mut res, (plo.max(glo), phi.min(ghi)));
        }
        // Skipped: value unchanged, guard must have failed.
        if let Some((slo, shi)) = self.skip_range() {
            for &(lo, hi) in out {
                push_nonempty(&mut res, (lo.max(slo), hi.min(shi)));
            }
        }
        merge(res)
    }

    fn apply(self, acc: i64) -> i64 {
        if self.runs(acc) {
            match self.op {
                Op::Add(x) => acc + x,
                Op::RevSub(x) => x - acc,
            }
        } else {
            acc
        }
    }
}

fn run_prog(prog: &[Instr], start: i64) -> i64 {
    prog.iter().fold(start, |acc, &instr| instr.apply(acc))
}

fn parse_input(input: &str) -> Vec<Instr> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}

fn solve_p1(input: &str) -> i64 {
    let prog = parse_input(input);
    run_prog(&prog, 2026)
}

fn solve_p2(input: &str) -> i64 {
    let prog = parse_input(input);
    let live = prog
        .iter()
        .rev()
        .fold(vec![(2026, 2026)], |set, instr| instr.predecessors(&set));
    live.iter().map(|&(lo, hi)| hi - lo + 1).sum::<i128>() as i64
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Instr {
        s.parse().unwrap()
    }

    #[test]
    fn parse_add() {
        let i = parse("acc = acc + 48");
        assert!(matches!(i.op, Op::Add(48)));
        assert!(i.cond.is_none());
    }

    #[test]
    fn parse_add_negative_operand() {
        let i = parse("acc = acc + -8");
        assert!(matches!(i.op, Op::Add(-8)));
    }

    #[test]
    fn parse_reverse_sub() {
        let i = parse("acc = 1538 - acc");
        assert!(matches!(i.op, Op::RevSub(1538)));
        assert!(i.cond.is_none());
    }

    #[test]
    fn parse_guard_lt() {
        let i = parse("acc = acc + 48 if acc < 460");
        assert!(matches!(i.op, Op::Add(48)));
        assert!(matches!(i.cond, Some(Cond::Lt(460))));
    }

    #[test]
    fn parse_guard_gt() {
        let i = parse("acc = 2109 - acc if acc > 1055");
        assert!(matches!(i.op, Op::RevSub(2109)));
        assert!(matches!(i.cond, Some(Cond::Gt(1055))));
    }

    #[test]
    fn parse_rejects_missing_prefix() {
        assert!("acc + 1".parse::<Instr>().is_err());
    }

    #[test]
    fn parse_rejects_unknown_operation() {
        assert!("acc = acc * 2".parse::<Instr>().is_err());
    }

    #[test]
    fn parse_rejects_non_numeric_operand() {
        assert!("acc = acc + x".parse::<Instr>().is_err());
    }

    #[test]
    fn parse_rejects_unknown_condition() {
        assert!("acc = acc + 1 if acc = 5".parse::<Instr>().is_err());
    }

    #[test]
    fn parse_rejects_non_numeric_guard() {
        assert!("acc = acc + 1 if acc < y".parse::<Instr>().is_err());
    }

    #[test]
    fn parse_input_reads_one_instr_per_line() {
        let prog = parse_input("acc = acc + 1\nacc = 10 - acc if acc > 3\n");
        assert_eq!(prog.len(), 2);
    }

    #[test]
    fn part1() {
        assert_eq!(solve_p1(&read_test_input(DAY, 1)), 3545);
    }

    #[test]
    fn part2() {
        assert_eq!(solve_p2(&read_test_input(DAY, 1)), 40);
    }
}
