use itertools::Itertools;
use ndarray::Array2;

pub fn solve_01(input: &str) -> i64 {
    let line_count = input.lines().count() - 1;
    let mut numbers_gen = input.split_whitespace().filter(|x| x.chars().all(|x| x.is_digit(10)));
    let operations = input
        .lines()
        .last()
        .unwrap()
        .chars()
        .filter(|&x| x == '*' || x == '+')
        .collect_vec();
    let numbers = Array2::from_shape_simple_fn((line_count, operations.len()), move || numbers_gen.next().unwrap());
    numbers
        .columns()
        .into_iter()
        .zip(operations.into_iter())
        .map(|(column, operation)| match operation {
            '*' => column.into_iter().map(|x| x.parse::<i64>().unwrap()).product::<i64>(),
            '+' => column.into_iter().map(|x| x.parse::<i64>().unwrap()).sum(),
            _ => panic!("Bad input"),
        })
        .sum()
}

pub fn solve_02(input: &str) -> i64 {
    let operations = input
        .lines()
        .last()
        .unwrap()
        .chars()
        .filter(|&x| x == '*' || x == '+')
        .collect_vec();
    let mut char_gen = input.lines().dropping_back(1).map(str::chars).flatten();
    let size = char_gen.clone().count();
    let row_count = input.lines().count() - 1;
    let digits = Array2::from_shape_simple_fn((row_count, size / row_count), move || char_gen.next().unwrap());
    digits
        .columns()
        .into_iter()
        .chunk_by(|column| column.into_iter().all(|&x| x == ' '))
        .into_iter()
        .filter_map(|(separator, columns)| if separator { None } else { Some(columns) })
        .zip(operations)
        .map(|(columns, operation)| {
            let numbers = columns
                .into_iter()
                .map(|column| {
                    column
                        .into_iter()
                        .filter(|c| c.is_digit(10))
                        .fold(0, |acc, c| acc * 10 + c.to_digit(10).unwrap() as i64)
                });
            match operation {
                '*' => numbers.product::<i64>(),
                '+' => numbers.sum(),
                _ => panic!("Bad input"),
            }
        })
        .sum()
}

#[cfg(test)]
mod test {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn it_works() {
        let input = "123 328  51 64 \n 45 64  387 23 \n  6 98  215 314\n*   +   *   +  ";
        assert_eq!(solve_01(input), 4277556);
        println!("{}", solve_01(read_to_string("inputs/06.txt").unwrap().as_str()));
        assert_eq!(solve_02(input), 3263827);
        println!("{}", solve_02(read_to_string("inputs/06.txt").unwrap().as_str()));
    }
}
