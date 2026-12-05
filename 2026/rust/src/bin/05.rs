advent_of_code::solution!(5);

use std::{collections::HashSet, str::FromStr};

enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

struct Day05 {
    buttons: Vec<Button>,
}

impl FromStr for Button {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input {
            s if s.starts_with("*") => {
                let value = s[1..].parse::<u32>()?;
                Ok(Button::Multiply(value))
            }
            s if s.starts_with("/") => {
                let value = s[1..].parse::<u32>()?;
                if value == 0 {
                    return Err(ParseError::ParseButtonError(input.to_string()));
                }
                Ok(Button::Divide(value))
            }
            s if s.contains("->") => {
                let parts: Vec<&str> = s.split("->").collect();
                if parts.len() != 2 {
                    return Err(ParseError::ParseButtonError(input.to_string()));
                }
                let from = parts[0].parse::<u32>()?;
                let to = parts[1].parse::<u32>()?;
                Ok(Button::Replace(from, to))
            }
            "oct" => Ok(Button::Octal),
            "bksp" => Ok(Button::Backspace),
            s if let Ok(number) = s.parse::<u32>() => Ok(Button::Append(number)),
            _ => Err(ParseError::ParseButtonError(input.to_string())),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("Invalid button found: {0}")]
    ParseButtonError(String),
    #[error("Invalid number found: {0}")]
    ParseNumberError(#[from] std::num::ParseIntError),
}

impl FromStr for Day05 {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let buttons = input
            .split_whitespace()
            .map(|s| s.trim_matches(|c| c == '[' || c == ']'))
            .map(Button::from_str)
            .collect::<Result<Vec<Button>, ParseError>>()?;

        Ok(Day05 { buttons })
    }
}

impl Button {
    fn apply(&self, value: u64) -> u64 {
        match self {
            Button::Append(n) => {
                if value == 0 {
                    *n as u64
                } else {
                    format!("{}{}", value, n).parse().unwrap()
                }
            }
            Button::Multiply(n) => value * (*n as u64),
            Button::Divide(n) => value / (*n as u64),
            Button::Replace(from, to) => value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap_or(0),
            Button::Octal => format!("{:o}", value).parse().unwrap(),
            Button::Backspace => value / 10,
        }
    }
}

impl Day05 {
    fn distinct_numbers_sum(&self, presses: u8) -> u64 {
        let mut seen: HashSet<u64> = HashSet::new();
        seen.insert(0);
        let mut frontier: HashSet<u64> = HashSet::from([0]);

        for _ in 0..presses {
            let mut next = HashSet::new();
            for &value in &frontier {
                for button in &self.buttons {
                    let result = button.apply(value);
                    if result >= 10000 {
                        continue; // Skip numbers with more than 4 digits
                    }
                    if seen.insert(result) {
                        next.insert(result);
                    }
                }
            }
            frontier = next;
        }

        seen.iter().sum()
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let day = match Day05::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    Some(day.distinct_numbers_sum(3))
}

pub fn part_two(input: &str) -> Option<u64> {
    let day = match Day05::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    let mut result = None;

    // Randomly chosen upper limit of 20 presses to find the stable result
    // Actual number of presses needed for my input was 12
    for i in 12..=20 {
        let new_result = day.distinct_numbers_sum(i);
        if result.is_some() && result.unwrap() == new_result {
            println!("Reached stable result at {} presses: {}", i, new_result);
            break;
        }
        result = Some(new_result);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
