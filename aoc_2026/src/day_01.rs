use common::{Answer, solution};
use itertools::Itertools;

solution!("Dusty Shed", 1);

fn part_a(input: &str) -> Answer {
    input
        .lines()
        .map(|x| x.parse::<u64>().unwrap())
        .counts()
        .iter()
        .sorted_by_key(|a| *a.1)
        .rev()
        .take(3)
        .map(|a| *a.0)
        .product::<u64>()
        .into()
}

fn part_b(input: &str) -> Answer {
    input
        .lines()
        .map(|x| x.parse::<u64>().unwrap())
        .counts()
        .iter()
        .sorted_by_key(|a| *a.1)
        .take(3)
        .map(|a| *a.0)
        .product::<u64>()
        .into()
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
        assert_eq!(super::part_b(CASE), ().into());
    }
}
