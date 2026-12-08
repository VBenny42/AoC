advent_of_code::solution!(8);

use std::str::FromStr;

use itertools::Itertools;

#[derive(Debug)]
struct Day08 {
    seed: String,
    start: usize,
    length: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("Invalid number found: {0}")]
    ParseNumberError(#[from] std::num::ParseIntError),
}

impl FromStr for Day08 {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let lines = input
            .lines()
            .map(|line| line.rsplit(":").next().unwrap().trim())
            .collect_vec();
        let start: usize = lines[1].parse()?;
        let length: usize = lines[2].parse()?;

        Ok(Day08 {
            seed: lines[0].to_string(),
            start,
            length,
        })
    }
}

impl Day08 {
    fn get_base_index(&self, index: usize) -> usize {
        let length = self.seed.len();
        let mut index = index;

        while index > length {
            let position = index - length;
            // Find triangular term that position is in
            let term = (8 * position).isqrt().div_ceil(2);
            // Spot that position is in relative to that term's block
            index = ((term * (term + 3)) / 2) - position;
        }

        index
    }

    fn build_password(&self) -> String {
        let mut password = String::with_capacity(8);

        for i in self.start..self.start + self.length {
            // 1-indexed
            let position = self.get_base_index(i) - 1;
            password.push_str(&self.seed[position..position + 1]);
        }

        password
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let day = match Day08::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    Some(day.build_password())
}

pub fn part_two(input: &str) -> Option<String> {
    let mut day = match Day08::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    day.start += 100000000000000;

    Some(day.build_password())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
