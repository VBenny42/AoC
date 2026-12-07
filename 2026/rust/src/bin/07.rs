advent_of_code::solution!(7);

use std::{collections::HashMap, str::FromStr};

#[derive(Debug)]
enum Location {
    Coordinate(i32, i32),
    Relative(String, i32, i32),
    Between(String, String),
}

struct Instruction {
    sequence: String,
    location: Location,
}

impl FromStr for Instruction {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input {
            s if s.contains("at") => {
                let parts = s.split_once(" is at ").unwrap();
                let sequence = parts.0;
                let mut coordinates = parts.1.splitn(2, ",");
                let x: i32 = coordinates.next().unwrap().parse()?;
                let y: i32 = coordinates.next().unwrap().parse()?;

                Ok(Instruction {
                    sequence: sequence.to_string(),
                    location: Location::Coordinate(x, y),
                })
            }
            s if s.contains("from") => {
                let mut parts = s.split_whitespace();
                let sequence = parts.next().unwrap();
                let mut coordinates = parts.nth(1).unwrap().splitn(2, ",");
                let x: i32 = coordinates.next().unwrap().parse()?;
                let y: i32 = coordinates.next().unwrap().parse()?;
                let source = parts.nth(1).unwrap();

                Ok(Instruction {
                    sequence: sequence.to_string(),
                    location: Location::Relative(source.to_string(), x, y),
                })
            }
            s if s.contains("between") => {
                let (sequence, right) = s.split_once(" is between ").unwrap();
                let (x, y) = right.split_once(" and ").unwrap();

                Ok(Instruction {
                    sequence: sequence.to_string(),
                    location: Location::Between(x.to_string(), y.to_string()),
                })
            }
            _ => Err(ParseError::ParseLocationError(input.to_string())),
        }
    }
}

#[derive(Debug)]
struct Day07 {
    instructions: HashMap<String, Location>,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("Invalid location found: {0}")]
    ParseLocationError(String),
    #[error("Invalid number found: {0}")]
    ParseNumberError(#[from] std::num::ParseIntError),
}

impl FromStr for Day07 {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut instructions = HashMap::new();

        for line in input.lines() {
            let instruction: Instruction = line.parse()?;

            // match instruction.location {
            //     Location::Relative(source, x, y) => {
            //         let sequence = instruction.sequence.clone();
            //         instructions.insert(
            //             source.to_string(),
            //             Location::Relative(instruction.sequence, -x, -y),
            //         );
            //         instructions.insert(sequence, Location::Relative(source.to_string(), x, y));
            //     }
            //     _ => {
            //         instructions.insert(instruction.sequence, instruction.location);
            //     }
            // }

            instructions.insert(instruction.sequence, instruction.location);
        }

        Ok(Day07 { instructions })
    }
}

impl Day07 {
    fn find_location(&self, sequence: &str) -> (i32, i32) {
        let entry = self
            .instructions
            .get(sequence)
            .unwrap_or_else(|| panic!("{sequence} not found"));

        match entry {
            Location::Coordinate(x, y) => (*x, *y),
            Location::Relative(source, x, y) => {
                let (sx, sy) = self.find_location(source);
                (*x + sx, *y + sy)
            }
            Location::Between(a, b) => {
                let (ax, ay) = self.find_location(a);
                let (bx, by) = self.find_location(b);
                ((ax + bx) / 2, (ay + by) / 2)
            }
        }
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let day = match Day07::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    let (x, y) = day.find_location("SHOVEL");
    Some(format!("{x},{y}"))
}

pub fn part_two(input: &str) -> Option<String> {
    let day = match Day07::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    let (x, y) = day.find_location("SHOVEL");
    Some(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
