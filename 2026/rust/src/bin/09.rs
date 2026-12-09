advent_of_code::solution!(9);

use std::{fmt::Display, str::FromStr};

#[allow(unused_imports)]
use advent_of_code::GridExt;
use advent_of_code::{DIRECTIONS_CARDINAL, Direction, Grid, Point};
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

impl Tile {
    const TRACES: [Tile; 6] = [
        Tile::Vertical,
        Tile::Horizontal,
        Tile::F,
        Tile::Seven,
        Tile::L,
        Tile::J,
    ];

    fn get_directions(&self) -> Option<[Direction; 2]> {
        Some(match self {
            Tile::Vertical => [Direction::Up, Direction::Down],
            Tile::Horizontal => [Direction::Left, Direction::Right],
            Tile::J => [Direction::Left, Direction::Up],
            Tile::L => [Direction::Right, Direction::Up],
            Tile::F => [Direction::Right, Direction::Down],
            Tile::Seven => [Direction::Left, Direction::Down],
            _ => return None,
        })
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
            Self::Obstruction => write!(f, "█"),
            Self::Damaged => write!(f, "·"),
            Self::Vertical => write!(f, "│"),
            Self::Horizontal => write!(f, "─"),
            Self::F => write!(f, "┌"),
            Self::Seven => write!(f, "┐"),
            Self::L => write!(f, "└"),
            Self::J => write!(f, "┘"),
        }
    }
}
struct Day09 {
    grid: Grid<Tile>,
    neighbors: Grid<Vec<Point>>,
    non_obstructions: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("Invalid Character in input: {0}")]
    InvalidCharacter(char),
}

impl FromStr for Day09 {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut non_obstructions = 0;

        let grid = input
            .lines()
            .map(|line| {
                line.chars()
                    .map(|ch| match ch {
                        '#' => Ok(Tile::Obstruction),
                        '.' => {
                            non_obstructions += 1;
                            Ok(Tile::Damaged)
                        }
                        '|' => {
                            non_obstructions += 1;
                            Ok(Tile::Vertical)
                        }
                        '-' => {
                            non_obstructions += 1;
                            Ok(Tile::Horizontal)
                        }
                        'F' => {
                            non_obstructions += 1;
                            Ok(Tile::F)
                        }
                        '7' => {
                            non_obstructions += 1;
                            Ok(Tile::Seven)
                        }
                        'L' => {
                            non_obstructions += 1;
                            Ok(Tile::L)
                        }
                        'J' => {
                            non_obstructions += 1;
                            Ok(Tile::J)
                        }
                        _ => Err(ParseError::InvalidCharacter(ch)),
                    })
                    .collect::<Result<Vec<Tile>, Self::Err>>()
            })
            .collect::<Result<Vec<Vec<Tile>>, Self::Err>>()?;

        let neighbors = grid
            .iter()
            .enumerate()
            .map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .map(|(x, tile)| {
                        let point = Point::from((x, y));

                        if let Some(directions) = tile.get_directions() {
                            directions.iter().map(|d| point + *d).collect()
                        } else if *tile == Tile::Damaged {
                            DIRECTIONS_CARDINAL.iter().map(|d| point + *d).collect()
                        } else {
                            Vec::new()
                        }
                    })
                    .collect()
            })
            .collect();

        Ok(Day09 {
            grid,
            neighbors,
            non_obstructions,
        })
    }
}

fn get_tile(point: Point, neighbors: &[Point]) -> Option<Tile> {
    if neighbors.len() != 2 {
        return None;
    }

    Tile::TRACES.iter().copied().find(|tile| {
        let [d_1, d_2] = tile.get_directions().unwrap();
        neighbors.contains(&(point + d_1)) && neighbors.contains(&(point + d_2))
    })
}

fn hue_to_rgb(hue: f32) -> Rgb<u8> {
    let h = hue.rem_euclid(360.0) / 60.0;
    let x = 1.0 - (h % 2.0 - 1.0).abs();
    let (r, g, b) = match h as u32 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    Rgb([(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8])
}

impl Day09 {
    fn neighbors_picked(&self, point: Point) -> bool {
        self.neighbors
            .get_grid(&point)
            .is_some_and(|neighbors| neighbors.len() == 2)
    }

    fn connects(&self, start: Point, end: Point) -> bool {
        self.neighbors
            .get_grid(&end)
            .is_some_and(|neighbors| neighbors.contains(&start))
    }

    fn get_next_tile(&self, start: Point, next: Point) -> Option<(Point, usize)> {
        let mut previous = start;
        let mut current = next;
        let mut length = 2;

        while current != start && self.neighbors_picked(current) {
            let next = self
                .neighbors
                .get_grid(&current)?
                .iter()
                .find(|&possible_next| *possible_next != previous)?;
            (previous, current, length) = (current, *next, length + 1)
        }

        Some((current, length))
    }

    fn determine_neighbors(&self, point: Point, part_two: bool) -> Option<Vec<Point>> {
        let mut possible_neighbors: Vec<Point> = self
            .neighbors
            .get_grid(&point)?
            .iter()
            .copied()
            .filter(|neighbor| self.connects(point, *neighbor))
            .collect();

        let actual_neighbors: Vec<Point> = possible_neighbors
            .iter()
            .copied()
            .filter(|neighbor| self.neighbors_picked(*neighbor))
            .collect();

        if actual_neighbors.len() == 2 {
            return Some(actual_neighbors);
        }

        if part_two && actual_neighbors.len() == 1 {
            let actual_neighbor = actual_neighbors[0];
            let (end, length) = self.get_next_tile(point, actual_neighbor)?;
            if length < self.non_obstructions {
                possible_neighbors.retain(|neighbor| *neighbor != end);
            }
        }

        Some(possible_neighbors)
    }

    fn deduce_traces(&mut self, part_two: bool) {
        let mut points: Vec<Point> = self
            .grid
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter().enumerate().filter_map(move |(x, tile)| {
                    (*tile != Tile::Obstruction).then_some(Point::from((x, y)))
                })
            })
            .collect();
        let mut changed = true;

        while changed {
            changed = false;
            points.retain(|point| {
                self.neighbors
                    .get_grid(point)
                    .is_some_and(|neighbors| neighbors.len() > 2)
            });

            for &point in &points {
                if let Some(neighbors) = self.determine_neighbors(point, part_two)
                    && neighbors != *self.neighbors.get_grid(&point).unwrap()
                {
                    let _ = self.neighbors.set(&point, neighbors);
                    changed = true;
                }
            }
        }
    }

    #[allow(dead_code)]
    fn to_image(&self) -> ImageBuffer<Rgb<u8>, Vec<u8>> {
        let width = (self.grid[0].len() * 3) as u32;
        let height = (self.grid.len() * 3) as u32;
        let mut img = ImageBuffer::<Rgb<u8>, Vec<u8>>::new(width, height);

        let mut tile_to_pixel = |x: usize, y: usize, pixel: [[u8; 3]; 3]| {
            for (dy, row) in pixel.iter().enumerate() {
                let py = y * 3 + dy;
                // 0..300 degrees so the bottom doesn't wrap back around to red
                let line_color = hue_to_rgb(py as f32 / height as f32 * 300.0);

                for (dx, &value) in row.iter().enumerate() {
                    let color = match value {
                        1 => line_color,
                        2 => Rgb([0, 0, 0]),
                        _ => Rgb([100, 100, 100]),
                    };
                    img.put_pixel((x * 3 + dx) as u32, py as u32, color);
                }
            }
        };

        for (i, row) in self.grid.iter().enumerate() {
            for (j, spot) in row.iter().enumerate() {
                let pixel: [[u8; 3]; 3] = match spot {
                    Tile::Obstruction => [[2, 2, 2], [2, 2, 2], [2, 2, 2]],
                    Tile::F => [[0, 0, 0], [0, 1, 1], [0, 1, 0]],
                    Tile::L => [[0, 1, 0], [0, 1, 1], [0, 0, 0]],
                    Tile::J => [[0, 1, 0], [1, 1, 0], [0, 0, 0]],
                    Tile::Seven => [[0, 0, 0], [1, 1, 0], [0, 1, 0]],
                    Tile::Damaged => [[0, 0, 0], [0, 1, 0], [0, 0, 0]],
                    Tile::Vertical => [[0, 1, 0], [0, 1, 0], [0, 1, 0]],
                    Tile::Horizontal => [[0, 0, 0], [1, 1, 1], [0, 0, 0]],
                };
                tile_to_pixel(j, i, pixel);
            }
        }

        img
    }

    fn set_tiles(&mut self) {
        let points: Vec<Point> = self
            .grid
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter().enumerate().filter_map(move |(x, tile)| {
                    (*tile != Tile::Obstruction).then_some(Point::from((x, y)))
                })
            })
            .collect();

        for &point in &points {
            let neighbors = self.neighbors.get_grid(&point).unwrap();
            if let Some(tile) = get_tile(point, neighbors) {
                let _ = self.grid.set(&point, tile);
            }
        }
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

    // let img = day.to_image();
    // img.save("day09_before.png").unwrap();

    day.deduce_traces(false);

    day.set_tiles();

    // let img = day.to_image();
    // img.save("day09_part1.png").unwrap();
    // // day.grid.print_grid();

    Some(day.print_time())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut day = match Day09::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    day.deduce_traces(true);

    day.set_tiles();

    // // day.grid.print_grid();
    // let img = day.to_image();
    // img.save("day09_part2.png").unwrap();

    Some(day.print_time())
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
        assert_eq!(result, Some(2663193));
    }
}
