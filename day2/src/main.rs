use itertools::Itertools;
use std::collections::{HashMap, HashSet};

fn main() {
    tracing_subscriber::fmt::init();
    let waypoints = Waypoints;
    let program = std::fs::read_to_string(
        std::env::args()
            .nth(1)
            .expect("Please specify input file as an argument"),
    )
    .expect("Failed to read file");
    let dist = waypoints.run_program(&program);
    println!("part 1: {dist}");
}

const WAYPOINTS: &str = "roygbv";
struct Waypoints;

impl Waypoints {
    fn calculate_distances(&self) -> HashMap<(char, char), usize> {
        let mut distances = HashMap::default();
        // generate the full set of possibilities
        let set: HashSet<(char, char)> = WAYPOINTS
            .chars()
            .flat_map(|x| WAYPOINTS.chars().map(move |y| (x, y)))
            .collect();
        for (from, to) in set {
            let mut i = WAYPOINTS.chars().cycle().enumerate();
            tracing::debug!(?from, "finding start");
            let (dist1, _) = i
                .find(|(_, c)| c == &from)
                .expect("Couldn't find starting waypoint");
            tracing::debug!(?to, "finding end");
            let (dist2, _) = i
                .find(|(_, c)| c == &to)
                .expect("Couldn't find ending  waypoint");
            let distance = dist2 - dist1;
            tracing::debug!(distance);
            distances.insert((from, to), distance);
        }

        tracing::debug!(?distances);
        distances
    }

    fn run_program(&self, program: &str) -> usize {
        let distances = self.calculate_distances();
        //first waypoint:
        let first_char = program.chars().next().unwrap();
        tracing::debug!(?first_char, "finding");
        let (first, _) = WAYPOINTS
            .chars()
            .cycle()
            .enumerate()
            .skip(1)
            .find(|(_, c)| c == &first_char)
            .expect("Couldn't find first waypoint");
        tracing::debug!(first);
        first
            + program
                .trim()
                .chars()
                .tuple_windows()
                .map(|pair: (char, char)| {
                    let d = distances.get(&pair).unwrap();
                    tracing::debug!(?pair, d);
                    d
                })
                .sum::<usize>()
    }
}

#[cfg(test)]
mod test {
    use crate::Waypoints;

    #[test]
    fn test_part1() {
        tracing_subscriber::fmt::init();
        let waypoints = Waypoints;

        assert_eq!(16, waypoints.run_program("obbvb"));
        assert_eq!(11, waypoints.run_program("roygbv"));
        assert_eq!(30, waypoints.run_program("vbgyor"));
        assert_eq!(35, waypoints.run_program("vvvvvv"));
    }
}
