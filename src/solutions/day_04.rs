use itertools::{Itertools};

pub fn solve_part_one(input: &str) -> usize {
    get_barcodes(input)
        .map(get_instructions)
        .sum()
}

pub fn solve_part_two(input: &str) -> usize {
    get_instructions(get_barcode(input))
}

fn get_barcodes(input: &str) -> impl Iterator<Item = Vec<char>> {
    input
        .trim()
        .lines()
        .map(|barcode| barcode.chars().collect())
}

fn get_barcode(input: &str) -> Vec<char> {
    input
        .trim()
        .lines()
        .join("")
        .chars()
        .collect()
}

fn get_instructions(barcode: Vec<char>) -> usize {
    if barcode.iter().all(|colour| *colour == '?') {
        return 1;
    }

    let min = barcode.iter().filter(|c| **c != '?').unique().count();

    for len in min..=barcode.len() {
        let chunks: Vec<&[char]> = barcode.chunks(len).collect();

        let mut is_valid = true;

        for pos in 0..len {
            let mut colours = chunks
                .iter()
                .map(|chunk| chunk.get(pos).unwrap_or(&'?'))
                .filter(|colour| **colour != '?');

            if !colours.all_equal() {
                is_valid = false;
            }
        }

        if is_valid {
            return len;
        }
    }

    barcode.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
        rgbrgbrgbr\n\
        ?rv\n\
        o??v???y\n\
        ??bg?v??\n\
        ??b?????\n\
        ???\n\
    ";

    #[test]
    fn part_one() {
        let expected = 16;

        assert_eq!(solve_part_one(INPUT), expected);
    }

    const INPUT_TWO: &str = "\
        rro??\n\
        ?g\n\
        ?g???\n\
        ??r?????\n\
        ??g?\n\
        ??\n\
        yy?v?o\n\
        ???v\n\
        b?g??\n\
        ?y??v?or\n\
        ????r?o\n\
        ??\n\
        ?????\n\
        ?r??v?r\n\
    ";

    #[test]
    fn part_two() {
        let expected = 16;

        assert_eq!(solve_part_two(INPUT_TWO), expected);
    }
}
