advent_of_code::solution!(2);

use std::{collections::HashMap, str::FromStr};

#[derive(Eq, Hash, PartialEq, Debug, Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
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
            _ => Err(ParseError::ParseColorError(input.to_string())),
        }
    }
}

struct Day02 {
    colors: Vec<Color>,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("Invalid color found: {0}")]
    ParseColorError(String),
}

impl FromStr for Day02 {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let colors = input
            .trim_end()
            .chars()
            .map(|c| c.to_string().parse::<Color>())
            .collect::<Result<Vec<Color>, ParseError>>()?;

        Ok(Day02 { colors })
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let day = match Day02::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    let transitions: HashMap<(Color, Color), u64> = HashMap::from([
        ((Color::Red, Color::Orange), 1),
        ((Color::Red, Color::Yellow), 2),
        ((Color::Red, Color::Green), 3),
        ((Color::Red, Color::Blue), 4),
        ((Color::Red, Color::Violet), 5),
        ((Color::Red, Color::Red), 6),
        ((Color::Orange, Color::Red), 5),
        ((Color::Orange, Color::Yellow), 1),
        ((Color::Orange, Color::Green), 2),
        ((Color::Orange, Color::Blue), 3),
        ((Color::Orange, Color::Violet), 4),
        ((Color::Orange, Color::Orange), 6),
        ((Color::Yellow, Color::Red), 4),
        ((Color::Yellow, Color::Orange), 5),
        ((Color::Yellow, Color::Green), 1),
        ((Color::Yellow, Color::Blue), 2),
        ((Color::Yellow, Color::Violet), 3),
        ((Color::Yellow, Color::Yellow), 6),
        ((Color::Green, Color::Red), 3),
        ((Color::Green, Color::Orange), 4),
        ((Color::Green, Color::Yellow), 5),
        ((Color::Green, Color::Blue), 1),
        ((Color::Green, Color::Violet), 2),
        ((Color::Green, Color::Green), 6),
        ((Color::Blue, Color::Red), 2),
        ((Color::Blue, Color::Orange), 3),
        ((Color::Blue, Color::Yellow), 4),
        ((Color::Blue, Color::Green), 5),
        ((Color::Blue, Color::Violet), 1),
        ((Color::Blue, Color::Blue), 6),
        ((Color::Violet, Color::Red), 1),
        ((Color::Violet, Color::Orange), 2),
        ((Color::Violet, Color::Yellow), 3),
        ((Color::Violet, Color::Green), 4),
        ((Color::Violet, Color::Blue), 5),
        ((Color::Violet, Color::Violet), 6),
    ]);

    let mut current_color = Color::Red;
    let mut total_distance = 0;

    for color in day.colors {
        let distance = transitions.get(&(current_color, color)).unwrap_or(&0);
        total_distance += distance;
        current_color = color;
    }

    Some(total_distance)
}

pub fn part_two(input: &str) -> Option<u64> {
    let day = match Day02::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    let mut color_counts = HashMap::new();
    for color in &day.colors {
        *color_counts.entry(*color).or_insert(0) += 1;
    }

    let transitions: HashMap<(Color, Color), u64> = HashMap::from([
        ((Color::Red, Color::Orange), 1),
        ((Color::Red, Color::Yellow), 2),
        ((Color::Red, Color::Green), 3),
        ((Color::Red, Color::Blue), 4),
        ((Color::Red, Color::Violet), 5),
        ((Color::Red, Color::Red), 6),
        ((Color::Orange, Color::Red), 5),
        ((Color::Orange, Color::Yellow), 1),
        ((Color::Orange, Color::Green), 2),
        ((Color::Orange, Color::Blue), 3),
        ((Color::Orange, Color::Violet), 4),
        ((Color::Orange, Color::Orange), 6),
        ((Color::Yellow, Color::Red), 4),
        ((Color::Yellow, Color::Orange), 5),
        ((Color::Yellow, Color::Green), 1),
        ((Color::Yellow, Color::Blue), 2),
        ((Color::Yellow, Color::Violet), 3),
        ((Color::Yellow, Color::Yellow), 6),
        ((Color::Green, Color::Red), 3),
        ((Color::Green, Color::Orange), 4),
        ((Color::Green, Color::Yellow), 5),
        ((Color::Green, Color::Blue), 1),
        ((Color::Green, Color::Violet), 2),
        ((Color::Green, Color::Green), 6),
        ((Color::Blue, Color::Red), 2),
        ((Color::Blue, Color::Orange), 3),
        ((Color::Blue, Color::Yellow), 4),
        ((Color::Blue, Color::Green), 5),
        ((Color::Blue, Color::Violet), 1),
        ((Color::Blue, Color::Blue), 6),
        ((Color::Violet, Color::Red), 1),
        ((Color::Violet, Color::Orange), 2),
        ((Color::Violet, Color::Yellow), 3),
        ((Color::Violet, Color::Green), 4),
        ((Color::Violet, Color::Blue), 5),
        ((Color::Violet, Color::Violet), 6),
    ]);

    let mut current_color = Color::Red;
    let mut total_distance = 0;

    while !color_counts.is_empty() {
        // Pick the next color with the maximum distance from the current color
        // While ensuring color is still available in color_counts
        let next = transitions
            .iter()
            .filter(|((from, to), _)| *from == current_color && color_counts.contains_key(to))
            .max_by_key(|&(_, distance)| distance)
            .map(|((_, to), &distance)| (to, distance));

        if let Some((next_color, distance)) = next {
            total_distance += distance;
            current_color = *next_color;
            *color_counts.get_mut(next_color).unwrap() -= 1;
            if color_counts[next_color] == 0 {
                color_counts.remove(next_color);
            }
        } else {
            break;
        }
    }

    Some(total_distance)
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
    fn test_part_one_two() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(11));
    }

    #[test]
    fn test_part_one_three() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_one_four() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two_one() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(32));
    }

    #[test]
    fn test_part_two_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(33));
    }

    #[test]
    fn test_part_two_three() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(55));
    }

    #[test]
    fn test_part_two_four() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 8,
        ));
        assert_eq!(result, Some(103));
    }
}
