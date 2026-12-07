use std::collections::HashSet;

enum Op<'a> {
    Append(&'a str),
    Multiply(usize),
    Divide(usize),
    Replace(&'a str, &'a str),
    Octal,
    Backspace,
}

impl<'a> Op<'a> {
    fn press(&self, input: usize) -> usize {
        match self {
            Op::Append(n) => format!("{}{}", input, n).parse().unwrap(),
            Op::Multiply(n) => input * n,
            Op::Divide(n) => input / n,
            Op::Replace(a, b) => input.to_string().replace(a, b).parse().unwrap(),
            Op::Octal => format!("{:o}", input).parse().unwrap(),
            Op::Backspace => {
                let input = input.to_string();
                input[..(input.len() - 1)].parse().unwrap_or(0)
            }
        }
    }

    fn press_with_limit(&self, input: usize) -> usize {
        let value = self.press(input);

        if value < 10_000 {
            value
        } else {
            input
        }
    }
}

pub fn solve_part_one(input: &str) -> usize {
    let buttons = get_buttons(input);

    let mut reachable = HashSet::new();

    let initial_value = 0;
    reachable.insert(initial_value);

    for b1 in buttons.iter() {
        let value = b1.press_with_limit(initial_value);
        reachable.insert(value);

        for b2 in buttons.iter() {
            let value = b2.press_with_limit(value);
            reachable.insert(value);

            for b3 in buttons.iter() {
                let value = b3.press_with_limit(value);
                reachable.insert(value);
            }
        }
    }

    reachable.iter().sum()
}

pub fn solve_part_two(input: &str) -> usize {
    let buttons = get_buttons(input);

    let mut reachable = HashSet::new();

    get_reachable(&buttons, 0, &mut reachable);

    reachable.iter().sum()
}

fn get_buttons(input: &str) -> Vec<Op<'_>> {
    input.split_whitespace().map(|button| {
        let op = &button[1..(button.len() - 1)];

        if op == "oct" {
            Op::Octal
        } else if op == "bksp" {
            Op::Backspace
        } else if let Some(n) = op.strip_prefix('*') {
            Op::Multiply(n.parse().unwrap())
        } else if let Some(n) = op.strip_prefix('/') {
            Op::Divide(n.parse().unwrap())
        } else if op.contains("->") {
            let (a, b) = op.split_once("->").unwrap();
            Op::Replace(a, b)
        } else {
            Op::Append(op)
        }
    }).collect()
}

fn get_reachable(buttons: &[Op], value: usize, reachable: &mut HashSet<usize>) {
    for button in buttons.iter() {
        let value = button.press_with_limit(value);

        let already_reached = reachable.contains(&value);

        if !already_reached {
            reachable.insert(value);
            get_reachable(buttons, value, reachable);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

    #[test]
    fn part_one() {
        let expected = 4268;

        assert_eq!(solve_part_one(INPUT), expected);
    }

    #[test]
    fn part_two() {
        let expected = 35332647;

        assert_eq!(solve_part_two(INPUT), expected);
    }
}
