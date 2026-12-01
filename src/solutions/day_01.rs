use std::collections::HashMap;
use itertools::Itertools;

pub fn solve_part_one(input: &str) -> usize {
    let ids = get_ids(input);

    let mut counts = HashMap::new();

    for id in ids {
        counts.entry(id).and_modify(|count| *count += 1).or_insert(1);
    }

    counts.into_iter()
        .sorted_by(|a, b| Ord::cmp(&b.1, &a.1))
        .map(|count| count.0)
        .take(3)
        .product()
}

pub fn solve_part_two(input: &str) -> usize {
    let ids = get_ids(input);

    let mut counts = HashMap::new();

    for id in ids {
        counts.entry(id).and_modify(|count| *count += 1).or_insert(1);
    }

    counts.into_iter()
        .sorted_by(|a, b| Ord::cmp(&a.1, &b.1))
        .map(|count| count.0)
        .take(3)
        .product()
}

fn get_ids(input: &str) -> impl Iterator<Item = usize> {
    input.trim().lines().map(|line| line.parse().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
        57\n\
        57\n\
        55\n\
        57\n\
        76\n\
        78\n\
        57\n\
        45\n\
        43\n\
        78\n\
        43\n\
        76\n\
        43\n\
        78\n\
        57\n\
        45\n\
        57\n\
        76\n\
        43\n\
        43\n\
        76\n\
    ";

    #[test]
    fn part_one() {
        let expected = 186276;

        assert_eq!(solve_part_one(INPUT), expected);
    }

    #[test]
    fn part_two() {
        let expected = 193050;

        assert_eq!(solve_part_two(INPUT), expected);
    }
}
