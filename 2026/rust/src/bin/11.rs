advent_of_code::solution!(11);

use std::{range::RangeInclusive, str::FromStr};

use itertools::Itertools;

#[derive(Debug)]
enum Instruction {
    Plus(i64, Option<(bool, i64)>),
    Minus(i64, Option<(bool, i64)>),
}

#[derive(Debug)]
struct Day11 {
    instructions: Vec<Instruction>,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("Invalid number found: {0}")]
    ParseNumberError(#[from] std::num::ParseIntError),
    #[error("Invalid instruction found: {0}")]
    InvalidInstruction(String),
}

impl FromStr for Day11 {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let instructions = input
            .lines()
            .map(|line| {
                let segments = line.split_ascii_whitespace().collect_vec();
                match segments.as_slice() {
                    [_, _, _, "+", x, _, _, sign, y] => {
                        let x = x.parse()?;
                        let y = y.parse()?;
                        let sign = *sign == "<";
                        Ok(Instruction::Plus(x, Some((sign, y))))
                    }
                    [_, _, x, "-", _, _, _, sign, y] => {
                        let x = x.parse()?;
                        let y = y.parse()?;
                        let sign = *sign == "<";
                        Ok(Instruction::Minus(x, Some((sign, y))))
                    }
                    [_, _, _, "+", x] => {
                        let x = x.parse()?;
                        Ok(Instruction::Plus(x, None))
                    }
                    [_, _, x, "-", _] => {
                        let x = x.parse()?;
                        Ok(Instruction::Minus(x, None))
                    }
                    _ => Err(Self::Err::InvalidInstruction(line.to_string())),
                }
            })
            .collect::<Result<Vec<Instruction>, Self::Err>>()?;

        Ok(Day11 { instructions })
    }
}

impl Instruction {
    fn run(&self, acc: i64) -> i64 {
        match self {
            Self::Plus(x, None) => acc + x,
            Self::Minus(x, None) => x - acc,
            Self::Plus(x, Some((sign, y))) => {
                if (*sign && (acc < *y)) || (!*sign && (acc > *y)) {
                    acc + x
                } else {
                    acc
                }
            }
            Self::Minus(x, Some((sign, y))) => {
                if (*sign && (acc < *y)) || (!*sign && (acc > *y)) {
                    x - acc
                } else {
                    acc
                }
            }
        }
    }

    fn get_backward_ranges(&self, ranges: &[RangeInclusive<i64>]) -> Vec<RangeInclusive<i64>> {
        let mut before = Vec::new();

        let condition = match self {
            Self::Plus(_, condition) | Self::Minus(_, condition) => condition,
        };

        for range in ranges {
            let base_range = match self {
                Self::Plus(x, _) => {
                    RangeInclusive::<i64>::from((range.start - x)..=(range.last - x))
                }
                Self::Minus(x, _) => {
                    RangeInclusive::<i64>::from((x - range.last)..=(x - range.start))
                }
            };

            match condition {
                Some((sign, y)) => {
                    let run_range = match sign {
                        true => RangeInclusive::<i64>::from(i64::MIN..=(y - 1)),
                        false => RangeInclusive::<i64>::from((y + 1)..=i64::MAX),
                    };
                    if let Some(r) = range_intersects(&base_range, &run_range) {
                        before.push(r);
                    }

                    let skip_range = match sign {
                        true => RangeInclusive::<i64>::from(*y..=i64::MAX),
                        false => RangeInclusive::<i64>::from((i64::MIN)..=*y),
                    };
                    if let Some(r) = range_intersects(range, &skip_range) {
                        before.push(r);
                    }
                }
                None => {
                    before.push(base_range);
                }
            }
        }

        merge_ranges(before)
    }
}

fn range_intersects(
    a: &RangeInclusive<i64>,
    b: &RangeInclusive<i64>,
) -> Option<RangeInclusive<i64>> {
    let start = a.start.max(b.start);
    let last = a.last.min(b.last);
    (start <= last).then_some(RangeInclusive::<i64>::from(start..=last))
}

fn merge_ranges(mut ranges: Vec<RangeInclusive<i64>>) -> Vec<RangeInclusive<i64>> {
    ranges.sort_by_key(|r| r.start);

    let mut result: Vec<RangeInclusive<i64>> = Vec::new();

    for range in ranges {
        if let Some(r) = result.last_mut()
            && range.start <= r.last + 1
        {
            let end = r.last.max(range.last);
            *r = RangeInclusive::<i64>::from(r.start..=end);
        } else {
            result.push(range);
        }
    }

    result
}

pub fn part_one(input: &str) -> Option<u64> {
    let day = match Day11::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    Some(day.instructions.iter().fold(2026, |acc, i| i.run(acc)) as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let day = match Day11::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    let ranges_sum = day
        .instructions
        .iter()
        .rev()
        .fold(vec![RangeInclusive::<i64>::from(2026..=2026)], |acc, i| {
            i.get_backward_ranges(&acc)
        })
        .iter()
        .map(|r| r.last - r.start + 1)
        .sum::<i64>();

    Some(ranges_sum as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
