use aoc_lib::matrix::Grid;
use common::{Answer, solution};
use nd_vec::{Vector, vector};

solution!("Foggy Forest", 3);

fn part_a(input: &str) -> Answer {
    let map = Grid::parse(input, |x| x == '#');
    let points = map.iter().filter(|x| *x.1).map(|x| x.0).collect::<Vec<_>>();

    let mut count = 0;
    for tl in points.iter() {
        for n in 1.. {
            let br = vector!(tl.x() + n, tl.y() + n);
            if !map.contains(br) {
                break;
            }

            if !map[*tl]
                || !map[br]
                || !map[vector!(tl.x(), br.y())]
                || !map[vector!(br.x(), tl.y())]
            {
                continue;
            }

            count += 1;
        }
    }

    count.into()
}

fn part_b(input: &str) -> Answer {
    let map = Grid::parse(input, |x| x == '#');
    let points = map.iter().filter(|x| *x.1).map(|x| x.0).collect::<Vec<_>>();

    let mut count = 0;
    for a in points.iter() {
        let a = a.try_cast::<i32>().unwrap();
        for b in points.iter() {
            let b = b.try_cast::<i32>().unwrap();

            let vec = b - a;
            if vec == vector!(0, 0) {
                continue;
            }

            let rot = rotate_cw(vec);

            if !(a + rot)
                .try_cast::<usize>()
                .ok()
                .and_then(|p| map.get(p))
                .copied()
                .unwrap_or_default()
                || !(b + rot)
                    .try_cast::<usize>()
                    .ok()
                    .and_then(|p| map.get(p))
                    .copied()
                    .unwrap_or_default()
            {
                continue;
            }

            count += 1;
        }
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
        assert_eq!(super::part_a(CASE), 30.into());
    }

    #[test]
    fn part_b() {
        assert_eq!(super::part_b(CASE), 1.into());
    }
}
