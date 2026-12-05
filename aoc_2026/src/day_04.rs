use common::{Answer, solution};
use itertools::Itertools;

solution!("Perilous Pier", 4);

fn part_a(input: &str) -> Answer {
    input.trim().lines().map(count).sum::<u64>().into()
}

fn part_b(input: &str) -> Answer {
    count(&input.split_whitespace().join("")).into()
}

fn count(full: &str) -> u64 {
    let full = full.as_bytes();

    'outer: for n in 1..=full.len() {
        let mut seq = full[..n].to_owned();
        for (i, c) in full.iter().copied().enumerate() {
            if c == b'?' || c == seq[i % n] {
                continue;
            } else if seq[i % n] == b'?' {
                seq[i % n] = c;
            } else {
                continue 'outer;
            }
        }

        return n as u64;
    }

    unreachable!()
}

#[cfg(test)]
mod test {
    use indoc::indoc;

    const CASE: &str = indoc! {"
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r
    "};

    #[test]
    fn part_a() {
        assert_eq!(super::part_a(CASE), 31.into());
    }

    #[test]
    fn part_b() {
        assert_eq!(super::part_b(CASE), 16.into());
    }
}
