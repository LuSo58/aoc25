use itertools::Itertools;
use std::convert::identity;
use std::iter::from_fn;

pub fn solve_01(input: &str) -> i64 {
    input
        .split(',')
        .map(|pair| {
            let (lhs, rhs) = pair.split_once('-').unwrap();
            let lhs = lhs.parse::<i64>().unwrap();
            let rhs = rhs.parse::<i64>().unwrap();
            (lhs..=rhs).into_iter().filter(|&n| {
                if n.ilog10() % 2 == 1 {
                    let divisor = 10i64.pow((n.ilog10() + 1) / 2);
                    n / divisor == n % divisor
                } else {
                    false
                }
            })
        })
        .flatten()
        .sum()
}

pub fn solve_02(input: &str) -> i64 {
    input
        .split(',')
        .map(|pair| {
            let (lhs, rhs) = pair.split_once('-').unwrap();
            let lhs = lhs.parse::<i64>().unwrap();
            let rhs = rhs.parse::<i64>().unwrap();
            (lhs..=rhs).into_iter().filter(|&n| {
                let n_digits = n.ilog10() + 1;
                (1..=n_digits / 2)
                    .map(|digit_divisor| {
                        if n_digits % digit_divisor == 0 {
                            let divisor = 10i64.pow(digit_divisor);
                            let mut n = n;
                            from_fn(|| {
                                let reminder = n % divisor;
                                let prev_n = n;
                                n /= divisor;
                                if prev_n != 0 { Some(reminder) } else { None }
                            })
                            .all_equal()
                        } else {
                            false
                        }
                    })
                    .any(identity)
            })
        })
        .flatten()
        .sum()
}

#[cfg(test)]
mod test {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn it_works() {
        let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";
        assert_eq!(solve_01(input), 1227775554);
        println!("{}", solve_01(read_to_string("inputs/02.txt").unwrap().as_str()));
        assert_eq!(solve_02(input), 4174379265);
        println!("{}", solve_02(read_to_string("inputs/02.txt").unwrap().as_str()));
    }
}
