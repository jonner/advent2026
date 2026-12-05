use std::{collections::HashSet, str::FromStr};

use anyhow::anyhow;
use tracing::trace;

fn main() {
    tracing_subscriber::fmt::init();
    let infile = std::env::args()
        .nth(1)
        .expect("Please pass input file name as first argument");
    let txt = std::fs::read_to_string(infile).expect("Failed to read file");
    let total_dist: usize = txt
        .lines()
        .map(|line| {
            line.trim()
                .parse::<Barcode>()
                .expect("Failed to parse barcode")
                .find_min_instructions()
        })
        .sum();
    println!("Part 1: {total_dist}");
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ColorCode {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BarcodePosition {
    Color(ColorCode),
    Any,
}

impl TryFrom<char> for ColorCode {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(ColorCode::Red),
            'o' => Ok(ColorCode::Orange),
            'y' => Ok(ColorCode::Yellow),
            'g' => Ok(ColorCode::Green),
            'b' => Ok(ColorCode::Blue),
            'v' => Ok(ColorCode::Violet),
            c => Err(anyhow!("Invalid color '{c}'")),
        }
    }
}

impl TryFrom<char> for BarcodePosition {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '?' => Ok(BarcodePosition::Any),
            c => ColorCode::try_from(c).map(BarcodePosition::Color),
        }
    }
}

#[derive(Debug, Clone)]
struct Barcode(Vec<BarcodePosition>);

impl FromStr for Barcode {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.chars()
            .map(|c| c.try_into())
            .collect::<Result<Vec<_>, Self::Err>>()
            .map(Barcode)
    }
}

impl Barcode {
    // find the min span that includes all non-wildcard colors
    #[tracing::instrument(ret, level = "debug")]
    fn find_min_instructions(&self) -> usize {
        let all_colors = self
            .0
            .iter()
            .filter_map(|elt| match elt {
                BarcodePosition::Any => None,
                BarcodePosition::Color(c) => Some(c),
            })
            .collect::<HashSet<_>>();
        trace!(?all_colors);
        if all_colors.is_empty() {
            return 1;
        }
        // FIXME: this algorithm works for the test data but doesn't work
        // generically because it only finds the min span that contains all
        // different colors, but if there are other colors outside of that min
        // span, they could interrupt the minimal pattern, which results in
        // under-estimation of the minimum
        //
        // In addition, with pattern with different colors separated by
        // wildcards between them like 'r????b??', this over-estimates the
        // minimum because while the minimum distance between the 'r' and 'b'
        // is 3, the wildcards between the colors could be a shorter repeating
        // pattern that still satisfies this string (e.g. 'rbrbrbrb' == 2)
        let mut distances = Vec::default();
        for starting_offset in 0..self.0.len() {
            let shifted_barcode = self
                .0
                .iter()
                .cycle()
                .skip(starting_offset)
                .take(self.0.len())
                .enumerate();
            trace!(?shifted_barcode);
            let mut seen = HashSet::default();
            // if the first position is a wildcard, it's never going to be the
            // shortest distance, so don't bother checking this span
            let mut peekable = shifted_barcode.peekable();
            let (_, first_pos) = peekable.peek().expect(
                "shifted barcode should always have at least one element since we're cycling",
            );
            if first_pos == &&BarcodePosition::Any {
                trace!("skipping span starting with a wildcard");
                continue;
            }
            for (distance, pos) in peekable {
                match pos {
                    BarcodePosition::Any => continue,
                    BarcodePosition::Color(c) => {
                        trace!(?c, "found a color");
                        seen.insert(c);
                        if seen == all_colors {
                            trace!(distance, "found all colors");
                            // add one to include the starting position
                            distances.push(distance + 1);
                        }
                    }
                }
            }
        }
        distances
            .into_iter()
            .min()
            .expect("No minimum distances found")
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parse() {
        _ = tracing_subscriber::fmt::try_init();
        let b: Barcode = "rgbrgbrgbr".parse().expect("Failed to parse");
        assert_eq!(b.0.len(), 10);
        assert_eq!(b.0[0], BarcodePosition::Color(ColorCode::Red));
        assert_eq!(b.0[1], BarcodePosition::Color(ColorCode::Green));
        assert_eq!(b.0[2], BarcodePosition::Color(ColorCode::Blue));
        assert_eq!(b.0[3], BarcodePosition::Color(ColorCode::Red));
        assert_eq!(b.0[4], BarcodePosition::Color(ColorCode::Green));
        assert_eq!(b.0[5], BarcodePosition::Color(ColorCode::Blue));
        assert_eq!(b.0[6], BarcodePosition::Color(ColorCode::Red));
        assert_eq!(b.0[7], BarcodePosition::Color(ColorCode::Green));
        assert_eq!(b.0[8], BarcodePosition::Color(ColorCode::Blue));
        assert_eq!(b.0[9], BarcodePosition::Color(ColorCode::Red));

        let b: Barcode = "??bg?v??".parse().expect("Failed to parse");
        assert_eq!(b.0.len(), 8);
        assert_eq!(b.0[0], BarcodePosition::Any);
        assert_eq!(b.0[1], BarcodePosition::Any);
        assert_eq!(b.0[2], BarcodePosition::Color(ColorCode::Blue));
        assert_eq!(b.0[3], BarcodePosition::Color(ColorCode::Green));
        assert_eq!(b.0[4], BarcodePosition::Any);
        assert_eq!(b.0[5], BarcodePosition::Color(ColorCode::Violet));
        assert_eq!(b.0[6], BarcodePosition::Any);
        assert_eq!(b.0[7], BarcodePosition::Any);
    }

    #[test]
    fn test_part1() {
        _ = tracing_subscriber::fmt::try_init();
        let b: Barcode = "o??v???y".parse().expect("parsing failure");
        let min_ins = b.find_min_instructions();
        assert_eq!(min_ins, 5);
        let b: Barcode = "??bg?v??".parse().expect("parsing failure");
        let min_ins = b.find_min_instructions();
        assert_eq!(min_ins, 4);
        let b: Barcode = "??b?????".parse().expect("parsing failure");
        let min_ins = b.find_min_instructions();
        assert_eq!(min_ins, 1);
        let b: Barcode = "???".parse().expect("parsing failure");
        let min_ins = b.find_min_instructions();
        assert_eq!(min_ins, 1);
    }
}
