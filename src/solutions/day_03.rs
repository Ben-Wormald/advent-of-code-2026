use std::cmp::min;

const TREE: char = '#';

pub fn solve_part_one(input: &str) -> usize {
    let grid = get_grid(input);

    let mut count = 0;

    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            let max_size = min(grid.len() - y, grid[y].len() - x);

            for size in 1..max_size {
                if is_square(&grid, y, x, size) {
                    count += 1;
                }
            }
        }
    }

    count
}

pub fn solve_part_two(input: &str) -> usize {
    let grid = get_grid(input);

    let mut count = 0;

    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            let max_size = min(grid.len() - y, grid[y].len() - x);

            for size in 1..max_size {
                for rotation in 0..grid.len() {
                    if is_rotated_square(&grid, y, x, size, rotation) {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn get_grid(input: &str) -> Vec<Vec<bool>> {
    input
        .trim()
        .lines()
        .map(|row| row
            .chars()
            .map(|cell| cell == TREE)
            .collect()
        )
        .collect()
}

fn is_square(grid: &[Vec<bool>], y: usize, x: usize, size: usize) -> bool {
    grid[y][x]
        && grid[y + size][x]
        && grid[y][x + size]
        && grid[y + size][x + size]
}

fn is_rotated_square(grid: &[Vec<bool>], y: usize, x: usize, size: usize, rotation: usize) -> bool {
    if (x as isize - rotation as isize) < 0 {
        return false;
    }

    if y + size + rotation >= grid.len() {
        return false;
    }

    let a = (x, y);
    let b = (x - rotation, y + size);
    let c = (x + size, y + rotation);
    let d = (x + size - rotation, y + size + rotation);

    grid[a.1][a.0]
        && grid[b.1][b.0]
        && grid[c.1][c.0]
        && grid[d.1][d.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
        #.#.#\n\
        .....\n\
        #.#.#\n\
        .....\n\
        #.#.#\n\
    ";

    #[test]
    fn part_one() {
        let expected = 5;

        assert_eq!(solve_part_one(INPUT), expected);
    }

    const INPUT_TWO: &str = "\
        #.###\n\
        .##.#\n\
        ##.##\n\
        .#.#.\n\
        .##.#\n\
    ";

    #[test]
    fn part_two() {
        let expected = 5;

        assert_eq!(solve_part_two(INPUT_TWO), expected);
    }
}
