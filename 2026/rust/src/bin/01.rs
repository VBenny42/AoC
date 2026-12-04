advent_of_code::solution!(1);

use std::{collections::HashMap, str::FromStr};

use itertools::Itertools;

struct Day01 {
    ids: HashMap<u64, u64>,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("Failed to parse u64")]
    ParseIntError(#[from] std::num::ParseIntError),
}

impl FromStr for Day01 {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut ids = HashMap::new();

        for line in input.lines() {
            let id: u64 = line.parse::<u64>()?;
            *ids.entry(id).or_insert(0) += 1;
        }

        Ok(Day01 { ids })
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let day = match Day01::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    let top_three_keys: Vec<u64> = day
        .ids
        .iter()
        .k_largest_by_key(3, |&(_, count)| count)
        .map(|(&key, _)| key)
        .collect();

    Some(top_three_keys.iter().product::<u64>())
}

pub fn part_two(input: &str) -> Option<u64> {
    let day = match Day01::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    let bottom_three_keys: Vec<u64> = day
        .ids
        .iter()
        .k_smallest_by_key(3, |&(_, count)| count)
        .map(|(&key, _)| key)
        .collect();

    Some(bottom_three_keys.iter().product::<u64>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
