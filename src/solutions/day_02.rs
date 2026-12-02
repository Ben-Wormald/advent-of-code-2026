use itertools::Itertools;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn solve_part_one(input: &str) -> usize {
    let program = get_program(input);

    let mut current = 'r';
    let mut sum = 0;

    for next in program {
        sum += get_distance(current, next);
        current = next;
    }

    sum
}

pub fn solve_part_two(input: &str) -> usize {
    let program = get_program(input).sorted_by(|a, b| {
        let pos_a = WAYPOINTS.into_iter().position(|w| w == *a).unwrap() as isize + 1;
        let pos_b = WAYPOINTS.into_iter().position(|w| w == *b).unwrap() as isize + 1;

        let pos_a = if pos_a == 1 { 7 } else { pos_a };
        let pos_b = if pos_b == 1 { 7 } else { pos_b };

        pos_b.cmp(&pos_a)
    });

    let mut current = 'r';
    let mut sum = 0;

    for next in program {
        sum += get_distance(current, next);
        current = next;
    }

    sum
}

fn get_program(input: &str) -> impl Iterator<Item = char> {
    input.trim().chars()
}

fn get_distance(current: char, next: char) -> usize {
    let current_pos = WAYPOINTS.into_iter().position(|w| w == current).unwrap() as isize + 1;
    let next_pos = WAYPOINTS.into_iter().position(|w| w == next).unwrap() as isize;

    (next_pos - current_pos).rem_euclid(6) as usize + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "roygbv";

    #[test]
    fn part_one() {
        let expected = 11;

        assert_eq!(solve_part_one(INPUT), expected);
    }

    #[test]
    fn part_two() {
        let expected = 103;

        assert_eq!(solve_part_two("roygbvroygbvroygbv"), expected);
    }
}
