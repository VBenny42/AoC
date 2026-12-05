advent_of_code::solution!(3);

use std::{collections::HashSet, str::FromStr};

use itertools::Itertools;

const TREE: char = '#';

struct Day03 {
    grid: Vec<Vec<char>>,
    trees: Vec<Vec<usize>>,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {}

impl FromStr for Day03 {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

        let trees = grid
            .iter()
            .map(|row| {
                row.iter()
                    .enumerate()
                    .filter(|&(_, c)| *c == TREE)
                    .map(|(x, _)| x)
                    .collect::<Vec<usize>>()
            })
            .collect::<Vec<Vec<usize>>>();

        Ok(Day03 { grid, trees })
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let day = match Day03::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    let mut seen_squares: HashSet<(usize, usize, usize)> = HashSet::new();

    for (y, row) in day.trees.iter().enumerate() {
        for pair in row.iter().combinations(2) {
            let x1 = *pair[0];
            let x2 = *pair[1];

            let diff = x2 - x1;
            let bottom = y + diff;
            if bottom >= day.trees.len() {
                continue;
            }

            if day.trees[bottom].contains(&x1) && day.trees[bottom].contains(&x2) {
                // square exists
                seen_squares.insert((x1, y, diff));
            }
        }
    }

    Some(seen_squares.len() as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let day = match Day03::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    // Flatten the per-row tree lists into (x, y) points.
    let pts: Vec<(i64, i64)> = day
        .trees
        .iter()
        .enumerate()
        .flat_map(|(y, row)| row.iter().map(move |&x| (x as i64, y as i64)))
        .collect();

    let is_tree = |x: i64, y: i64| {
        x >= 0 && y >= 0 && day.grid.get(y as usize).and_then(|r| r.get(x as usize)) == Some(&TREE)
    };

    let mut count: u64 = 0;
    for &(x1, y1) in &pts {
        for &(x2, y2) in &pts {
            let (dx, dy) = (x2 - x1, y2 - y1);
            if dx <= 0 || dy < 0 {
                continue; // Only check to the right and down to avoid double counting
            }
            // Check if the other two corners of the square exist
            if is_tree(x2 - dy, y2 + dx) && is_tree(x1 - dy, y1 + dx) {
                count += 1;
            }
        }
    }

    Some(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(50));
    }
}
