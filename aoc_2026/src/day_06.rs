use std::collections::{HashMap, HashSet, VecDeque};

use aoc_lib::{direction::cardinal::Direction, matrix::Grid};
use common::{Answer, solution};
use nd_vec::vector;

solution!("Obscured Airfield", 6);

fn part_a(input: &str) -> Answer {
    let map = parse(input);
    let border = (map.iter())
        .filter(|x| x.1.len() != 4)
        .map(|x| *x.0)
        .collect::<HashSet<_>>();

    let (mut max, mut max_depth) = (0, 0);
    for light in map.keys() {
        let mut queue = VecDeque::new();
        let mut seen = HashSet::new();
        queue.push_back((light, 0));

        while let Some((next, depth)) = queue.pop_front() {
            if !seen.insert(next) {
                continue;
            }

            if border.contains(next) {
                if depth > max_depth {
                    max_depth = depth;
                    max = *light;
                }

                break;
            }

            for n in &map[next] {
                queue.push_back((n, depth + 1));
            }
        }
    }

    max.into()
}

// i dont wanna hear it... it works...
fn part_b(input: &str) -> Answer {
    let map = parse(input);
    let border = (map.iter())
        .filter(|x| x.1.len() != 4)
        .map(|x| *x.0)
        .collect::<HashSet<_>>();
    let corner = (map.iter())
        .filter(|x| x.1.len() == 2)
        .map(|x| *x.0)
        .collect::<HashSet<_>>();

    let side = (border.len() + 4) / 4;
    println!("{} → {side}\n", border.len());
    let mut grid = Grid::new(vector!(side, side), 0);

    let mut last = *corner.iter().next().unwrap();
    let mut placed = HashSet::new();
    let mut pos = vector!(0, 0);
    let mut dir = Direction::Right;

    placed.insert(last);
    grid.set(pos, last);

    let mut f = 0;
    while f < 4 {
        let Some(next) = dir.try_advance(pos) else {
            dir = dir.turn_right();
            f += 1;
            continue;
        };

        if !grid.get(next).map(|&x| x == 0).unwrap_or_default() {
            dir = dir.turn_right();
            f += 1;
            continue;
        };

        pos = next;

        for &n in &map[&last] {
            if border.contains(&n) && placed.insert(n) {
                grid.set(pos, n);
                placed.insert(last);
                last = n;
                println!("{grid:?}");
                f = 0;
                break;
            }
        }
    }

    loop {
        let pass = (grid.iter())
            .filter(|x| *x.1 == 0)
            .map(|x| x.0)
            .collect::<Vec<_>>();
        if pass.is_empty() {
            break;
        }

        for pos in pass.into_iter() {
            let mut possible = HashMap::<u64, u8>::new();
            let mut count = 0;

            for d in Direction::ALL {
                if let Some(pos) = d.try_advance(pos)
                    && let Some(n) = grid.get(pos)
                    && *n != 0
                {
                    count += 1;
                    for p in &map[n] {
                        // only increment if n/pos is not already surrounded by p
                        if grid.find(*p).is_none() {
                            *possible.entry(*p).or_default() += 1;
                        }
                    }
                }
            }

            let mut iter = possible.iter().filter(|x| *x.1 >= count);
            if let Some(result) = iter.next()
                && iter.next().is_none()
            {
                grid.set(pos, *result.0);
            }
        }
    }

    let center = vector!(side / 2, side / 2);
    dbg!(grid.get(center));

    for _ in 0..4 {
        let mut next = grid.clone();
        for (pos, value) in grid.iter() {
            let rot = vector!(
                center.x() + center.y() - pos.y(),
                center.y() + pos.x() - center.x()
            );
            next.set(rot, *value);
        }

        grid = next;

        let a = grid.find(1).unwrap();
        let b = grid.find(2).unwrap();
        let transform = |pos| vector!(47, 30) + pos - a; // -1 DOF

        if transform(b) == vector!(29, 59) {
            println!("1: {:?}", transform(grid.find(1).unwrap()));
            println!("2: {:?}", transform(grid.find(2).unwrap()));
            println!("3: {:?}", transform(grid.find(3).unwrap()));
            println!("⇒ {:?}", transform(grid.find(2026).unwrap()));
        }
    }

    Answer::Unimplemented
}

fn parse(input: &str) -> HashMap<u64, Vec<u64>> {
    let mut map = HashMap::<u64, Vec<u64>>::new();
    for line in input.trim().lines() {
        let (a, b) = line.split_once('-').unwrap();
        let a = a.parse::<u64>().unwrap();

        for b in b.split(',') {
            let b = b.parse::<u64>().unwrap();

            map.entry(a).or_default().push(b);
            map.entry(b).or_default().push(a);
        }
    }

    map
}

#[cfg(test)]
mod test {
    use indoc::indoc;

    const CASE: &str = indoc! {"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    "};

    #[test]
    fn part_a() {
        assert_eq!(super::part_a(CASE), 6.into());
    }

    #[test]
    fn part_b() {
        assert_eq!(super::part_b(CASE), ().into());
    }
}
