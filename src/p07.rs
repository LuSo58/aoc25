use itertools::Itertools;
use ndarray::Array2;

pub fn solve_01(input: &str) -> usize {
    let row_count = input.lines().count();
    let char_gen = input.chars().filter(|c| !c.is_whitespace()).collect_vec();
    let matrix = Array2::from_shape_vec((row_count, char_gen.len() / row_count), char_gen).unwrap();
    matrix
        .rows()
        .into_iter()
        .dropping(1)
        .fold(
            (0, matrix.row(0).into_iter().map(|&c| c == 'S').collect_vec()),
            |(mut splits, beams), row| {
                let mut new_beams = beams.clone();
                for (idx, (beam, splitter)) in beams.into_iter().zip_eq(row.into_iter().map(|&c| c == '^')).enumerate()
                {
                    if beam && splitter {
                        new_beams[idx - 1] = true;
                        new_beams[idx + 1] = true;
                        new_beams[idx] = false;
                        splits += 1;
                    }
                }

                (splits, new_beams)
            },
        )
        .0
}

pub fn solve_02(input: &str) -> usize {
    let row_count = input.lines().count();
    let char_gen = input.chars().filter(|c| !c.is_whitespace()).collect_vec();
    let matrix = Array2::from_shape_vec((row_count, char_gen.len() / row_count), char_gen).unwrap();
    matrix
        .rows()
        .into_iter()
        .dropping(1)
        .fold(
            matrix
                .row(0)
                .into_iter()
                .map(|&c| if c == 'S' { 1 } else { 0 })
                .collect_vec(),
            |beams, row| {
                let mut new_beams = vec![0; beams.len()];
                for (idx, (beam, splitter)) in beams.into_iter().zip_eq(row.into_iter().map(|&c| c == '^')).enumerate()
                {
                    if beam != 0 {
                        if splitter {
                            new_beams[idx - 1] += beam;
                            new_beams[idx + 1] += beam;
                        } else {
                            new_beams[idx] += beam;
                        }
                    }
                }

                new_beams
            },
        )
        .into_iter()
        .sum()
}

#[cfg(test)]
mod test {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn it_works() {
        let input = ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";
        assert_eq!(solve_01(input), 21);
        println!("{}", solve_01(read_to_string("inputs/07.txt").unwrap().as_str()));
        assert_eq!(solve_02(input), 40);
        println!("{}", solve_02(read_to_string("inputs/07.txt").unwrap().as_str()));
    }
}
