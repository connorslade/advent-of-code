use std::ops::Range;

use common::{Answer, solution};
use itertools::Itertools;

solution!("Word Pass", 8);

fn part_a(input: &str) -> Answer {
    solve(input, 0)
}

fn part_b(input: &str) -> Answer {
    solve(input, 100000000000000)
}

fn solve(input: &str, offset: u64) -> Answer {
    let (seed, range) = parse(input);
    let seed = seed.as_bytes();
    let l0 = seed.len() as u64;

    range
        .map(|i| char_at(l0, i + offset))
        .map(|i| seed[i as usize] as char)
        .collect::<String>()
        .into()
}

// what iteration placed each char?
// n are chars added on iteration n, so the length is:
// 1 3 6 10 15 21 28 36 45 55 66... l₀ + n(n + 1) / 2
//
// therefore the iteration that created some length is (solving for n)
// n^2 + n - 2 * (l - l_0) = 0
// n = -1 + sqrt(1 -4 * -2 * (l - l₀)) / 2
// n = -1 + sqrt(8 * (l - l₀) + 1) / 2
// n = sqrt(8 * (l - l₀) + 1) / 2 -1
//
// from there you can use a few iterations to find which seed char is eventually
// reached. fun problem.
fn char_at(l0: u64, base: u64) -> u64 {
    if base < l0 {
        return base;
    }

    let n = (((base - l0) * 8 + 1).isqrt() - 1) / 2 + 1;
    let step_start = l0 + (n - 1) * n / 2;
    let result = 2 * (n - 1) + step_start - base;
    return char_at(l0, result);
}

fn parse(input: &str) -> (&str, Range<u64>) {
    let lines = input.lines().map(|x| x.split_once(": ").unwrap().1);
    let (seed, start, len) = lines.collect_tuple().unwrap();

    let [start, len] = [start, len].map(|x| x.parse::<u64>().unwrap());
    (seed, (start - 1)..(start + len - 1))
}

#[cfg(test)]
mod test {
    use indoc::indoc;

    const CASE: &str = indoc! {"
        Seed: abcde
        Password start: 60
        Password length: 8
    "};

    #[test]
    fn part_a() {
        assert_eq!(super::part_a(CASE), "dceacbed".into());
    }

    #[test]
    fn part_b() {
        assert_eq!(super::part_b(CASE), "edebcaac".into());
    }
}
