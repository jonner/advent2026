use anyhow::anyhow;
use std::{collections::HashMap, fs::read_to_string};

fn main() {
    tracing_subscriber::fmt::init();
    let input_file = std::env::args()
        .nth(1)
        .expect("Please provide a file name as the first argument");
    tracing::debug!("Reading {input_file}");

    let input = read_to_string(&input_file).expect("Failed to read file");
    tracing::debug!("Read {} chars", input.len());

    let res = most_common(&input).expect("Failed to process input");

    println!("Result: {res}")
}

#[tracing::instrument(ret)]
fn top_three(mut histogram: HashMap<u64, usize>) -> Option<(u64, u64, u64)> {
    let mut v = histogram.drain().collect::<Vec<_>>();
    v.sort_by_key(|a| std::cmp::Reverse(a.1));
    let mut elts = v.iter().take(3).map(|(id, _n)| *id);
    let first = elts.next()?;
    let second = elts.next()?;
    let third = elts.next()?;
    Some((first, second, third))
}

#[tracing::instrument(ret)]
fn most_common(input: &str) -> anyhow::Result<u64> {
    let seen = process(input)?;
    let common = top_three(seen).ok_or_else(|| anyhow!("Failed to calculate top 3"))?;
    Ok(common.0 * common.1 * common.2)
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

    const EXPECTED: u64 = 186276;

    #[test]
    fn test() {
        tracing_subscriber::fmt::init();
        let out = most_common(INPUT).expect("Failed to process input");
        assert_eq!(out, EXPECTED);
    }
}
