advent_of_code::solution!(9);

use std::{fmt::Display, str::FromStr};

#[allow(unused_imports)]
use advent_of_code::{DOWN, Grid, GridExt, LEFT, Point, RIGHT, UP};
use image::{ImageBuffer, Rgb};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    F,
    Seven,
    L,
    J,
}

#[derive(Clone, Copy)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }

    fn offset(self) -> Point {
        match self {
            Dir::Up => UP,
            Dir::Down => DOWN,
            Dir::Left => LEFT,
            Dir::Right => RIGHT,
        }
    }
}

impl Tile {
    const TRACES: [Tile; 6] = [
        Tile::Vertical,
        Tile::Horizontal,
        Tile::F,
        Tile::Seven,
        Tile::L,
        Tile::J,
    ];

    fn connects(self, dir: Dir) -> bool {
        matches!(
            (self, dir),
            (Tile::Vertical, Dir::Up | Dir::Down)
                | (Tile::Horizontal, Dir::Left | Dir::Right)
                | (Tile::F, Dir::Down | Dir::Right)
                | (Tile::Seven, Dir::Down | Dir::Left)
                | (Tile::L, Dir::Up | Dir::Right)
                | (Tile::J, Dir::Up | Dir::Left)
        )
    }

    fn base_time(self) -> u64 {
        match self {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::F => 5,
            Tile::Seven => 7,
            Tile::L => 11,
            Tile::J => 13,
            _ => 0,
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Obstruction => write!(f, "#"),
            Self::Damaged => write!(f, "."),
            Self::Vertical => write!(f, "|"),
            Self::Horizontal => write!(f, "-"),
            Self::F => write!(f, "F"),
            Self::Seven => write!(f, "7"),
            Self::L => write!(f, "L"),
            Self::J => write!(f, "J"),
        }
    }
}
struct Day09 {
    grid: Grid<Tile>,
    // Possible shapes per cell. Empty = obstruction (no trace possible).
    candidates: Vec<Vec<Vec<Tile>>>,
}

#[derive(Debug, thiserror::Error)]
pub enum DayError {
    #[error("Invalid Character in input: {0}")]
    InvalidCharacter(char),
    #[error("Point is out of bounds: {0}")]
    OutOfBounds(Point),
}

impl FromStr for Day09 {
    type Err = DayError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let grid = input
            .lines()
            .map(|line| {
                line.chars()
                    .map(|ch| match ch {
                        '.' => Ok(Tile::Damaged),
                        '#' => Ok(Tile::Obstruction),
                        '|' => Ok(Tile::Vertical),
                        '-' => Ok(Tile::Horizontal),
                        'F' => Ok(Tile::F),
                        '7' => Ok(Tile::Seven),
                        'L' => Ok(Tile::L),
                        'J' => Ok(Tile::J),
                        _ => Err(DayError::InvalidCharacter(ch)),
                    })
                    .collect::<Result<Vec<Tile>, Self::Err>>()
            })
            .collect::<Result<Vec<Vec<Tile>>, Self::Err>>()?;

        let candidates = grid
            .iter()
            .map(|row| {
                row.iter()
                    .map(|tile| match tile {
                        Tile::Damaged => Tile::TRACES.to_vec(),
                        Tile::Obstruction => Vec::new(),
                        fixed => vec![*fixed],
                    })
                    .collect()
            })
            .collect();

        Ok(Day09 { grid, candidates })
    }
}

impl Day09 {
    fn cands_at(&self, p: Point) -> &[Tile] {
        if p.x < 0 || p.y < 0 {
            return &[];
        }
        self.candidates
            .get(p.y as usize)
            .and_then(|row| row.get(p.x as usize))
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    fn is_consistent(&self, p: Point, shape: Tile) -> bool {
        Dir::ALL.iter().all(|&d| {
            let neighbor = self.cands_at(p + d.offset());
            let back = d.opposite();
            if shape.connects(d) {
                neighbor.iter().any(|n| n.connects(back))
            } else {
                neighbor.is_empty() || neighbor.iter().any(|n| !n.connects(back))
            }
        })
    }

    fn deduce_traces(&mut self) {
        loop {
            let mut changed = false;

            for y in 0..self.candidates.len() {
                for x in 0..self.candidates[y].len() {
                    let before = self.candidates[y][x].len();
                    if before <= 1 {
                        continue;
                    }
                    let p = Point {
                        x: x as isize,
                        y: y as isize,
                    };
                    let filtered: Vec<Tile> = self.candidates[y][x]
                        .iter()
                        .copied()
                        .filter(|&shape| self.is_consistent(p, shape))
                        .collect();

                    if filtered.len() != before {
                        self.candidates[y][x] = filtered;
                        changed = true;
                    }
                }
            }

            if !changed {
                break;
            }
        }

        for (y, row) in self.candidates.iter().enumerate() {
            for (x, cands) in row.iter().enumerate() {
                if cands.len() == 1 {
                    self.grid[y][x] = cands[0];
                }
            }
        }
    }

    #[allow(dead_code)]
    fn to_image(&self) -> ImageBuffer<Rgb<u8>, Vec<u8>> {
        let width = self.grid[0].len() as u32;
        let height = self.grid.len() as u32;
        let mut img = ImageBuffer::new(width, height);

        for (i, row) in self.grid.iter().enumerate() {
            for (j, spot) in row.iter().enumerate() {
                let pixel = match spot {
                    Tile::Obstruction => Rgb([0, 0, 0]),
                    _ => Rgb([255, 255, 255]),
                };
                img.put_pixel(j as u32, i as u32, pixel);
            }
        }

        img
    }

    fn print_time(&self) -> u64 {
        let mut total = 0;
        for (y, row) in self.grid.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                let factor = 1 + y as u64 + 1000 * x as u64;
                total += tile.base_time() * factor;
            }
        }
        total
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut day = match Day09::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    day.deduce_traces();

    // day.grid.print_grid();
    // let img = day.to_image();
    // img.save("day09_part1.png").unwrap();

    Some(day.print_time())
}

pub fn part_two(input: &str) -> Option<u64> {
    let day = match Day09::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
