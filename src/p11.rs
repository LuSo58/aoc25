use btree_range_map::RangeSet;

fn parse_input(input: &str) -> (RangeSet<i64>, Vec<i64>) {
    let (ranges, indexes) = input.split_once("\n\n").unwrap();
    let ranges = ranges
        .lines()
        .map(|line| {
            let (lhs, rhs) = line.split_once('-').unwrap();
            let lhs = lhs.parse().unwrap();
            let rhs = rhs.parse().unwrap();
            lhs..=rhs
        })
        .collect();
    let indexes = indexes.lines().map(|line| line.parse().unwrap()).collect();
    (ranges, indexes)
}

pub fn solve_01(input: &str) -> usize {
    let (ranges, indexes) = parse_input(input);
    indexes.into_iter()
        .filter(|x| ranges.contains(*x))
        .count()
}

pub fn solve_02(input: &str) -> usize {
    let (ranges, _) = parse_input(input);
    ranges.len() as usize
}

#[cfg(test)]
mod test {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn it_works() {
        let input = "3-5
10-14
16-20
12-18

1
5
8
11
17
32";
        assert_eq!(solve_01(input), 3);
        println!("{}", solve_01(read_to_string("inputs/05.txt").unwrap().as_str()));
        assert_eq!(solve_02(input), 14);
        println!("{}", solve_02(read_to_string("inputs/05.txt").unwrap().as_str()));
    }
}
