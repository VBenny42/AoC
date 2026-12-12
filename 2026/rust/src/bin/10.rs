advent_of_code::solution!(10);

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque, hash_map::Entry},
    fmt::Display,
    str::FromStr,
};

use advent_of_code::{DIRECTIONS_CARDINAL, Grid, GridExt, Point};
use image::Rgb;

#[derive(Debug, Eq, PartialEq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Path => write!(f, "."),
            Self::Crystal => write!(f, "#"),
            Self::Robot => write!(f, "@"),
            Self::Shelter => write!(f, "S"),
        }
    }
}

#[derive(Debug)]
struct Day10 {
    regions: Vec<Grid<Tile>>,
    robots: Vec<Vec<Point>>,
    shelters: Vec<Vec<Point>>,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("Invalid Character in input: {0}")]
    InvalidCharacter(char),
}

impl FromStr for Day10 {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let region_lines: Vec<Vec<&str>> = input
            .split("\n\n")
            .map(|region| region.lines().collect())
            .collect();

        let mut regions = Vec::with_capacity(region_lines.len());
        let mut robots = Vec::with_capacity(region_lines.len());
        let mut shelters = Vec::with_capacity(region_lines.len());

        for region in region_lines {
            let mut region_robots = Vec::new();
            let mut region_shelters = Vec::new();

            let grid = region
                .iter()
                .enumerate()
                .map(|(y, line)| {
                    line.chars()
                        .enumerate()
                        .map(|(x, ch)| match ch {
                            '.' => Ok(Tile::Path),
                            '#' => Ok(Tile::Crystal),
                            '@' => {
                                region_robots.push(Point::from((x, y)));
                                Ok(Tile::Robot)
                            }
                            'S' => {
                                region_shelters.push(Point::from((x, y)));
                                Ok(Tile::Shelter)
                            }
                            _ => Err(ParseError::InvalidCharacter(ch)),
                        })
                        .collect::<Result<Vec<Tile>, Self::Err>>()
                })
                .collect::<Result<Vec<Vec<Tile>>, Self::Err>>()?;

            regions.push(grid);
            robots.push(region_robots);
            shelters.push(region_shelters);
        }

        Ok(Day10 {
            regions,
            robots,
            shelters,
        })
    }
}

impl Day10 {
    fn bfs(&self, region_index: usize, start: Point) -> HashMap<Point, usize> {
        let mut dist = HashMap::new();
        let mut queue = VecDeque::new();
        dist.insert(start, 0);
        queue.push_back(start);

        while let Some(cur) = queue.pop_front() {
            let d = dist[&cur];
            for neighbor in self.regions[region_index].get_cardinal_neighbors(&cur) {
                if *neighbor.0 != Tile::Crystal
                    && let Entry::Vacant(e) = dist.entry(neighbor.1)
                {
                    e.insert(d + 1);
                    queue.push_back(neighbor.1);
                }
            }
        }

        dist
    }

    fn broadcast(&self, region_index: usize) -> Option<usize> {
        let mut state = self.robots[region_index].clone();
        let n = state.len();

        let h = self.regions[region_index].len();
        let w = self.regions[region_index][0].len();
        let bits = usize::BITS - (w * h - 1).leading_zeros();
        assert!(n as u32 * bits <= 128, "too many robots to pack");
        let mask: u128 = (1u128 << bits) - 1;

        let encode = |s: &[Point]| -> u128 {
            s.iter().fold(0u128, |acc, p| {
                (acc << bits) | (p.y as usize * w + p.x as usize) as u128
            })
        };
        let decode = |key: u128, out: &mut [Point]| {
            for (i, slot) in out.iter_mut().enumerate() {
                let idx = ((key >> (bits * (n - 1 - i) as u32)) & mask) as usize;
                *slot = Point {
                    x: (idx % w) as isize,
                    y: (idx / w) as isize,
                };
            }
        };

        let wall: Vec<Vec<bool>> = self.regions[region_index]
            .iter()
            .map(|row| row.iter().map(|tile| *tile == Tile::Crystal).collect())
            .collect();

        let shelters = &self.shelters[region_index];
        let is_goal = |state: &[Point]| state.iter().all(|robot| shelters.contains(robot));

        let mut shelter_dist: Vec<Vec<usize>> =
            vec![
                vec![usize::MAX; self.regions[region_index][0].len()];
                self.regions[region_index].len()
            ];

        for shelter in shelters {
            for (point, d) in self.bfs(region_index, *shelter) {
                let best = shelter_dist.get_mut_grid(&point)?;
                *best = (*best).min(d);
            }
        }

        let heuristic = |state: &[Point]| {
            state
                .iter()
                .map(|p| shelter_dist.get_grid(p).copied().unwrap_or(usize::MAX / 2))
                .max()
                .unwrap_or(0)
        };

        if is_goal(&state) {
            return Some(0);
        }

        let mut targets: Vec<Option<Point>> = vec![None; n];
        let mut blocked: Vec<bool> = vec![false; n];
        let mut next: Vec<Point> = state.clone();

        let mut best: HashMap<u128, usize> = HashMap::new();
        let mut heap = BinaryHeap::new();

        let start_key = encode(&state);

        best.insert(start_key, 0);
        heap.push(Reverse((heuristic(&state), 0usize, start_key)));

        while let Some(Reverse((_, steps, key))) = heap.pop() {
            // Skip stale heap entries.
            if best.get(&key).is_some_and(|&b| b < steps) {
                continue;
            }

            decode(key, &mut state);

            if is_goal(&state) {
                return Some(steps);
            }

            for direction in DIRECTIONS_CARDINAL {
                for (i, robot) in state.iter().enumerate() {
                    let new_position = *robot + direction;
                    let free = wall.get_grid(&new_position).is_some_and(|w| !*w);
                    targets[i] = free.then_some(new_position);
                    blocked[i] = !free;
                }

                loop {
                    let mut changed = false;

                    for i in 0..n {
                        if blocked[i] {
                            continue;
                        }
                        let target = targets[i].unwrap();
                        if let Some(j) = state.iter().position(|&p| p == target)
                            && blocked[j]
                        {
                            blocked[i] = true;
                            changed = true;
                        }
                    }

                    if !changed {
                        break;
                    }
                }

                for i in 0..n {
                    next[i] = if blocked[i] {
                        state[i]
                    } else {
                        targets[i].unwrap()
                    };
                }

                let next_key = encode(&next);

                let new_steps = steps + 1;
                if best.get(&next_key).is_none_or(|&b| new_steps < b) {
                    best.insert(next_key, new_steps);
                    heap.push(Reverse((new_steps + heuristic(&next), new_steps, next_key)));
                }
            }
        }

        None
    }

    #[allow(dead_code)]
    fn to_images(&self, path: &str) {
        let black = Rgb([0, 0, 0]);
        let white = Rgb([255, 255, 255]);
        let blue = Rgb([0, 0, 255]);
        let red = Rgb([255, 0, 0]);

        let mapper = |tile: &Tile| match tile {
            Tile::Crystal => [[black; 3]; 3],
            Tile::Robot => [[blue; 3]; 3],
            Tile::Shelter => [[red; 3]; 3],
            Tile::Path => [[white; 3], [white, black, white], [white; 3]],
        };

        for (i, region) in self.regions.iter().enumerate() {
            let img = region.to_image_multi(mapper);
            img.save(format!("{path}_{i}.png")).unwrap();
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let day = match Day10::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    let mut product = 1;

    // day.to_images("day10");

    for i in 0..day.regions.len() {
        let mut sum = 0;

        for robot in &day.robots[i] {
            let bfs = day.bfs(i, *robot);
            sum += day.shelters[i]
                .iter()
                .find_map(|shelter| bfs.get(shelter))
                .unwrap();
        }

        product *= sum as u64
    }

    Some(product)
}

pub fn part_two(input: &str) -> Option<u64> {
    let day = match Day10::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    let mut product = 1;

    for i in 0..day.regions.len() {
        product *= day.broadcast(i)? as u64;
    }

    Some(product)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11424));
    }
}
