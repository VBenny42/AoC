advent_of_code::solution!(12, 1);

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
    str::FromStr,
};

use advent_of_code::{DIRECTIONS_CARDINAL, Direction, Grid, GridExt, Point};

#[derive(Debug, Eq, PartialEq)]
enum Tile {
    Empty,
    Wall,
}

#[derive(Debug)]
struct Room {
    recursive: Grid<char>,
    mundane: Grid<Tile>,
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

type Costs = [[Option<u64>; 3]; 4];

fn entrances(h: usize, w: usize) -> [Point; 4] {
    [
        Point::from((0, h / 2)),
        Point::from((w / 2, 0)),
        Point::from((w - 1, h / 2)),
        Point::from((w / 2, h - 1)),
    ]
}

impl Room {
    fn mundane_costs(&self) -> Costs {
        let h = self.mundane.len();
        let w = self.mundane[0].len();
        let ent = entrances(h, w);
        let mut costs: Costs = [[None; 3]; 4];

        for i in 0..3 {
            let exits = &ent[i + 1..];
            let mut frontier = vec![ent[i]];
            let mut taken: HashSet<Point> = frontier.iter().copied().collect();
            let mut found = 0;
            let mut step = 0u64;

            'bfs: while !frontier.is_empty() {
                step += 1;
                let mut next = Vec::new();

                for &point in &frontier {
                    for dir in DIRECTIONS_CARDINAL {
                        let new_point = point + dir;
                        // exited
                        if !self.mundane.in_bounds(&new_point) {
                            if let Some(exit_index) = exits.iter().position(|&e| e == point)
                                && costs[i][exit_index].is_none()
                            {
                                costs[i][exit_index] = Some(step);
                                costs[i + 1 + exit_index][2 - exit_index] = Some(step);
                                found += 1;
                                if found == exits.len() {
                                    break 'bfs;
                                }
                            }
                            continue;
                        }
                        if *self.mundane.get_grid(&point).unwrap() == Tile::Wall {
                            continue;
                        }
                        if taken.insert(new_point) {
                            next.push(new_point);
                        }
                    }
                }

                frontier = next;
            }
        }

        costs
    }
}

fn advance(p: Point, dir: usize) -> Point {
    match dir {
        0 => p + Direction::Right,
        1 => p + Direction::Down,
        2 => p + Direction::Left,
        _ => p + Direction::Up,
    }
}

fn lift(map: &Grid<usize>, table: &[Costs]) -> Costs {
    let h = map.len();
    let w = map[0].len();
    let ent = entrances(h, w);
    let mut costs: Costs = [[None; 3]; 4];

    for i in 0..3 {
        let exits = &ent[i + 1..];
        let point = ent[i];

        let mut heap = BinaryHeap::new();
        heap.push(Reverse((0u64, point, i)));
        let mut taken: HashSet<(Point, usize)> = HashSet::new();
        let mut found = 0;

        while let Some(Reverse((cost, p, dir))) = heap.pop() {
            if !taken.insert((p, dir)) {
                continue;
            }

            if !map.in_bounds(&p) {
                if let Some(exit_index) = exits
                    .iter()
                    .position(|&exit_point| advance(exit_point, dir) == p)
                    && costs[i][exit_index].is_none()
                {
                    costs[i][exit_index] = Some(cost);
                    costs[i + 1 + exit_index][2 - exit_index] = Some(cost);
                    found += 1;
                    if found == exits.len() {
                        break;
                    }
                }
                continue;
            }

            let room = *map.get_grid(&p).unwrap();
            (0..3).for_each(|turn| {
                if let Some(step_cost) = table[room][dir][turn] {
                    let new_dir = (dir + 3 + turn) % 4;
                    let new_point = advance(p, new_dir);
                    heap.push(Reverse((cost + step_cost, new_point, new_dir)));
                }
            });
        }
    }

    costs
}

pub fn part_one(input: &str) -> Option<u64> {
    let day = match Day12::from_str(input) {
        Ok(day) => day,
        Err(error) => {
            eprintln!("Error parsing input: {:?}", error);
            return None;
        }
    };

    let mut names: Vec<char> = day.rooms.keys().copied().collect();
    names.sort_unstable();
    let ids: HashMap<char, usize> = names.iter().enumerate().map(|(i, &c)| (c, i)).collect();

    // Recursive diagrams as room ids.
    let recursive: Vec<Vec<Vec<usize>>> = names
        .iter()
        .map(|name| {
            day.rooms[name]
                .recursive
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|ch| ids.get(ch).copied())
                        .collect::<Option<Vec<usize>>>()
                })
                .collect::<Option<Vec<Vec<usize>>>>()
        })
        .collect::<Option<Vec<Vec<Vec<usize>>>>>()?;

    // Uncomment to generate pictures
    // let mapper_recursive = |id: &char| -> [u8; 3] {
    //     let hue = (*(ids.get(id).unwrap()) as f32 / names.len() as f32) * 360.0;
    //     let (s, v) = (0.85_f32, 0.95_f32);
    //
    //     let c = v * s;
    //     let x = c * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
    //     let m = v - c;
    //
    //     let (r, g, b) = match (hue / 60.0) as u32 {
    //         0 => (c, x, 0.0),
    //         1 => (x, c, 0.0),
    //         2 => (0.0, c, x),
    //         3 => (0.0, x, c),
    //         4 => (x, 0.0, c),
    //         _ => (c, 0.0, x),
    //     };
    //
    //     [
    //         ((r + m) * 255.0) as u8,
    //         ((g + m) * 255.0) as u8,
    //         ((b + m) * 255.0) as u8,
    //     ]
    // };
    // let mapper_mundane = |tile: &Tile| -> [u8; 3] {
    //     match *tile {
    //         Tile::Wall => [0; 3],
    //         Tile::Empty => [255; 3],
    //     }
    // };
    // for (i, (c, r)) in day.rooms.iter().enumerate() {
    //     let img_recursive = r.recursive.to_image(mapper_recursive);
    //     img_recursive
    //         .save(format!("day12_recursive_grid_{i}_{}.png", c))
    //         .unwrap();
    //     let img_mundane = r.mundane.to_image(mapper_mundane);
    //     img_mundane
    //         .save(format!("day12_mundane_grid_{i}_{}.png", c))
    //         .unwrap();
    // }

    let mut table: Vec<Costs> = names
        .iter()
        .map(|name| day.rooms[name].mundane_costs())
        .collect();

    for _ in 0..=8 {
        let new_table: Vec<Costs> = recursive.iter().map(|map| lift(map, &table)).collect();
        table = new_table;
    }

    let root = *ids.get(&'T')?;
    table[root][0][1].map(|cost| cost - 1)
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
