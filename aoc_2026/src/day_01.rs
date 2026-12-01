use std::collections::HashMap;

use common::{Answer, solution};
use itertools::Itertools;

solution!("Dusty Shed", 1);

fn part_a(input: &str) -> Answer {
    counts(input)
        .iter()
        .sorted_by_key(|(_, count)| *count)
        .rev()
        .take(3)
        .map(|(value, _)| *value)
        .product::<u64>()
        .into()
}

fn part_b(input: &str) -> Answer {
    counts(input)
        .iter()
        .sorted_by_key(|(_, count)| *count)
        .take(3)
        .map(|(value, _)| *value)
        .product::<u64>()
        .into()
}

fn counts(input: &str) -> HashMap<u64, usize> {
    input.lines().map(|x| x.parse::<u64>().unwrap()).counts()
}

#[cfg(test)]
mod test {
    use indoc::indoc;

    const CASE: &str = indoc! {"
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
    "};

    #[test]
    fn part_a() {
        assert_eq!(super::part_a(CASE), 186276.into());
    }

    #[test]
    fn part_b() {
        assert_eq!(super::part_b(CASE), 193050.into());
    }
}
