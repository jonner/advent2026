use itertools::Itertools;
use std::collections::{HashMap, HashSet, hash_map::Entry};
use tracing::{debug, trace};

fn main() {
    tracing_subscriber::fmt::init();
    let program = std::fs::read_to_string(
        std::env::args()
            .nth(1)
            .expect("Please specify input file as an argument"),
    )
    .expect("Failed to read file");
    let dist = run_program(program.trim());
    println!("part 1: {dist}");

    let optimized = optimize_program(&program.trim());
    let dist = run_program(&optimized);
    println!("part 1: {dist} ({optimized})");
}

const WAYPOINTS: &str = "roygbv";

fn calculate_distances() -> HashMap<(Option<char>, char), usize> {
    let mut distances = HashMap::default();
    // generate the full set of possibilities
    let mut set: HashSet<(Option<char>, char)> = WAYPOINTS
        .chars()
        .flat_map(|x| WAYPOINTS.chars().map(move |y| (Some(x), y)))
        .collect();
    // also consider the starting distance
    for c in WAYPOINTS.chars() {
        set.insert((None, c));
    }
    for (from, to) in set {
        let mut i = WAYPOINTS.chars().cycle().enumerate();
        trace!(?from, "finding start");
        let dist1 = match from {
            Some(from) => {
                let (d, _) = i
                    .find(|(_, c)| c == &from)
                    .expect("Couldn't find starting waypoint");
                d
            }
            None => {
                _ = i.next();
                1
            }
        };
        trace!(?to, "finding end");
        let (dist2, _) = i
            .find(|(_, c)| c == &to)
            .expect("Couldn't find ending  waypoint");
        let distance = dist2 - dist1;
        trace!(distance);
        distances.insert((from, to), distance);
    }

    trace!(?distances);
    distances
}

fn run_program(program: &str) -> usize {
    let distances = calculate_distances();
    //first waypoint:
    let first_char = program.chars().next().unwrap();
    debug!(?first_char, "finding");
    let (first, _) = WAYPOINTS
        .chars()
        .cycle()
        .enumerate()
        .skip(1)
        .find(|(_, c)| c == &first_char)
        .expect("Couldn't find first waypoint");
    debug!(first);
    first
        + program
            .trim()
            .chars()
            .tuple_windows()
            .map(|pair: (char, char)| {
                let d = distances.get(&(Some(pair.0), pair.1)).unwrap();
                debug!(?pair, d);
                d
            })
            .sum::<usize>()
}

fn optimize_program(program: &str) -> String {
    let mut current_waypoint = None;
    let distances = calculate_distances();
    let mut all_waypoints = program.chars().counts();
    let mut out_program = String::with_capacity(program.len());
    while !all_waypoints.is_empty() {
        let farthest = all_waypoints
            .keys()
            .copied()
            .max_by(|&a, &b| {
                distances
                    .get(&(current_waypoint, a))
                    .unwrap()
                    .cmp(distances.get(&(current_waypoint, b)).unwrap())
            })
            .expect("Unable to find next max");
        current_waypoint = Some(farthest);
        out_program.push(farthest);
        if let Entry::Occupied(mut entry) = all_waypoints.entry(farthest) {
            if *entry.get() <= 1 {
                entry.remove();
            } else {
                *entry.get_mut() -= 1;
            }
        }
    }
    out_program
}

#[cfg(test)]
mod test {
    use crate::*;

    #[test]
    fn test_part1() {
        _ = tracing_subscriber::fmt::try_init();

        assert_eq!(16, run_program("obbvb"));
        assert_eq!(11, run_program("roygbv"));
        assert_eq!(30, run_program("vbgyor"));
        assert_eq!(35, run_program("vvvvvv"));
    }

    #[test]
    fn test_part2() {
        _ = tracing_subscriber::fmt::try_init();

        assert_eq!("rvvvbg", optimize_program("vrvbvg"));
    }
}
