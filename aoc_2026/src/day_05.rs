use std::collections::{HashSet, VecDeque};

use common::{Answer, solution};

solution!("Rhythmic Factory", 5);

fn part_a(input: &str) -> Answer {
    solve(input, Some(3)).into()
}

fn part_b(input: &str) -> Answer {
    solve(input, None).into()
}

fn solve(input: &str, max_depth: Option<u64>) -> u64 {
    let operations = input
        .split_whitespace()
        .map(Operation::parse)
        .collect::<Vec<_>>();

    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((0, 0));

    while let Some((num, depth)) = queue.pop_front() {
        for operation in operations.iter() {
            let next = operation.apply(num);
            if next <= 9999 && seen.insert(next) && Some(depth + 1) != max_depth {
                queue.push_back((next, depth + 1));
            }
        }
    }

    seen.iter().sum::<u64>()
}

#[derive(Debug, Copy, Clone)]
enum Operation {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Swap(u8, u8),
    Octal,
    Delete,
}

impl Operation {
    fn parse(input: &str) -> Self {
        match &input.as_bytes()[1..input.len() - 1] {
            b"bksp" => Operation::Delete,
            b"oct" => Operation::Octal,
            &[b'*', d] => Operation::Multiply(d - b'0'),
            &[b'/', d] => Operation::Divide(d - b'0'),
            &[d] => Operation::Append(d - b'0'),
            &[a, b'-', b'>', b] => Operation::Swap(a - b'0', b - b'0'),
            _ => Operation::Delete,
        }
    }

    fn apply(self, old: u64) -> u64 {
        match self {
            Operation::Append(x) => old * 10 + x as u64,
            Operation::Multiply(x) => old * x as u64,
            Operation::Divide(x) => old / x as u64,
            Operation::Swap(a, b) => digit_swap(old, a, b),
            Operation::Octal => to_octal(old),
            Operation::Delete => old / 10,
        }
    }
}

// u will never catch me using string operations to work with numbers
fn digit_swap(num: u64, from: u8, to: u8) -> u64 {
    (0..digits(num, 10))
        .map(|e| u64::pow(10, e))
        .map(|p| {
            let digit = ((num / p) % 10) as u8;
            p * [digit, to][(digit == from) as usize] as u64
        })
        .sum()
}

fn to_octal(num: u64) -> u64 {
    (0..digits(num, 8))
        .map(|i| u64::pow(10, i) * ((num / u64::pow(8, i)) % 8))
        .sum()
}

fn digits(number: u64, base: u64) -> u32 {
    number.checked_ilog(base).map(|x| x + 1).unwrap_or_default()
}

#[cfg(test)]
mod test {
    use indoc::indoc;

    const CASE: &str = indoc! {"
        [9] [*9] [/2] [1->9] [oct] [bksp]
    "};

    #[test]
    fn part_a() {
        assert_eq!(super::part_a(CASE), 4268.into());
    }

    #[test]
    fn part_b() {
        assert_eq!(super::part_b(CASE), 35332647.into());
    }
}
