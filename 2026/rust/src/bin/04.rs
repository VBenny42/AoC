advent_of_code::solution!(4);

use std::str::FromStr;

#[derive(Clone, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Blank,
}

impl FromStr for Color {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input {
            "r" => Ok(Color::Red),
            "o" => Ok(Color::Orange),
            "y" => Ok(Color::Yellow),
            "g" => Ok(Color::Green),
            "b" => Ok(Color::Blue),
            "v" => Ok(Color::Violet),
            "?" => Ok(Color::Blank),
            _ => Err(ParseError::ParseColorError(input.to_string())),
        }
    }
}

struct Day04 {
    barcodes: Vec<Vec<Color>>,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("Invalid color found: {0}")]
    ParseColorError(String),
}

impl FromStr for Day04 {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let barcodes = input
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| Color::from_str(&c.to_string()))
                    .collect::<Result<Vec<Color>, ParseError>>()
            })
            .collect::<Result<Vec<Vec<Color>>, ParseError>>()?;

        Ok(Day04 { barcodes })
    }
}

fn smallest_sequence_length(barcode: &[Color]) -> usize {
    for length in 1..=barcode.len() {
        let ok = (0..length).all(|r| {
            let mut known: Option<&Color> = None;

            barcode
                .iter()
                .skip(r)
                .step_by(length)
                .filter(|c| **c != Color::Blank)
                .all(|c| match known {
                    None => {
                        known = Some(c);
                        true
                    }
                    Some(k) => k == c,
                })
        });
        if ok {
            return length;
        }
    }
    1 // empty barcode
}

pub fn part_one(input: &str) -> Option<u64> {
    let day = match Day04::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    Some(
        day.barcodes
            .iter()
            .map(|barcode| smallest_sequence_length(barcode) as u64)
            .sum(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let day = match Day04::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    let concatenated: Vec<Color> = day.barcodes.iter().flatten().cloned().collect();

    Some(smallest_sequence_length(&concatenated) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
