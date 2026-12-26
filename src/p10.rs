use rayon::prelude::*;
use std::collections::HashMap;
use std::convert::identity;
use std::sync::atomic::{AtomicI32, Ordering};

#[derive(Debug, Clone)]
struct Machine {
    lights: u16,
    buttons: Vec<(u16, Vec<usize>)>,
    joltage: Vec<u16>,
}

fn parse_input(input: &str) -> Vec<Machine> {
    input
        .lines()
        .map(|line| {
            let (lights, rest) = line.split_once(' ').unwrap();
            let (buttons, joltage) = rest.rsplit_once(' ').unwrap();
            let lights = lights.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
            let lights = lights.chars().rev().fold(0, |lights, position| {
                lights << 1
                    | match position {
                        '#' => 1,
                        _ => 0,
                    }
            });
            let buttons = buttons
                .split(' ')
                .map(|button| {
                    button
                        .strip_prefix('(')
                        .unwrap()
                        .strip_suffix(')')
                        .unwrap()
                        .split(',')
                        .map(|n| n.parse::<u16>().unwrap())
                        .fold((0, vec![]), |(acc, mut indexes), index| {
                            indexes.push(index as usize);
                            (acc | (1 << index), indexes)
                        })
                })
                .collect();
            let joltage = joltage
                .strip_prefix('{')
                .unwrap()
                .strip_suffix('}')
                .unwrap()
                .split(',')
                .map(|n| n.parse().unwrap())
                .collect();

            Machine {
                lights,
                buttons,
                joltage,
            }
        })
        .collect()
}

fn solve_01_recursive(lights: u16, buttons: &[(u16, Vec<usize>)]) -> Option<usize> {
    if lights == 0 {
        Some(0)
    } else if buttons.is_empty() {
        None
    } else {
        match (
            solve_01_recursive(lights, &buttons[1..]),
            solve_01_recursive(lights ^ buttons[0].0, &buttons[1..]).map(|x| x + 1),
        ) {
            (Some(unset), Some(set)) => Some(unset.min(set)),
            (lhs, rhs) => lhs.or(rhs),
        }
    }
}

pub fn solve_01(input: &str) -> usize {
    let machines = parse_input(input);
    machines
        .into_iter()
        .map(|machine| solve_01_recursive(machine.lights, machine.buttons.as_slice()).unwrap())
        .sum()
}

fn solve_02_recursive<'a>(
    joltage: Vec<u16>,
    buttons: &'a [(u16, Vec<usize>)],
    mut best: Option<usize>,
    cache: &mut HashMap<(Vec<u16>, &'a [(u16, Vec<usize>)]), Option<usize>>,
) -> Option<usize> {
    let key = (joltage, buttons);
    if let Some(result) = cache.get(&key) {
        result.clone()
    } else {
        let (joltage, buttons) = key;
        let result = {
            if joltage.iter().all(|&j| j == 0) {
                Some(0)
            } else if buttons.is_empty() {
                None
            } else {
                let button = buttons[0].1.as_slice();
                (0usize..)
                    .map_while(|n| {
                        if best.map(|x| x <= n).unwrap_or(false) {
                            None
                        } else if button.iter().all(|&idx| joltage[idx] >= n as u16) {
                            let mut joltage = joltage.clone();
                            for &index in button {
                                joltage[index] -= n as u16;
                            }
                            let result = solve_02_recursive(
                                joltage,
                                &buttons[1..],
                                best.map(|x| x - n),
                                cache,
                            )
                            .map(|min| min + n);
                            best = best.iter().chain(result.iter()).cloned().min();
                            Some(result)
                        } else {
                            None
                        }
                    })
                    .filter_map(identity)
                    .min()
            }
        };
        cache.insert((joltage, buttons), result.clone());
        result
    }
}

pub fn solve_02(input: &str) -> usize {
    let machines = parse_input(input);
    let progress = AtomicI32::new(0);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .unwrap();
    pool.install(|| {
        machines
            .into_par_iter()
            .map(|machine| {
                let mut cache = Default::default();
                let current = progress.fetch_add(1, Ordering::Relaxed);
                println!("{current}");
                solve_02_recursive(
                    machine.joltage,
                    machine.buttons.as_slice(),
                    None,
                    &mut cache,
                )
                .unwrap()
            })
            .sum()
    })
}

#[cfg(test)]
mod test {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn it_works() {
        let input = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";
        assert_eq!(solve_01(input), 7);
        println!(
            "{}",
            solve_01(read_to_string("inputs/10.txt").unwrap().as_str())
        );
        assert_eq!(solve_02(input), 33);
        println!(
            "{}",
            solve_02(read_to_string("inputs/10.txt").unwrap().as_str())
        );
    }
}
