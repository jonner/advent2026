use std::{collections::HashMap, fs::read_to_string};

fn main() {
    tracing_subscriber::fmt::init();
    let input_file = std::env::args()
        .nth(1)
        .expect("Please provide a file name as the first argument");
    tracing::debug!("Reading {input_file}");

    let input = read_to_string(&input_file).expect("Failed to read file");
    tracing::debug!("Read {} chars", input.len());

    let histogram = process(&input).expect("Failed to process input");
    let most = top_three(&histogram, most_common);
    let least = top_three(&histogram, least_common);

    println!("Most common: {most}");
    println!("Least common: {least}");
}

fn top_three<F: FnMut(&(u64, usize), &(u64, usize)) -> std::cmp::Ordering>(
    histogram: &HashMap<u64, usize>,
    sort_fn: F,
) -> u64 {
    let mut v = histogram.iter().map(|(k, v)| (*k, *v)).collect::<Vec<_>>();
    v.sort_by(sort_fn);
    let mut elts = v.iter().take(3).map(|(id, _n)| *id);
    let first = elts.next().expect("too few elements");
    let second = elts.next().expect("too few elements");
    let third = elts.next().expect("too few elements");
    let common = (first, second, third);
    common.0 * common.1 * common.2
}

fn least_common(a: &(u64, usize), b: &(u64, usize)) -> std::cmp::Ordering {
    a.1.cmp(&b.1)
}

fn most_common(a: &(u64, usize), b: &(u64, usize)) -> std::cmp::Ordering {
    a.1.cmp(&b.1).reverse()
}

fn process(input: &str) -> anyhow::Result<HashMap<u64, usize>> {
    let mut seen: HashMap<u64, usize> = HashMap::default();
    for line in input.lines() {
        let n: u64 = line.parse()?;
        seen.entry(n).and_modify(|val| *val += 1).or_insert(1);
    }
    Ok(seen)
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "57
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
76";

    const EXPECTED_MOST_COMMON: u64 = 186276;
    const EXPECTED_LEAST_COMMON: u64 = 193050;

    #[test]
    fn test() {
        tracing_subscriber::fmt::init();
        let histogram = process(INPUT).expect("Failed to process input");
        let out = top_three(&histogram, most_common);
        assert_eq!(out, EXPECTED_MOST_COMMON);
        let out = top_three(&histogram, least_common);
        assert_eq!(out, EXPECTED_LEAST_COMMON);
    }
}
