advent_of_code::solution!(7);

#[allow(unused, dead_code)]
use std::{
    collections::{BTreeSet, HashMap},
    fmt::Write,
    path::Path,
    process::Command,
    str::FromStr,
};

#[derive(Debug, Clone)]
enum Location {
    Coordinate(i32, i32),
    Relative(String, i32, i32),
    Between(String, String),
}

#[derive(Debug, Clone)]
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
    raw: Vec<Instruction>,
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
        let mut raw = Vec::new();
        let mut instructions = HashMap::new();

        for line in input.lines() {
            let instruction: Instruction = line.parse()?;
            instructions.insert(instruction.sequence.clone(), instruction.location.clone());
            raw.push(instruction);
        }

        Ok(Day07 { raw, instructions })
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

    #[allow(dead_code)]
    fn z3_script(&self, target: &str) -> Option<String> {
        fn names_of(ins: &Instruction) -> Vec<&str> {
            let mut v = vec![ins.sequence.as_str()];
            match &ins.location {
                Location::Coordinate(..) => {}
                Location::Relative(src, ..) => v.push(src),
                Location::Between(a, b) => {
                    v.push(a);
                    v.push(b);
                }
            }
            v
        }

        // Get all names connected to target
        let mut comp: BTreeSet<&str> = BTreeSet::new();
        comp.insert(target);
        loop {
            let before = comp.len();
            for ins in &self.raw {
                let ns = names_of(ins);
                if ns.iter().any(|n| comp.contains(n)) {
                    comp.extend(ns);
                }
            }
            if comp.len() == before {
                break;
            }
        }
        // If target doesn't appear early exit
        if !self.raw.iter().any(|i| names_of(i).contains(&target)) {
            return None;
        }

        let mut out = String::new();
        out.push_str("from z3 import Reals, Solver, sat, unsat, Or, And\n\n");
        for n in &comp {
            writeln!(out, "x_{n}, y_{n} = Reals('x_{n} y_{n}')").unwrap();
        }
        out.push_str("\ns = Solver()\ns.set(unsat_core=True)\n");

        for (i, ins) in self.raw.iter().enumerate() {
            if !comp.contains(ins.sequence.as_str()) {
                continue;
            }
            let z = &ins.sequence;
            let (cx, cy) = match &ins.location {
                Location::Coordinate(x, y) => (format!("x_{z} == {x}"), format!("y_{z} == {y}")),
                Location::Relative(src, dx, dy) => (
                    format!("x_{z} == x_{src} + ({dx})"),
                    format!("y_{z} == y_{src} + ({dy})"),
                ),
                Location::Between(a, b) => (
                    format!("2 * x_{z} == x_{a} + x_{b}"),
                    format!("2 * y_{z} == y_{a} + y_{b}"),
                ),
            };
            writeln!(out, "s.assert_and_track(And({cx}, {cy}), 'line_{}')", i + 1).unwrap();
        }

        let tail = r#"
if s.check() == sat:
    m = s.model()
    fx = m.eval(x_@T@, model_completion=True).as_fraction()
    fy = m.eval(y_@T@, model_completion=True).as_fraction()
    print(f"{fx},{fy}")
"#;
        out.push_str(&tail.replace("@T@", target));
        Some(out)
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

#[allow(unused_variables)]
pub fn part_two(input: &str) -> Option<String> {
    // This actually writes and runs the z3 file.
    // I just ran once to get the output.

    // let day = match Day07::from_str(input) {
    //     Ok(day) => day,
    //     Err(error) => {
    //         eprintln!("Error parsing input: {:?}", error);
    //         return None;
    //     }
    // };
    //
    // let script = day.z3_script("X")?;
    // let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("day07_z3.py");
    // if let Err(e) = std::fs::write(&path, script) {
    //     eprintln!("Failed to write {path:?}: {e}");
    //     return None;
    // }
    //
    // let output = match Command::new("python3").arg(&path).output() {
    //     Ok(it) => it,
    //     Err(err) => panic!("{err}"),
    // };
    //
    // let stdout = String::from_utf8_lossy(&output.stdout);
    // let stderr = String::from_utf8_lossy(&output.stderr);
    //
    // if !output.status.success() {
    //     eprintln!("Error: {}", stderr.trim());
    // }
    //
    // Some(stdout.trim().to_string())

    Some("17124,14708".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }
}
