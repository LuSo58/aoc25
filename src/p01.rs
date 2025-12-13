use itertools::Itertools;
use std::iter::{once, repeat};

fn parse(input: &str) -> Vec<i32> {
    input
        .lines()
        .map(|line| {
            let (lhs, rhs) = line.split_at(1);
            let distance = rhs.parse::<i32>().unwrap();
            if lhs == "L" { -distance } else { distance }
        })
        .collect_vec()
}

pub fn solve_01(input: &str) -> i32 {
    let numbers = parse(input);
    once(50)
        .chain(numbers.iter().cloned())
        .scan(0, |running, rotation| {
            *running += rotation;
            Some(*running)
        })
        .fold(0, |mut count1, next| {
            if next % 100 == 0 {
                count1 += 1;
            }
            count1
        })
}

pub fn solve_02(input: &str) -> i32 {
    let numbers = parse(input);
    once(50)
        .chain(numbers.iter().cloned())
        .map(|x| repeat(x.signum()).take(x.abs() as usize))
        .flatten()
        .scan(0, |running, rotation| {
            *running += rotation;
            Some(*running)
        })
        .fold(0, |mut count1, next| {
            if next % 100 == 0 {
                count1 += 1;
            }
            count1
        })
}

#[cfg(test)]
mod test {
    use super::*;
    use std::fs::read_to_string;

    const INPUT: &str = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

    #[test]
    fn it_works() {
        assert_eq!(solve_01(INPUT), 3);
        println!("{}", solve_01(read_to_string("inputs/01.txt").unwrap().as_str()));
        assert_eq!(solve_02(INPUT), 6);
        println!("{}", solve_02(read_to_string("inputs/01.txt").unwrap().as_str()));
    }
}
