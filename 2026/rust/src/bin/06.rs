advent_of_code::solution!(6);

use std::{
    collections::{HashMap, HashSet, VecDeque, hash_map::Entry},
    str::FromStr,
};

#[derive(Debug)]
struct Day06 {
    lights: HashMap<u32, HashSet<u32>>,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("Number parsing error: {0}")]
    NumberParseError(#[from] std::num::ParseIntError),
    #[error("No dash found in input line")]
    NoDashFound,
}

impl FromStr for Day06 {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut lights: HashMap<u32, HashSet<u32>> = HashMap::new();

        for line in input.lines() {
            let parts = line.split_once("-").ok_or(ParseError::NoDashFound)?;

            let id = parts.0.trim().parse::<u32>()?;
            let connected_ids = parts
                .1
                .trim()
                .split(',')
                .map(|s| s.trim().parse::<u32>())
                .collect::<Result<HashSet<u32>, _>>()?;

            // For each connected id, add the id to the lights map (to ensure bidirectional connection)
            for connected_id in &connected_ids {
                lights.entry(*connected_id).or_default().insert(id);
            }

            // For each id, add the connected ids to the lights map
            lights.entry(id).or_default().extend(connected_ids);
        }

        Ok(Day06 { lights })
    }
}

impl Day06 {
    pub fn peel_square(&mut self) -> u32 {
        while self.lights.len() > 1 {
            // Corners (degree 2) and edges (degree 3) are the outer layer
            let outer: Vec<u32> = self
                .lights
                .iter()
                .filter(|(_, connected)| connected.len() < 4)
                .map(|(id, _)| *id)
                .collect();

            for id in &outer {
                if let Some(neighbors) = self.lights.remove(id) {
                    for n in neighbors {
                        if let Some(set) = self.lights.get_mut(&n) {
                            set.remove(id);
                        }
                    }
                }
            }
        }

        *self.lights.keys().next().unwrap()
    }

    fn bfs(&self, start: u32) -> HashMap<u32, i32> {
        let mut dist = HashMap::new();
        let mut queue = VecDeque::new();
        dist.insert(start, 0);
        queue.push_back(start);

        while let Some(cur) = queue.pop_front() {
            let d = dist[&cur];
            for &next in &self.lights[&cur] {
                // Rust LSP always teaching me :)
                if let Entry::Vacant(e) = dist.entry(next) {
                    e.insert(d + 1);
                    queue.push_back(next);
                }
            }
        }

        dist
    }

    pub fn locate(&self, target: u32) -> (u64, u64) {
        let n = (self.lights.len() as f64).sqrt() as i32;

        let corners: Vec<u32> = self
            .lights
            .iter()
            .filter(|(_, c)| c.len() == 2)
            .map(|(id, _)| *id)
            .collect();

        let a = corners[0];
        let da = self.bfs(a);
        // Find adjacent corner
        let b = *corners.iter().find(|c| da[c] == n - 1).unwrap();
        let db = self.bfs(b);

        // // Can also just do bfs from 3 corners and find the id that has same distance from all
        // // for part 1 instead of peeling the square layer by layer
        // let dx = self.bfs(corners[2]);
        //
        // let middle = self
        //     .lights
        //     .iter()
        //     .filter(|id| da[id.0] == db[id.0] && da[id.0] == dx[id.0])
        //     .map(|id| id.0)
        //     .collect::<Vec<_>>();
        // println!("LOG: middle: {:?}", middle);

        let relative_position = |id: u32| -> (i32, i32) {
            let x = (da[&id] - db[&id] + n - 1) / 2;
            let y = da[&id] - x;
            (x, y)
        };

        let wanted = if target == 2026 {
            [(1u32, (47, 30)), (2, (29, 59)), (3, (56, 35))]
        } else {
            [(1u32, (11, 20)), (2, (10, 22)), (3, (12, 20))]
        };

        // Flip and rotate until coordinate found
        for swap in [false, true] {
            for sx in [1, -1] {
                for sy in [1, -1] {
                    let orient = |(x, y): (i32, i32)| {
                        let (x, y) = if swap { (y, x) } else { (x, y) };
                        (sx * x, sy * y)
                    };

                    // translation that puts light 1 at its required spot
                    let (ox, oy) = orient(relative_position(1));
                    let (tx, ty) = (wanted[0].1.0 - ox, wanted[0].1.1 - oy);

                    let place = |id: u32| {
                        let (x, y) = orient(relative_position(id));
                        (x + tx, y + ty)
                    };

                    if wanted.iter().all(|&(id, pos)| place(id) == pos) {
                        let (x, y) = place(target);
                        return (x as u64, y as u64);
                    }
                }
            }
        }
        panic!("no valid orientation found");
    }
}

pub fn part_one(input: &str) -> Option<u32> {
    let mut day = match Day06::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    Some(day.peel_square())
}

pub fn part_two(input: &str) -> Option<String> {
    let day = match Day06::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    let is_example = day.lights.len() < 10;

    let (x, y) = day.locate(if is_example { 7 } else { 2026 });

    Some(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("11,20".to_string()));
    }
}
