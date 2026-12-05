use std::collections::{HashSet, VecDeque};

use common::{Answer, solution};
use itertools::Itertools;

solution!("Rhythmic Factory", 5);

fn part_a(input: &str) -> Answer {
    let operations = parse(input);
    println!("{operations:?}");

    let mut seen = HashSet::new();
    for ((a, b), c) in (operations.iter())
        .cartesian_product(operations.iter())
        .cartesian_product(operations.iter())
    {
        let num = c.apply(b.apply(a.apply(0)));
        println!("{a:?} {b:?} {c:?} = {num}");
        seen.insert(num);
    }

    for (a, b) in (operations.iter()).cartesian_product(operations.iter()) {
        let num = b.apply(a.apply(0));
        seen.insert(num);
    }

    for a in operations.iter() {
        let num = a.apply(0);
        seen.insert(num);
    }

    println!("{seen:?}");

    seen.iter().sum::<u64>().into()
}

fn part_b(input: &str) -> Answer {
    let operations = parse(input);

    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(0);

    while let Some(num) = queue.pop_front() {
        for operation in operations.iter() {
            let next = operation.apply(num);
            if next <= 9999 && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }

    seen.iter().sum::<u64>().into()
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
    pub fn apply(self, old: u64) -> u64 {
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
fn digit_swap(mut num: u64, from: u8, to: u8) -> u64 {
    let (from, to) = (from as u64, to as u64);
    if num == 0 && from == 0 {
        return to as u64;
    }

    let mut out = 0;

    let mut place = 1;
    while num > 0 {
        let mut digit = num % 10;
        if digit == from {
            digit = to;
        }

        out += place * digit;
        place *= 10;
        num /= 10;
    }

    out
}

fn to_octal(mut num: u64) -> u64 {
    let mut out = 0;

    let mut place = 1;
    while num > 0 {
        out += place * (num % 8);
        num /= 8;
        place *= 10;
    }

    out
}

fn parse(input: &str) -> Vec<Operation> {
    input
        .split_ascii_whitespace()
        .map(|x| {
            let x = &x[1..x.len() - 1];
            if x == "bksp" {
                Operation::Delete
            } else if x == "oct" {
                Operation::Octal
            } else if let Some(num) = x.strip_prefix('*') {
                Operation::Multiply(num.parse().unwrap())
            } else if let Some(num) = x.strip_prefix('/') {
                Operation::Divide(num.parse().unwrap())
            } else if let Ok(num) = x.parse() {
                Operation::Append(num)
            } else if &x[1..3] == "->" {
                let a = x[0..1].parse().unwrap();
                let b = x[3..4].parse().unwrap();
                Operation::Swap(a, b)
            } else {
                panic!()
            }
        })
        .collect()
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
