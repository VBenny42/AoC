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

fn step(input: &str, n: usize) -> String {
    let cut = &input[n - 1..(n - 1 + n)];

    let mut builder = String::with_capacity(input.len() + cut.len());
    builder.push_str(input);

    for c in cut.chars().rev() {
        builder.push(c);
    }

    builder
}

pub fn part_one(input: &str) -> Option<String> {
    let day = match Day08::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    let mut n = 1;
    let mut input = day.seed;
    while input.len() <= day.start + day.length {
        input = step(&input, n);
        n += 1;
    }

    Some(input[day.start - 1..day.start - 1 + day.length].to_string())
}

pub fn part_two(input: &str) -> Option<String> {
    let mut day = match Day08::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    day.length += 100000000000000;

    let mut n = 1;
    let mut input = day.seed;
    while input.len() <= day.start + day.length {
        input = step(&input, n);
        n += 1;
    }

    Some(input[day.start - 1..day.start - 1 + day.length].to_string())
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
