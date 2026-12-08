use common::{Answer, solution};

solution!("Word Pass", 8);

fn part_a(input: &str) -> Answer {
    let params = parse(input);
    let needed_len = (params.start - 1) + params.length;

    let mut working = params.seed.as_bytes().to_vec();

    let mut n = 0;
    while working.len() < needed_len as usize {
        // n to (n + n + 1)
        let start_idx = working.len();
        for i in (0..(n + 1)).rev() {
            working.push(working[n + i]);
        }
        let end_idx = working.len() - 1;

        println!("iter {n} placed {start_idx}-{end_idx}");
        n += 1;
    }

    let start = (params.start - 1) as usize;
    let length = params.length as usize;

    String::from_utf8_lossy(&working[start..(start + length)])
        .into_owned()
        .into()
}

fn part_b(input: &str) -> Answer {
    let params = parse(input);
    let l0 = params.seed.len();
    let start = (params.start - 1) as usize + 100000000000000;
    let length = params.length as usize;

    let seed = params.seed.as_bytes();
    (start..(start + length))
        .map(|i| seed[char_at(l0, i)] as char)
        .collect::<String>()
        .into()
}

fn char_at(l0: usize, base: usize) -> usize {
    if base < l0 {
        return base;
    }

    let placed_n = (((base - l0) * 8 + 1).isqrt() - 1) / 2 + 1;

    let n_start = l0 + (placed_n - 1) * (placed_n) / 2;
    let n_end = l0 + (placed_n) * (placed_n + 1) / 2;

    let delta = base - n_start;
    let result = 2 * (placed_n - 1) - delta;

    // println!(
    //     "placed in iter {placed_n}, {n_start}..{n_end} ref {}..{} ⇒ {result}",
    //     2 * (placed_n - 1),
    //     placed_n - 1,
    // );

    return char_at(l0, result);
}

#[derive(Debug)]
pub struct Params {
    seed: String,
    start: u64,
    length: u64,
}

fn parse(input: &str) -> Params {
    let mut lines = input.lines();
    let (_, seed) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, start) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, len) = lines.next().unwrap().split_once(": ").unwrap();

    Params {
        seed: seed.to_owned(),
        start: start.parse().unwrap(),
        length: len.parse().unwrap(),
    }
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
