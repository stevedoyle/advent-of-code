# Day 7, part 2: Lava Flows

Code: [`src/bin/day07.rs`](../src/bin/day07.rs)

## Problem

The input is a list of location instructions in three forms:

```text
N is at 123,456
N is -2,+8 from M
N is between A and B
```

Part 1 asks for the position of `SHOVEL`. Part 2 asks for the position of `X`.

## Why recursion is not enough

Part 1 works forwards: to place a name, first place the names on the right of
its line. For part 2 this reaches a name which no line defines.

Working backwards as well (solving any line with exactly one unknown) still does
not reach `X`. Some names can only be found by solving several lines together.

## Lines as equations

Each line is a linear equation, true in every direction:

| Line | Equation |
|---|---|
| `N is at p` | `N = p` |
| `N is d from M` | `N - M = d` |
| `N is between A and B` | `N - 0.5A - 0.5B = 0` |

The `x` and `y` axes have the same coefficients and differ only on the
right-hand side, so one elimination solves both.

A name with several lines is not a conflict. Each line is one more equation
about the same point.

## Algorithm: Gauss-Jordan elimination

Keep a set of rows. Each row has a pivot name, with coefficient 1, which appears
in no other row. For each equation:

1. **Substitute:** eliminate every name which is already a pivot.
2. **Skip** the equation if no names remain.
3. **Pivot:** pick the name with the largest coefficient and divide through by
   that coefficient.
4. **Back-substitute:** eliminate the new pivot from all earlier rows.
5. Store the row.

A name is solved when its row contains no other name. Other names may stay
unsolved.

## Worked example

```text
A is at 0,0              A               = (0,0)
M is between A and X     M - 0.5A - 0.5X = (0,0)
M is +3,+4 from X        M - X           = (3,4)
```

Neither of the last two lines can be solved alone.

| Step | New row | Effect on earlier rows |
|---|---|---|
| Line 1 | `A = (0,0)` | none |
| Line 2, after substituting `A` | `M - 0.5X = (0,0)` | none |
| Line 3, after substituting `M` | `X = (-6,-8)` | `M`'s row becomes `M = (-3,-4)` |

## Implementation

| Item | Role |
|---|---|
| `Equation` | Sparse coefficients (`HashMap<&str, f64>`) and an `[x, y]` right-hand side |
| `Equation::new` | Turns a parsed `Location` into an equation |
| `Equation::eliminate` | Subtracts a multiple of a pivot row to cancel one name |
| `locate` | Runs the elimination; returns `None` if the target is not determined |
| `solve_p2` | Formats the position of `X` as `x,y` |

Design points:

- **Sparse rows:** a line mentions at most three of several hundred names.
- **Floating point:** coefficients smaller than `EPSILON` are treated as zero,
  and the result is rounded to whole numbers.
- **Contradictions:** a line which contradicts earlier ones is skipped, not
  reported.
- **No solver library:** these are plain linear equalities, so Z3 or HiGHS would
  add a large native dependency for little gain.

## Running

```bash
cargo test --bin day07
cargo run --release --bin day07
```
