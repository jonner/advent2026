use std::{collections::HashMap, ops::Add, str::FromStr};

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alphanumeric1, char, i32},
    sequence::separated_pair,
};

fn main() {
    tracing_subscriber::fmt::init();
    let infile = std::env::args()
        .nth(1)
        .expect("Please provide a filename as an argument");
    let contents = std::fs::read_to_string(infile).expect("Failed to read file");
    let map = build_map(&contents).expect("Failed to build map");
    let pt = resolve_location(&map, "SHOVEL").expect("Failed to resolve location");
    println!("Part 1: {},{}", pt.x, pt.y)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Location {
    id: String,
    spec: LocationSpec,
}

impl FromStr for Location {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (_, loc) = parse_location(s).map_err(|e| e.to_owned())?;
        Ok(loc)
    }
}

fn parse_location(input: &str) -> IResult<&str, Location> {
    alt((
        separated_pair(alphanumeric1, tag(" is at "), parse_point).map(|(id, pt)| Location {
            id: id.to_string(),
            spec: LocationSpec::Exact { pt },
        }),
        separated_pair(
            alphanumeric1,
            tag(" is between "),
            separated_pair(alphanumeric1, tag(" and "), alphanumeric1),
        )
        .map(|(id, (a, b)): (&str, (&str, &str))| Location {
            id: id.to_string(),
            spec: LocationSpec::Between {
                a: a.to_string(),
                b: b.to_string(),
            },
        }),
        separated_pair(
            alphanumeric1,
            tag(" is "),
            separated_pair(parse_point, tag(" from "), alphanumeric1),
        )
        .map(|(id, (pt, other_id))| Location {
            id: id.to_string(),
            spec: LocationSpec::Relative {
                other_id: other_id.to_string(),
                pt,
            },
        }),
    ))
    .parse(input)
}

fn build_map(input: &str) -> anyhow::Result<HashMap<String, LocationSpec>> {
    input
        .lines()
        .map(|line| line.parse::<Location>().map(|loc| (loc.id, loc.spec)))
        .collect::<Result<HashMap<_, _>, _>>()
}

#[tracing::instrument(ret, skip(map), level = "debug")]
fn resolve_location(map: &HashMap<String, LocationSpec>, loc: &str) -> anyhow::Result<Point> {
    match map
        .get(loc)
        .ok_or_else(|| anyhow::anyhow!("Couldn't find {loc}"))?
    {
        LocationSpec::Exact { pt } => Ok(pt.clone()),
        LocationSpec::Relative { other_id, pt } => {
            let origin = resolve_location(map, other_id)?;
            Ok(origin + pt)
        }
        LocationSpec::Between { a, b } => {
            let a = resolve_location(map, a)?;
            let b = resolve_location(map, b)?;
            Ok(Point {
                x: (a.x + b.x) / 2,
                y: (a.y + b.y) / 2,
            })
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Point {
    x: i32,
    y: i32,
}

impl Add<&Self> for Point {
    type Output = Self;

    fn add(self, rhs: &Self) -> Self::Output {
        Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}
impl Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        self + &rhs
    }
}

fn parse_point(input: &str) -> IResult<&str, Point> {
    separated_pair(i32, char(','), i32)
        .map(|(x, y)| Point { x, y })
        .parse(input)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum LocationSpec {
    Exact { pt: Point },
    Relative { other_id: String, pt: Point },
    Between { a: String, b: String },
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn test_parsing() {
        let locations: Vec<Location> = INPUT
            .lines()
            .map(|line| line.parse())
            .collect::<Result<Vec<_>, _>>()
            .expect("Failed to parse");
        assert_eq!(locations.len(), 8);
        assert_eq!(
            locations[0],
            Location {
                id: "A".to_string(),
                spec: LocationSpec::Exact {
                    pt: Point { x: 10606, y: 13707 }
                }
            }
        );
        assert_eq!(
            locations[1],
            Location {
                id: "B".to_string(),
                spec: LocationSpec::Relative {
                    other_id: "A".to_string(),
                    pt: Point { x: 17, y: -161 }
                }
            }
        );
        assert_eq!(
            locations[2],
            Location {
                id: "C".to_string(),
                spec: LocationSpec::Relative {
                    other_id: "D".to_string(),
                    pt: Point { x: -91, y: 60 }
                }
            }
        );
        assert_eq!(
            locations[3],
            Location {
                id: "E".to_string(),
                spec: LocationSpec::Exact {
                    pt: Point { x: 10379, y: 13888 }
                }
            }
        );
        assert_eq!(
            locations[4],
            Location {
                id: "G".to_string(),
                spec: LocationSpec::Relative {
                    other_id: "H".to_string(),
                    pt: Point { x: 0, y: 0 }
                }
            }
        );
        assert_eq!(
            locations[5],
            Location {
                id: "SHOVEL".to_string(),
                spec: LocationSpec::Between {
                    a: "F".to_string(),
                    b: "C".to_string()
                }
            }
        );
        assert_eq!(
            locations[6],
            Location {
                id: "F".to_string(),
                spec: LocationSpec::Exact {
                    pt: Point { x: 9960, y: 13817 }
                }
            }
        );
        assert_eq!(
            locations[7],
            Location {
                id: "D".to_string(),
                spec: LocationSpec::Between {
                    a: "E".to_string(),
                    b: "B".to_string(),
                }
            }
        );
    }

    #[test]
    fn test_part1() {
        let map = build_map(INPUT).expect("Failed to build a map");
        let pt = resolve_location(&map, "SHOVEL").expect("Failed to resolve location");
        assert_eq!(pt, Point { x: 10185, y: 13797 })
    }

    #[test]
    fn test_part2() {
        todo!();
    }
}
