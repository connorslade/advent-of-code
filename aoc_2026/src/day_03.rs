use aoc_lib::matrix::Grid;
use common::{Answer, solution};
use itertools::Itertools;
use nd_vec::{Vec2, Vector, vector};

solution!("Foggy Forest", 3);

fn part_a(input: &str) -> Answer {
    let map = Grid::parse(input, |x| x == '#');
    let points = map.iter().filter(|x| *x.1).map(|x| x.0).collect::<Vec<_>>();

    let mut count = 0;
    for tl in points.iter() {
        let mut br = vector!(tl.x() + 1, tl.y() + 1);
        while map.contains(br) {
            count += (map[*tl]
                && map[br]
                && map[vector!(tl.x(), br.y())]
                && map[vector!(br.x(), tl.y())]) as u64;
            br += vector!(1, 1);
        }
    }

    count.into()
}

fn part_b(input: &str) -> Answer {
    let map = Grid::parse(input, |x| x == '#');
    let points = (map.iter())
        .filter(|x| *x.1)
        .map(|x| x.0.try_cast::<i32>().unwrap())
        .collect::<Vec<_>>();

    let is_corner = |pos: Vec2<i32>| {
        (pos.try_cast::<usize>().ok())
            .and_then(|p| map.get(p).copied())
            .unwrap_or_default()
    };

    let mut count = 0;
    for (&a, &b) in points.iter().cartesian_product(points.iter()) {
        let vec = rotate_cw(b - a);
        count += (vec != vector!(0, 0) && is_corner(a + vec) && is_corner(b + vec)) as u64;
    }

    (count / 4).into()
}

fn rotate_cw(vec: Vector<i32, 2>) -> Vector<i32, 2> {
    vector!(vec.y(), -vec.x())
}

#[cfg(test)]
mod test {
    use indoc::indoc;

    const CASE: &str = indoc! {"
        #######
        #######
        #######
        #######
        #######
        #######
        #######
    "};

    #[test]
    fn part_a() {
        assert_eq!(super::part_a(CASE), 91.into());
    }

    #[test]
    fn part_b() {
        assert_eq!(super::part_b(CASE), 196.into());
    }
}
