use std::{collections::VecDeque, iter};

use common::{Answer, solution};
use itertools::Itertools;

solution!("Fulminating Farmland", 2);

fn part_a(input: &str) -> Answer {
    (iter::once(0).chain(parse(input)))
        .tuple_windows()
        .map(|(a, b)| (if b > a { b - a } else { 6 + b - a }) as u64)
        .sum::<u64>()
        .into()
}

fn part_b(input: &str) -> Answer {
    let counts = parse(input).into_iter().counts();
    let mut deque = (counts.into_iter())
        .sorted_by_key(|x| x.0)
        .collect::<VecDeque<_>>();

    let (mut current, mut out) = (0, 0);

    let first = deque.pop_front().unwrap();
    out += first.0 as u64;
    deque.push_back(first);

    while let Some(next) = deque.pop_back() {
        out += diff(current, next.0);
        out += next.1.saturating_sub(1) as u64 * 6;
        current = next.0;
    }

    out.into()
}

fn diff(a: u8, b: u8) -> u64 {
    (if b > a { b - a } else { 6 + b - a }) as u64
}

fn parse(input: &str) -> Vec<u8> {
    (input.trim().chars())
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        })
        .collect()
}

#[cfg(test)]
mod test {
    use indoc::indoc;

    const CASE: &str = indoc! {"
        obbvb
    "};

    #[test]
    fn part_a() {
        assert_eq!(super::part_a(CASE), 16.into());
    }

    #[test]
    fn part_b() {
        assert_eq!(super::part_b(CASE), 23.into());
    }
}
