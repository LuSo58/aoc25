use itertools::Itertools;
use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::rc::Rc;

type Coord = i64;

type Point = (Coord, Coord, Coord);

type Network = Rc<RefCell<Vec<Point>>>;

fn parse_input(input: &str) -> Vec<Point> {
    input
        .lines()
        .map(|line| {
            let (x, rhs) = line.split_once(',').unwrap();
            let (y, z) = rhs.split_once(',').unwrap();
            (x.parse().unwrap(), y.parse().unwrap(), z.parse().unwrap())
        })
        .collect()
}

pub fn solve_01(input: &str, mut edges: usize) -> usize {
    let nodes = parse_input(input);
    let mut distances = nodes
        .iter()
        .cloned()
        .enumerate()
        .cartesian_product(nodes.iter().cloned().enumerate())
        .filter_map(|((idx1, (x1, y1, z1)), (idx2, (x2, y2, z2)))| {
            if idx1 < idx2 {
                Some((
                    ((x1 - x2).pow(2) + (y1 - y2).pow(2) + (z1 - z2).pow(2)).isqrt(),
                    (x1, y1, z1),
                    (x2, y2, z2),
                ))
            } else {
                None
            }
        })
        .collect_vec();
    distances.sort_unstable();
    let mut networks: Vec<Network> = Default::default();
    let mut indexes: HashMap<Point, Network> = Default::default();
    for (_, n1, n2) in distances {
        match (indexes.contains_key(&n1), indexes.contains_key(&n2)) {
            (false, false) => {
                let network = Rc::new(RefCell::new(vec![n1, n2]));
                indexes.insert(n1, network.clone());
                indexes.insert(n2, network.clone());
                networks.push(network);
            }
            (true, true) => {
                if !indexes.get(&n1).unwrap().borrow().contains(&n2) {
                    // Merge
                    let net1 = indexes.get(&n1).unwrap().clone();
                    let net2 = indexes.get(&n2).unwrap().clone();
                    for &nx in net2.borrow().iter() {
                        net1.borrow_mut().push(nx);
                        indexes.insert(nx, net1.clone());
                    }
                    let old_idx = networks.iter().find_position(|x| **x == net2).unwrap().0;
                    networks.remove(old_idx);
                }
            }
            (lhs, _) => {
                let (present, absent) = if lhs { (n1, n2) } else { (n2, n1) };
                let net = indexes.get(&present).unwrap().clone();
                net.borrow_mut().push(absent);
                indexes.insert(absent, net.clone());
            }
        }
        edges -= 1;
        if edges == 0 {
            break;
        }
    }
    networks
        .into_iter()
        .map(|net| net.borrow().len())
        .sorted_by_key(|&x| Reverse(x))
        .take(3)
        .product()
}

pub fn solve_02(input: &str) -> Coord {
    let nodes = parse_input(input);
    let mut distances = nodes
        .iter()
        .cloned()
        .enumerate()
        .cartesian_product(nodes.iter().cloned().enumerate())
        .filter_map(|((idx1, (x1, y1, z1)), (idx2, (x2, y2, z2)))| {
            if idx1 < idx2 {
                Some((
                    ((x1 - x2).pow(2) + (y1 - y2).pow(2) + (z1 - z2).pow(2)).isqrt(),
                    (x1, y1, z1),
                    (x2, y2, z2),
                ))
            } else {
                None
            }
        })
        .collect_vec();
    distances.sort_unstable();
    let mut networks: Vec<Network> = Default::default();
    let mut indexes: HashMap<Point, Network> = Default::default();
    let mut result = None;
    for (_, n1, n2) in distances {
        match (indexes.contains_key(&n1), indexes.contains_key(&n2)) {
            (false, false) => {
                let network = Rc::new(RefCell::new(vec![n1, n2]));
                indexes.insert(n1, network.clone());
                indexes.insert(n2, network.clone());
                networks.push(network);
            }
            (true, true) => {
                if !indexes.get(&n1).unwrap().borrow().contains(&n2) {
                    // Merge
                    let net1 = indexes.get(&n1).unwrap().clone();
                    let net2 = indexes.get(&n2).unwrap().clone();
                    for &nx in net2.borrow().iter() {
                        net1.borrow_mut().push(nx);
                        indexes.insert(nx, net1.clone());
                    }
                    let old_idx = networks.iter().find_position(|x| **x == net2).unwrap().0;
                    networks.remove(old_idx);
                }
            }
            (lhs, _) => {
                let (present, absent) = if lhs { (n1, n2) } else { (n2, n1) };
                let net = indexes.get(&present).unwrap().clone();
                net.borrow_mut().push(absent);
                indexes.insert(absent, net.clone());
            }
        }
        if indexes.len() == nodes.len() {
            result = Some(n1.0 * n2.0);
            break;
        }
    }
    result.unwrap()
}

#[cfg(test)]
mod test {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn it_works() {
        let input = "162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689";
        assert_eq!(solve_01(input, 10), 40);
        println!("{}", solve_01(read_to_string("inputs/08.txt").unwrap().as_str(), 1000));
        assert_eq!(solve_02(input), 25272);
        println!("{}", solve_02(read_to_string("inputs/08.txt").unwrap().as_str()));
    }
}
