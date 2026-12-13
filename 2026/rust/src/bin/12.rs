advent_of_code::solution!(12, 1);

use std::{collections::HashMap, str::FromStr};

#[derive(Debug, Eq, PartialEq)]
enum Tile {
    Empty,
    Wall,
}

#[derive(Debug)]
struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<Tile>>,
}

#[derive(Debug)]
struct Day12 {
    rooms: HashMap<char, Room>,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("Invalid Character in input: {0}")]
    InvalidCharacter(char),
}

impl FromStr for Day12 {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let room_lines: Vec<Vec<&str>> = input
            .split("\n\n\n")
            .map(|region| region.lines().collect())
            .collect();

        let mut rooms = HashMap::new();

        for room_vec in room_lines {
            let room_name = room_vec[0].chars().nth(6).unwrap();

            let recursive = room_vec
                .iter()
                .skip(2)
                .take_while(|line| !line.is_empty())
                .map(|line| line.chars().collect::<Vec<char>>())
                .collect::<Vec<Vec<char>>>();

            let mundane = room_vec
                .iter()
                .skip(3 + recursive.len())
                .map(|line| {
                    line.chars()
                        .map(|ch| match ch {
                            '.' => Ok(Tile::Empty),
                            '#' => Ok(Tile::Wall),
                            _ => Err(ParseError::InvalidCharacter(ch)),
                        })
                        .collect::<Result<Vec<Tile>, Self::Err>>()
                })
                .collect::<Result<Vec<Vec<Tile>>, Self::Err>>()?;

            rooms.insert(room_name, Room { recursive, mundane });
        }

        Ok(Day12 { rooms })
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let day = match Day12::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }
}
