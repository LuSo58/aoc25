use itertools::Itertools;

pub fn solve_01(input: &str) -> u64 {
    solve_generic(input, 2)
}

pub fn solve_02(input: &str) -> u64 {
    solve_generic(input, 12)
}

fn solve_generic(input: &str, n: usize) -> u64 {
    input
        .lines()
        .map(|line| {
            let digits = line.chars().map(|x| x.to_digit(10).unwrap() as u64).collect_vec();
            let mut starting_index = 0;
            (0..n)
                .rev()
                .map(|tail| {
                    let (idx, digit) = digits
                        .iter()
                        .cloned()
                        .enumerate()
                        .dropping(starting_index)
                        .dropping_back(tail)
                        .max_by_key(|(idx, n)| (*n, -(*idx as isize)))
                        .unwrap();
                    starting_index = idx + 1;
                    digit
                })
                .fold(0, |a, b| a * 10 + b)
        })
        .sum::<u64>()
}

#[cfg(test)]
mod test {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn it_works() {
        let input = "987654321111111
811111111111119
234234234234278
818181911112111";
        assert_eq!(solve_01(input), 357);
        println!("{}", solve_01(read_to_string("inputs/03.txt").unwrap().as_str()));
        assert_eq!(solve_02(input), 3121910778619);
        println!("{}", solve_02(read_to_string("inputs/03.txt").unwrap().as_str()));
    }
}
