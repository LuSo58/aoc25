use itertools::Itertools;
use std::ops::RangeInclusive;

trait RangeExt<T>
where
    T: Ord,
{
    fn intersection(&self, other: &Self) -> Self
    where
        Self: Sized,
        T: Clone,
    {
        Self::create(
            self.low().clone().max(other.low().clone()),
            self.high().clone().min(other.high().clone()),
        )
    }

    fn overlaps(&self, other: &Self) -> bool
    where
        Self: Sized,
        T: Clone,
    {
        !self.intersection(other).is_empty()
    }

    fn create(lhs: T, rhs: T) -> Self;
    fn low(&self) -> &T;
    fn high(&self) -> &T;
    fn is_empty(&self) -> bool;
}

impl<T> RangeExt<T> for RangeInclusive<T>
where
    T: Ord,
{
    fn create(lhs: T, rhs: T) -> Self {
        lhs..=rhs
    }

    fn low(&self) -> &T {
        self.start()
    }

    fn high(&self) -> &T {
        self.end()
    }

    fn is_empty(&self) -> bool {
        self.is_empty()
    }
}

fn parse_input(input: &str) -> Vec<(i64, i64)> {
    input
        .lines()
        .map(|line| {
            let (lhs, rhs) = line.split_once(',').unwrap();
            (lhs.parse().unwrap(), rhs.parse().unwrap())
        })
        .collect()
}

pub fn solve_01(input: &str) -> i64 {
    let points = parse_input(input);
    points
        .iter()
        .cloned()
        .cartesian_product(points.iter().cloned())
        .map(|(lhs, rhs)| (lhs.0 - rhs.0 + 1).abs() * (lhs.1 - rhs.1 + 1).abs())
        .max()
        .unwrap()
}

pub fn solve_02(input: &str) -> i64 {
    // let points = parse_input(input);
    // let (width, height) = points.iter().fold((0, 0), |(w, h), &(x, y)| (w.max(x), h.max(y)));
    // let (width, height) = (width + 1, height + 1);
    //
    // let mut image = GrayImage::new(width as u32, height as u32);
    // image.fill(0);
    //
    // let points_32 = points
    //     .iter()
    //     .map(|(x, y)| Point::new(*x as i32, *y as i32))
    //     .collect_vec();
    // draw_polygon_mut(&mut image, points_32.as_slice(), Luma([255]));
    //
    // let matrix = Array2::from_shape_vec(
    //     (height as usize, width as usize),
    //     image.pixels().map(|x| *x == Luma([255])).collect_vec(),
    // )
    // .unwrap();
    //
    // let result = AtomicI64::new(0);
    //
    // points
    //     .iter()
    //     .cloned()
    //     .enumerate()
    //     .cartesian_product(points.iter().cloned().enumerate())
    //     .filter_map(|((idx1, lhs), (idx2, rhs))| if idx1 < idx2 { Some((lhs, rhs)) } else { None })
    //     .par_bridge()
    //     .filter(|((x1, y1), (x2, y2))| (x1 - x2 + 1).abs() * (y1 - y2 + 1).abs() > result.load(Ordering::Relaxed))
    //     .filter_map(|((x1, y1), (x2, y2))| {
    //         let size = (x1 - x2 + 1).abs() * (y1 - y2 + 1).abs();
    //         let xl = x1.min(x2) as usize;
    //         let xh = x1.max(x2) as usize;
    //         let yl = y1.min(y2) as usize;
    //         let yh = y1.max(y2) as usize;
    //         if matrix.slice(s!(yl..=yh, xl..=xh)).into_iter().all(|x| *x) {
    //             result.fetch_max(size, Ordering::Release);
    //             println!("{size}");
    //             Some(size)
    //         } else {
    //             None
    //         }
    //     })
    //     .max()
    //     .unwrap()

    let points = parse_input(input);
    let edges: Vec<((i64, i64), (i64, i64))> = points.iter().cloned().circular_tuple_windows().collect();

    points
        .iter()
        .cloned()
        .cartesian_product(points.iter().cloned())
        .filter_map(|((x1, y1), (x2, y2))| {
            let xl = x1.min(x2);
            let xh = x1.max(x2);
            let yl = y1.min(y2);
            let yh = y1.max(y2);
            let xs = xl + 1..=xh - 1;
            let ys = yl + 1..=yh - 1;
            if edges.iter().cloned().all(|((x1, y1), (x2, y2))| {
                let cut_xl = x1.min(x2);
                let cut_xh = x1.max(x2);
                let cut_yl = y1.min(y2);
                let cut_yh = y1.max(y2);
                let cut_xs = cut_xl..=cut_xh;
                let cut_ys = cut_yl..=cut_yh;
                !(xs.overlaps(&cut_xs) && ys.overlaps(&cut_ys))
            }) {
                Some((xh - xl + 1).abs() * (yh - yl + 1).abs())
            } else {
                None
            }
        })
        .max()
        .unwrap()
}

#[cfg(test)]
mod test {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn it_works() {
        let input = "7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3";
        assert_eq!(solve_01(input), 50);
        println!("{}", solve_01(read_to_string("inputs/09.txt").unwrap().as_str()));
        assert_eq!(solve_02(input), 24);
        println!("{}", solve_02(read_to_string("inputs/09.txt").unwrap().as_str()));
    }
}
