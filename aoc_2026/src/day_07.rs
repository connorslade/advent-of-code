use std::{
    collections::{HashMap, HashSet},
    fmt::Debug,
};

use common::{Answer, solution};
use nalgebra::Vector2;

solution!("Lava Flows", 7);

fn part_a(input: &str) -> Answer {
    let locations = parse(input);

    println!("{locations:?}");

    let shovel = location_of(&locations, "SHOVEL");
    format!("{},{}", shovel.x, shovel.y).into()
}

fn part_b(_input: &str) -> Answer {
    ().into()
}

fn location_of(locations: &HashMap<String, HashSet<Location>>, key: &str) -> Vector2<i64> {
    let set = &locations[key];
    assert!(set.len() == 1);
    match set.iter().next().unwrap() {
        Location::Literal(pos) => *pos,
        Location::Delta(origin, delta) => location_of(locations, &origin) + delta,
        Location::Midpoint(a, b) => (location_of(locations, &a) + location_of(locations, &b)) / 2,
    }
}

#[derive(Debug, Hash, PartialEq, Eq)]
enum Location {
    Literal(Vector2<i64>),
    Delta(String, Vector2<i64>),
    Midpoint(String, String),
}

fn parse(input: &str) -> HashMap<String, HashSet<Location>> {
    let mut locations = HashMap::<_, HashSet<_>>::new();

    for line in input.lines() {
        let mut parts = line.split_whitespace();

        let ident = parts.next().unwrap().to_owned();

        parts.next().unwrap(); // is

        let a = parts.next().unwrap();
        match a.as_bytes()[0] {
            b'a' => {
                let (x, y) = parts.next().unwrap().split_once(',').unwrap();
                let pos = Vector2::new(x.parse().unwrap(), y.parse().unwrap());
                (locations.entry(ident).or_default()).insert(Location::Literal(pos));
            }
            b'b' => {
                let a = parts.next().unwrap().to_owned();
                parts.next().unwrap();
                let b = parts.next().unwrap().to_owned();

                (locations.entry(ident).or_default()).insert(Location::Midpoint(a, b));
            }
            b'+' | b'-' => {
                let (x, y) = a.split_once(',').unwrap();
                let delta = Vector2::new(
                    x.trim_prefix('+').parse().unwrap(),
                    y.trim_prefix('+').parse().unwrap(),
                );

                parts.next().unwrap();
                let origin = parts.next().unwrap().to_owned();
                (locations.entry(ident).or_default()).insert(Location::Delta(origin, delta));
            }
            _ => panic!(),
        }
    }

    locations
}

#[cfg(test)]
mod test {
    use indoc::indoc;

    const CASE: &str = indoc! {"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
    "};

    #[test]
    fn part_a() {
        assert_eq!(super::part_a(CASE), "10185,13797".into());
    }

    #[test]
    fn part_b() {
        assert_eq!(super::part_b(CASE), ().into());
    }
}
