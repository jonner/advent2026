use std::{collections::HashMap, str::FromStr};

use anyhow::anyhow;
use petgraph::{
    algo::astar,
    graph::{NodeIndex, UnGraph},
};

fn main() {
    tracing_subscriber::fmt::init();
    let infile = std::env::args()
        .nth(1)
        .expect("Please pass input file as an argument");
    let contents = std::fs::read_to_string(infile).expect("Failed to read file");
    let region_strs = contents.split("\n\n").collect::<Vec<_>>();
    let mut totals: Vec<u32> = Vec::with_capacity(region_strs.len());
    for region_str in region_strs {
        let region: Map = region_str.parse().expect("Failed to parse");
        let mut total = 0;
        let robots = region.get_locations(Tile::Robot);
        let shelters = region.get_locations(Tile::Shelter);
        for robot in robots {
            total += region
                .shortest_path_any(robot, &shelters)
                .expect("Failed to get shortest path");
        }
        totals.push(total);
    }

    println!(
        "Part 1: {}",
        totals.into_iter().map(u64::from).product::<u64>()
    );
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Point {
    x: usize,
    y: usize,
}

impl Point {
    fn right(&self) -> Self {
        Point {
            x: self.x + 1,
            y: self.y,
        }
    }
    fn down(&self) -> Self {
        Point {
            x: self.x,
            y: self.y + 1,
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '#' => Ok(Tile::Crystal),
            '.' => Ok(Tile::Path),
            '@' => Ok(Tile::Robot),
            'S' => Ok(Tile::Shelter),
            _ => Err(anyhow!("Invalid Tile input")),
        }
    }
}

#[derive(Debug, Clone)]
struct Map {
    data: Vec<Tile>,
    width: usize,
    height: usize,
    graph: UnGraph<Point, u32>,
    nodes: HashMap<Point, NodeIndex>,
}

fn point_from_index(width: usize, height: usize, idx: usize) -> Option<Point> {
    if idx > width * height {
        None
    } else {
        Some(Point {
            x: (idx % width).try_into().unwrap(),
            y: (idx / width).try_into().unwrap(),
        })
    }
}

impl Map {
    fn new(data: Vec<Tile>, width: usize, height: usize) -> Self {
        // build the graph:
        let mut graph = UnGraph::<Point, u32>::new_undirected();
        let mut nodes: HashMap<Point, NodeIndex> = HashMap::new();
        for (i, tile) in data.iter().enumerate() {
            if tile != &Tile::Crystal {
                let point = point_from_index(width, height, i).unwrap();
                let idx = graph.add_node(point.clone());
                nodes.insert(point, idx);
            }
        }
        for (point, &idx) in &nodes {
            // Check right and down neighbors (undirected edges cover left and up)
            for npoint in [point.right(), point.down()] {
                if let Some(&neighbor_idx) = nodes.get(&npoint) {
                    graph.add_edge(idx, neighbor_idx, 1);
                }
            }
        }
        Self {
            data,
            width,
            height,
            graph,
            nodes,
        }
    }

    pub fn get(&self, point: &Point) -> Option<&Tile> {
        if point.x >= self.width || point.y >= self.height {
            None
        } else {
            let idx = point.x + point.y * self.width;
            self.data.get(idx)
        }
    }

    fn point_from_index(&self, idx: usize) -> Option<Point> {
        point_from_index(self.width, self.height, idx)
    }

    fn get_locations(&self, tile: Tile) -> Vec<Point> {
        self.data
            .iter()
            .enumerate()
            .filter_map(|(idx, &t)| (t == tile).then_some(self.point_from_index(idx)).flatten())
            .collect()
    }

    #[tracing::instrument(ret, skip(self), level = "debug")]
    fn shortest_path(&self, robot: &Point, shelter: &Point) -> anyhow::Result<u32> {
        let start = self
            .nodes
            .get(robot)
            .ok_or_else(|| anyhow!("Failed to get start point"))?;
        let end = self
            .nodes
            .get(shelter)
            .ok_or_else(|| anyhow!("Failed to get end point"))?;
        let (path_cost, path) = astar(
            &self.graph,
            *start,
            |finish| finish == *end,
            |e| *e.weight(),
            |node| {
                let pt = &self.graph[node];
                (pt.x.abs_diff(shelter.x) + pt.y.abs_diff(shelter.y)) as u32
            },
        )
        .ok_or_else(|| anyhow!("Unable to find a path"))?;
        tracing::debug!(path_cost, ?path);
        Ok(path_cost)
    }

    #[tracing::instrument(ret, skip(self), level = "debug")]
    fn shortest_path_any(&self, robot: Point, shelters: &[Point]) -> anyhow::Result<u32> {
        shelters
            .iter()
            .filter_map(|shelter| self.shortest_path(&robot, shelter).ok())
            .min()
            .ok_or_else(|| anyhow!("Couldn't calculate minimum"))
    }
}

impl FromStr for Map {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let width = s
            .lines()
            .next()
            .ok_or_else(|| anyhow!("No data"))?
            .trim()
            .chars()
            .count();
        let height = s.lines().count();
        let data = s
            .lines()
            .flat_map(|line| line.trim().chars().map(|c| c.try_into()))
            .collect::<Result<Vec<_>, _>>()?;
        if data.len() != width * height {
            return Err(anyhow!("Invalid data: not all lines are the same length"));
        }
        Ok(Self::new(data, width, height))
    }
}
#[cfg(test)]
mod test {
    use super::*;

    const REGION: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
";

    const REGION_2: &str = "#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";

    const REGION_3: &str = "#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn test_parsing() {
        _ = tracing_subscriber::fmt::try_init();
        let region1: Map = REGION.parse().expect("Failed to parse");
        assert_eq!(region1.width, 19);
        assert_eq!(region1.height, 7);

        let robots = region1.get_locations(Tile::Robot);
        assert_eq!(robots.len(), 3);
        assert!(robots.contains(&Point { x: 1, y: 1 }));
        assert!(robots.contains(&Point { x: 7, y: 1 }));
        assert!(robots.contains(&Point { x: 13, y: 1 }));

        let shelters = region1.get_locations(Tile::Shelter);
        assert!(shelters.contains(&Point { x: 5, y: 5 }));
        assert!(shelters.contains(&Point { x: 11, y: 5 }));
        assert!(shelters.contains(&Point { x: 17, y: 5 }));
    }

    #[test]
    fn test_paths_region1() {
        _ = tracing_subscriber::fmt::try_init();
        let region: Map = REGION.parse().expect("Failed to parse");
        let shelters = region.get_locations(Tile::Shelter);
        let left_min = region
            .shortest_path_any(Point { x: 1, y: 1 }, &shelters)
            .expect("Failed to find shortest path");
        assert_eq!(left_min, 8);
        let middle_min = region
            .shortest_path_any(Point { x: 7, y: 1 }, &shelters)
            .expect("Failed to find shortest path");
        assert_eq!(middle_min, 8);
        let right_min = region
            .shortest_path_any(Point { x: 13, y: 1 }, &shelters)
            .expect("Failed to find shortest path");
        assert_eq!(right_min, 12);
    }

    #[test]
    fn test_paths_region2() {
        _ = tracing_subscriber::fmt::try_init();
        let region: Map = REGION_2.parse().expect("Failed to parse");
        let robots = region.get_locations(Tile::Robot);
        let shelters = region.get_locations(Tile::Shelter);
        let mut total = 0;
        for robot in robots {
            total += region
                .shortest_path_any(robot, &shelters)
                .expect("Failed to get shortest path");
        }
        assert_eq!(total, 36)
    }

    #[test]
    fn test_paths_region3() {
        _ = tracing_subscriber::fmt::try_init();
        let region: Map = REGION_3.parse().expect("Failed to parse");
        let robots = region.get_locations(Tile::Robot);
        let shelters = region.get_locations(Tile::Shelter);
        let mut total = 0;
        for robot in robots {
            total += region
                .shortest_path_any(robot, &shelters)
                .expect("Failed to get shortest path");
        }
        assert_eq!(total, 48)
    }
}
