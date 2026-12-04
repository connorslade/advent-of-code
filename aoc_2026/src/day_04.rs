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
    let full = full.chars().collect::<Vec<_>>();

    'outer: for n in 1..=full.len() {
        let clean_seq = full.iter().take(n).collect::<Vec<_>>();
        let mut seq = clean_seq.clone();

        for (i, c) in full.iter().enumerate() {
            let n = i % seq.len();

            if *c == '?' {
            } else if *seq[n] == '?' {
                seq[n] = c;
            } else if c == seq[n] {
                continue;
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
        assert_eq!(super::part_a(CASE), 16.into());
    }

    #[test]
    fn part_b() {
        assert_eq!(super::part_b(CASE), ().into());
    }
}
