use aoc2015::*;

const DAY: u8 = 15;

struct Ingredient {
    capacity: i32,
    durability: i32,
    flavor: i32,
    texture: i32,
    calories: i32,
}

impl From<&str> for Ingredient {
    fn from(s: &str) -> Self {
        let parts: Vec<&str> = s.split_whitespace().collect();
        Self {
            capacity: parts[2].trim_end_matches(',').parse().unwrap(),
            durability: parts[4].trim_end_matches(',').parse().unwrap(),
            flavor: parts[6].trim_end_matches(',').parse().unwrap(),
            texture: parts[8].trim_end_matches(',').parse().unwrap(),
            calories: parts[10].trim_end_matches(',').parse().unwrap(),
        }
    }
}

fn parse_input(input: &str) -> Vec<Ingredient> {
    input.lines().map(Ingredient::from).collect()
}

const TEASPOONS: i32 = 100;
const CALORIE_TARGET: i32 = 500;

/// Property totals are clamped to zero before multiplying; calories don't score.
fn score(ingredients: &[Ingredient], amounts: &[i32]) -> usize {
    let total = |property: fn(&Ingredient) -> i32| -> usize {
        let sum: i32 = ingredients
            .iter()
            .zip(amounts)
            .map(|(i, amount)| property(i) * amount)
            .sum();
        sum.max(0) as usize
    };

    total(|i| i.capacity) * total(|i| i.durability) * total(|i| i.flavor) * total(|i| i.texture)
}

/// Every way to split `total` teaspoons between `count` ingredients.
fn splits(total: i32, count: usize) -> Vec<Vec<i32>> {
    match count {
        0 => Vec::new(),
        1 => vec![vec![total]],
        _ => (0..=total)
            .flat_map(|first| {
                splits(total - first, count - 1)
                    .into_iter()
                    .map(move |mut rest| {
                        rest.push(first);
                        rest
                    })
            })
            .collect(),
    }
}

fn calories(ingredients: &[Ingredient], amounts: &[i32]) -> i32 {
    ingredients
        .iter()
        .zip(amounts)
        .map(|(i, amount)| i.calories * amount)
        .sum()
}

/// Highest score among the recipes that `allowed` accepts, or 0 if there are none.
fn best_score(input: &str, allowed: impl Fn(&[Ingredient], &[i32]) -> bool) -> usize {
    let ingredients = parse_input(input);

    splits(TEASPOONS, ingredients.len())
        .iter()
        .filter(|amounts| allowed(&ingredients, amounts))
        .map(|amounts| score(&ingredients, amounts))
        .max()
        .unwrap_or(0)
}

fn solve_p1(input: &str) -> usize {
    best_score(input, |_, _| true)
}

fn solve_p2(input: &str) -> usize {
    best_score(input, |ingredients, amounts| {
        calories(ingredients, amounts) == CALORIE_TARGET
    })
}

fn main() {
    run(DAY, solve_p1, solve_p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: &str = "Plain: capacity 1, durability 1, flavor 1, texture 1, calories 5";

    #[test]
    fn part1() {
        assert_eq!(solve_p1(&read_test_input(DAY, 1)), 62842880);
    }

    #[test]
    fn part2() {
        assert_eq!(solve_p2(&read_test_input(DAY, 1)), 57600000);
    }

    #[test]
    fn test_parse_input() {
        let input = "Sugar: capacity 3, durability 0, flavor 0, texture -3, calories 2";
        let ingredients = parse_input(input);
        assert_eq!(ingredients.len(), 1);
        assert_eq!(ingredients[0].capacity, 3);
    }

    #[test]
    fn single_ingredient_uses_all_100_teaspoons() {
        assert_eq!(solve_p1(PLAIN), 100_000_000);
        // 100 teaspoons at 5 calories each is exactly 500.
        assert_eq!(solve_p2(PLAIN), 100_000_000);
    }

    #[test]
    fn negative_property_total_scores_zero() {
        let input = PLAIN.replace("capacity 1", "capacity -1");
        assert_eq!(solve_p1(&input), 0);
        assert_eq!(solve_p2(&input), 0);
    }

    #[test]
    fn calories_only_constrain_part2() {
        let input = PLAIN.replace("calories 5", "calories 3");
        assert_eq!(solve_p1(&input), 100_000_000);
        assert_eq!(solve_p2(&input), 0);
    }
}
