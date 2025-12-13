use itertools::Itertools;
use ndarray::{Array2, IntoDimension, Ix2};

fn removable_rolls(matrix: &Array2<char>) -> impl Iterator<Item = Ix2> {
    matrix
        .indexed_iter()
        .filter(|&((x, y), &c)| {
            c == '@'
                && [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)]
                    .into_iter()
                    .filter(|&(x_off, y_off)| {
                        let n_x = x as isize + x_off;
                        let n_y = y as isize + y_off;
                        (0..matrix.dim().0 as isize).contains(&n_x)
                            && (0..matrix.dim().1 as isize).contains(&n_y)
                            && matrix[(n_x as usize, n_y as usize)] == '@'
                    })
                    .count()
                    < 4
        })
        .map(|(ix, _)| ix.into_dimension())
}

fn parse_input(input: &str) -> Array2<char> {
    let height = input.lines().count();
    let width = input.lines().next().unwrap().len();
    Array2::from_shape_simple_fn((height, width), {
        let mut iter = input.lines().map(|line| line.chars()).flatten();
        move || iter.next().unwrap()
    })
}

pub fn solve_01(input: &str) -> usize {
    removable_rolls(&parse_input(input)).count()
}

pub fn solve_02(input: &str) -> usize {
    let mut matrix = parse_input(input);
    let mut total_rolls = 0;
    loop {
        let rolls = removable_rolls(&matrix).collect_vec();
        if rolls.is_empty() {
            break;
        }
        total_rolls += rolls.len();
        for ix in rolls {
            matrix[ix] = '.'
        }
    }
    total_rolls
}

#[cfg(test)]
mod test {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn it_works() {
        let input = "..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.";
        assert_eq!(solve_01(input), 13);
        println!("{}", solve_01(read_to_string("inputs/04.txt").unwrap().as_str()));
        assert_eq!(solve_02(input), 43);
        println!("{}", solve_02(read_to_string("inputs/04.txt").unwrap().as_str()));
    }
}
