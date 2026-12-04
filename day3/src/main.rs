use itertools::Itertools;
use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};
use tracing::debug;

fn main() {
    tracing_subscriber::fmt::init();
    let inpath = std::env::args()
        .nth(1)
        .expect("Please provide an input file as an argument");
    let contents = std::fs::read_to_string(inpath).expect("Failed to read file");
    let forest: Forest = contents.parse().expect("Failed to parse input");
    let nsquares = forest.find_squares();
    println!("Part 1: {nsquares}");
}

#[derive(Debug, Default)]
struct Forest {
    trees: HashMap<u32, HashSet<u32>>,
    size: u32,
}

impl FromStr for Forest {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut f = Forest::default();
        for (x, line) in s.trim().lines().enumerate() {
            for (y, c) in line.chars().enumerate() {
                if c == '#' {
                    let x = x.try_into().unwrap();
                    let y = y.try_into().unwrap();
                    f.trees.entry(x).or_insert(Default::default()).insert(y);
                }
            }
            f.size = x.try_into().unwrap();
        }
        Ok(f)
    }
}

impl Forest {
    fn find_squares(&self) -> u64 {
        // (x1, y1), (x2, y2)
        let mut found: HashSet<((u32, u32), (u32, u32))> = HashSet::default();
        for (x, y_vals) in self.trees.iter().filter(|(_, vals)| vals.len() > 1) {
            debug!(x, "Checking points in column");
            for y_pair in y_vals
                .iter()
                .array_combinations::<2>()
                .map(|[a, b]| (*a, *b))
            {
                debug!(?y_pair, "Checking pair...");
                let dist = y_pair.0.abs_diff(y_pair.1);
                if x + dist > self.size {
                    continue;
                }
                if let Some(rh) = self.trees.get(&(x + dist))
                    && rh.contains(&y_pair.0)
                    && rh.contains(&y_pair.1)
                {
                    let top_left = (*x, y_pair.0);
                    let bottom_right = (*x * dist, y_pair.1);
                    debug!(?top_left, ?bottom_right, "Found two corners");
                    found.insert((top_left, bottom_right));
                }
            }
        }
        debug!(?found, n = found.len());
        found.len().try_into().unwrap()
    }
}

#[cfg(test)]
mod test {
    use crate::Forest;

    #[test]
    fn test_parse() {
        let f: Forest = "#...#
.....
.....
.....
#...#"
            .parse()
            .expect("Failed to parse");
        assert_eq!(2, f.trees.len());
    }

    #[test]
    fn test_part1() {
        tracing_subscriber::fmt::init();
        assert_eq!(
            5,
            "#.#.#
.....
#.#.#
.....
#.#.#"
                .parse::<Forest>()
                .expect("Failed to parse")
                .find_squares()
        );
        assert_eq!(
            30,
            "#####
#####
#####
#####
#####"
                .parse::<Forest>()
                .expect("Failed to parse")
                .find_squares()
        );
    }
}
