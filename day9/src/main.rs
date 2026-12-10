use std::{
    collections::HashMap,
    fmt::{Debug, Display},
    str::FromStr,
};

use anyhow::anyhow;

fn main() {
    tracing_subscriber::fmt::init();
    let infile = std::env::args()
        .nth(1)
        .expect("Please provide input file as an argument");
    let contents = std::fs::read_to_string(infile).expect("Failed to read input file");
    let mut grid: Grid = contents.parse().expect("Failed to parse");
    grid.resolve_all_tiles().expect("Failed to resolve");
    let cost = grid.calculate_cost().expect("Failed to calculate cost");
    println!("Part 1: {cost}");
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Obstruction),
            '.' => Ok(Self::Damaged),
            '|' => Ok(Self::Vertical),
            '-' => Ok(Self::Horizontal),
            'F' => Ok(Self::DownRight),
            '7' => Ok(Self::DownLeft),
            'L' => Ok(Self::UpRight),
            'J' => Ok(Self::UpLeft),
            _ => Err(anyhow!("Invalid char")),
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Tile::Obstruction => '#',
                Tile::Damaged => '.',
                Tile::Vertical => '|',
                Tile::Horizontal => '-',
                Tile::DownRight => 'F',
                Tile::DownLeft => '7',
                Tile::UpRight => 'L',
                Tile::UpLeft => 'J',
            }
        )
    }
}

impl Tile {
    #[tracing::instrument(ret, level = "debug")]
    fn cost(&self) -> u32 {
        match self {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::DownRight => 5,
            Tile::DownLeft => 7,
            Tile::UpRight => 11,
            Tile::UpLeft => 13,
            _ => 0,
        }
    }

    fn from_directions(a: &Direction, b: &Direction) -> anyhow::Result<Self> {
        match (a, b) {
            (Direction::Left, Direction::Up) | (Direction::Up, Direction::Left) => Ok(Tile::UpLeft),
            (Direction::Right, Direction::Up) | (Direction::Up, Direction::Right) => {
                Ok(Tile::UpRight)
            }
            (Direction::Down, Direction::Up) | (Direction::Up, Direction::Down) => {
                Ok(Tile::Vertical)
            }
            (Direction::Right, Direction::Left) | (Direction::Left, Direction::Right) => {
                Ok(Tile::Horizontal)
            }
            (Direction::Down, Direction::Left) | (Direction::Left, Direction::Down) => {
                Ok(Tile::DownLeft)
            }
            (Direction::Down, Direction::Right) | (Direction::Right, Direction::Down) => {
                Ok(Tile::DownRight)
            }
            (Direction::Up, Direction::Up)
            | (Direction::Left, Direction::Left)
            | (Direction::Right, Direction::Right)
            | (Direction::Down, Direction::Down) => Err(anyhow!("Directions must be different")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Grid {
    width: usize,
    height: usize,
    data: Vec<Tile>,
}

impl Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let grid = self
            .data
            .chunks(self.width)
            .map(|chunk| chunk.iter().map(|t| t.to_string()).collect::<String>())
            .collect::<Vec<_>>();
        write!(f, "{}", grid.join("\n"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Connectivity {
    Unknown,
    Blocked,
    Connected,
}

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
enum Direction {
    Up,
    Left,
    Right,
    Down,
}

impl Direction {
    fn all() -> &'static [Self] {
        &[Self::Up, Self::Down, Self::Left, Self::Right]
    }
}

impl Grid {
    pub fn get(&self, row: usize, col: usize) -> Option<&Tile> {
        if row < self.height && col < self.width {
            Some(&self.data[row * self.width + col])
        } else {
            None
        }
    }

    pub fn set(&mut self, row: usize, col: usize, tile: Tile) -> anyhow::Result<()> {
        if row < self.height && col < self.width {
            self.data[row * self.width + col] = tile;
            return Ok(());
        }
        Err(anyhow!("invalid row or column"))
    }

    fn connections(&self, row: usize, col: usize) -> HashMap<Direction, Connectivity> {
        let mut connections = HashMap::default();
        let above = row.checked_sub(1).and_then(|row| self.get(row, col));
        connections.insert(
            Direction::Up,
            match above {
                Some(t) => match t {
                    Tile::UpRight | Tile::UpLeft | Tile::Horizontal | Tile::Obstruction => {
                        Connectivity::Blocked
                    }
                    Tile::DownRight | Tile::DownLeft | Tile::Vertical => Connectivity::Connected,
                    Tile::Damaged => Connectivity::Unknown,
                },
                None => Connectivity::Blocked,
            },
        );
        let below = self.get(row + 1, col);
        connections.insert(
            Direction::Down,
            match below {
                Some(t) => match t {
                    Tile::DownRight | Tile::DownLeft | Tile::Horizontal | Tile::Obstruction => {
                        Connectivity::Blocked
                    }
                    Tile::UpRight | Tile::UpLeft | Tile::Vertical => Connectivity::Connected,
                    Tile::Damaged => Connectivity::Unknown,
                },
                None => Connectivity::Blocked,
            },
        );
        let left = col.checked_sub(1).and_then(|col| self.get(row, col));
        connections.insert(
            Direction::Left,
            match left {
                Some(t) => match t {
                    Tile::DownLeft | Tile::Obstruction | Tile::UpLeft | Tile::Vertical => {
                        Connectivity::Blocked
                    }
                    Tile::DownRight | Tile::UpRight | Tile::Horizontal => Connectivity::Connected,
                    Tile::Damaged => Connectivity::Unknown,
                },
                None => Connectivity::Blocked,
            },
        );
        let right = self.get(row, col + 1);
        connections.insert(
            Direction::Right,
            match right {
                Some(t) => match t {
                    Tile::DownRight | Tile::Obstruction | Tile::UpRight | Tile::Vertical => {
                        Connectivity::Blocked
                    }
                    Tile::DownLeft | Tile::UpLeft | Tile::Horizontal => Connectivity::Connected,
                    Tile::Damaged => Connectivity::Unknown,
                },
                None => Connectivity::Blocked,
            },
        );
        connections
    }

    pub fn resolve_tile(&self, row: usize, col: usize) -> anyhow::Result<Tile> {
        let t = self
            .get(row, col)
            .ok_or_else(|| anyhow!("Invalid coordinates"))?;
        if t != &Tile::Damaged {
            return Err(anyhow!("Tile is already resolved"));
        }
        let connections = self.connections(row, col);

        let connected = connections
            .iter()
            .filter_map(|(&k, &v)| {
                if v == Connectivity::Connected {
                    Some(k)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        if connected.len() == 2 {
            return Tile::from_directions(&connected[0], &connected[1]);
        }
        let blocked = connections
            .iter()
            .filter_map(|(&k, &v)| {
                if v == Connectivity::Blocked {
                    Some(k)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        let others = Direction::all()
            .iter()
            .filter(|e| !blocked.contains(e))
            .collect::<Vec<_>>();
        if others.len() == 2 {
            return Tile::from_directions(others[0], others[1]);
        }
        Err(anyhow!("Can't determine tile"))
    }

    pub fn resolve_all_tiles(&mut self) -> anyhow::Result<()> {
        loop {
            let mut changed = false;
            for col in 0..self.width {
                for row in 0..self.height {
                    if let Ok(tile) = self.resolve_tile(row, col) {
                        changed = true;
                        self.set(row, col, tile)?;
                    }
                }
            }
            // if we changed at least one tile, we need to re-run until no more can be resolved
            if !changed {
                break;
            }
        }
        Ok(())
    }

    #[tracing::instrument(ret, level = "debug", skip(self))]
    pub fn calculate_cost(&self) -> anyhow::Result<u64> {
        let mut cost = 0;
        for row in 0..self.height {
            for col in 0..self.width {
                let tile = self
                    .get(row, col)
                    .ok_or_else(|| anyhow!("Failed to get tile"))?;
                let position_cost = 1 + u64::try_from(row)? + 1000_u64 * u64::try_from(col)?;
                tracing::debug!(row, col, ?tile, position_cost, tile_cost = tile.cost());
                cost += u64::from(tile.cost()) * position_cost
            }
        }
        Ok(cost)
    }
}

impl FromStr for Grid {
    type Err = anyhow::Error;

    #[tracing::instrument(ret, level = "debug")]
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let rows = input
            .lines()
            .next()
            .map(|line| line.chars().count())
            .unwrap_or_default();
        let cols = input.lines().count();
        let tiles = input
            .lines()
            .flat_map(|line| line.chars().map(Tile::try_from))
            .collect::<anyhow::Result<Vec<_>>>()?;
        Ok(Self {
            width: cols,
            height: rows,
            data: tiles,
        })
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT_SM: &str = "F-7
|#|
L-J
";
    const INPUT_MD: &str = "...#..
......
F...F.
L..7..
......
...#..
";

    const INPUT_MD_EXPECTED: &str = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
";

    const INPUT_LG: &str = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
";

    #[test]
    fn test_parsing() {
        _ = tracing_subscriber::fmt::try_init();
        let grid: Grid = INPUT_SM.parse().expect("Failed to parse");
        assert_eq!(grid.width, 3);
        assert_eq!(grid.height, 3);
        assert_eq!(grid.get(0, 0), Some(Tile::DownRight).as_ref());
        assert_eq!(grid.get(0, 1), Some(Tile::Horizontal).as_ref());
        assert_eq!(grid.get(0, 2), Some(Tile::DownLeft).as_ref());
        assert_eq!(grid.get(1, 0), Some(Tile::Vertical).as_ref());
        assert_eq!(grid.get(1, 1), Some(Tile::Obstruction).as_ref());
        assert_eq!(grid.get(1, 2), Some(Tile::Vertical).as_ref());
        assert_eq!(grid.get(2, 0), Some(Tile::UpRight).as_ref());
        assert_eq!(grid.get(2, 1), Some(Tile::Horizontal).as_ref());
        assert_eq!(grid.get(2, 2), Some(Tile::UpLeft).as_ref());
    }

    #[test]
    fn test_resolve() {
        _ = tracing_subscriber::fmt::try_init();
        let mut grid: Grid = INPUT_MD.parse().expect("Failed to parse");
        assert_eq!(
            grid.resolve_tile(0, 0).expect("Failed to resolve"),
            Tile::DownRight
        );
        grid.set(0, 0, Tile::DownRight).unwrap();
        assert_eq!(
            grid.resolve_tile(0, 2).expect("Failed to resolve"),
            Tile::DownLeft
        );
        grid.set(0, 2, Tile::DownLeft).unwrap();
        assert_eq!(
            grid.resolve_tile(0, 1).expect("Failed to resolve"),
            Tile::Horizontal
        );
        grid.set(0, 1, Tile::Horizontal).unwrap();
        dbg!(grid);
    }

    #[test]
    fn test_resolve_all() {
        _ = tracing_subscriber::fmt::try_init();
        let mut grid: Grid = INPUT_MD.parse().expect("Failed to parse");
        let expected_grid: Grid = INPUT_MD_EXPECTED.parse().expect("Failed to parse");
        grid.resolve_all_tiles().expect("Failed to resolve");
        assert_eq!(grid, expected_grid);
    }

    #[test]
    fn test_calculate_cost_sm() {
        _ = tracing_subscriber::fmt::try_init();
        let grid: Grid = INPUT_SM.parse().expect("Failed to parse");
        let cost = grid.calculate_cost().expect("Failed to calculate_const");
        assert_eq!(cost, 50104);
    }

    #[test]
    fn test_calculate_cost_md() {
        _ = tracing_subscriber::fmt::try_init();
        let grid: Grid = INPUT_MD_EXPECTED.parse().expect("Failed to parse");
        let cost = grid.calculate_cost().expect("Failed to calculate_const");
        assert_eq!(cost, 290521)
    }

    #[test]
    fn test_calculate_cost_lg() {
        _ = tracing_subscriber::fmt::try_init();
        let grid: Grid = INPUT_LG.parse().expect("Failed to parse");
        let cost = grid.calculate_cost().expect("Failed to calculate_const");
        assert_eq!(cost, 1853455)
    }
}
