use std::fmt::{Debug, Display};

use image::{ImageBuffer, Rgb};

pub mod template;

pub type Grid<T> = Vec<Vec<T>>;

pub trait GridExt<T> {
    fn in_bounds(&self, point: &Point) -> bool;
    fn get_grid(&self, point: &Point) -> Option<&T>;
    fn get_mut_grid(&mut self, point: &Point) -> Option<&mut T>;
    fn set(&mut self, point: &Point, value: T) -> Result<(), String>;

    fn get_neighbors(&self, point: &Point, directions: &[Point]) -> Vec<(&T, Point)> {
        let mut neighbors = Vec::new();
        for dir in directions.iter() {
            let neighbor_point = *point + *dir;
            if let Some(value) = self.get_grid(&neighbor_point) {
                neighbors.push((value, neighbor_point));
            }
        }
        neighbors
    }
    fn get_cardinal_neighbors(&self, point: &Point) -> Vec<(&T, Point)> {
        self.get_neighbors(point, &DIRECTIONS_CARDINAL)
    }
    fn get_all_neighbors(&self, point: &Point) -> Vec<(&T, Point)> {
        self.get_neighbors(point, &DIRECTIONS_ALL)
    }

    fn to_image<F>(&self, f: F) -> ImageBuffer<image::Rgb<u8>, Vec<u8>>
    where
        F: Fn(&T) -> [u8; 3];

    fn to_image_multi<const N: usize, F>(&self, f: F) -> ImageBuffer<Rgb<u8>, Vec<u8>>
    where
        F: Fn(&T) -> [[Rgb<u8>; N]; N];

    fn print_grid(&self)
    where
        T: std::fmt::Display;
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}

impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if DIRECTIONS_ALL.contains(self) {
            match *self {
                UP => write!(f, "Direction::Up"),
                DOWN => write!(f, "Direction::Down"),
                LEFT => write!(f, "Direction::Left"),
                RIGHT => write!(f, "Direction::Right"),
                UP_LEFT => write!(f, "Direction::Up_Left"),
                UP_RIGHT => write!(f, "Direction::Up_Right"),
                DOWN_LEFT => write!(f, "Direction::Down_Left"),
                DOWN_RIGHT => write!(f, "Direction::Down_Right"),
                _ => unreachable!(),
            }
        } else {
            write!(f, "(x: {}, y: {})", self.x, self.y)
        }
    }
}

impl Debug for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if DIRECTIONS_ALL.contains(self) {
            match *self {
                UP => write!(f, "Direction::Up"),
                DOWN => write!(f, "Direction::Down"),
                LEFT => write!(f, "Direction::Left"),
                RIGHT => write!(f, "Direction::Right"),
                UP_LEFT => write!(f, "Direction::Up_Left"),
                UP_RIGHT => write!(f, "Direction::Up_Right"),
                DOWN_LEFT => write!(f, "Direction::Down_Left"),
                DOWN_RIGHT => write!(f, "Direction::Down_Right"),
                _ => unreachable!(),
            }
        } else {
            write!(f, "(x: {}, y: {})", self.x, self.y)
        }
    }
}

impl From<(usize, usize)> for Point {
    fn from(value: (usize, usize)) -> Self {
        Point {
            x: value.0 as isize,
            y: value.1 as isize,
        }
    }
}

impl Point {
    pub fn new(x: isize, y: isize) -> Self {
        Point { x, y }
    }
}

impl std::ops::Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}
impl std::ops::Sub for Point {
    type Output = Point;

    fn sub(self, other: Point) -> Point {
        Point {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl From<Direction> for Point {
    fn from(dir: Direction) -> Self {
        match dir {
            Direction::Up => UP,
            Direction::Down => DOWN,
            Direction::Left => LEFT,
            Direction::Right => RIGHT,
        }
    }
}

impl std::ops::Add<Direction> for Point {
    type Output = Point;

    fn add(self, dir: Direction) -> Point {
        self + Point::from(dir)
    }
}

impl std::ops::AddAssign<Direction> for Point {
    fn add_assign(&mut self, rhs: Direction) {
        *self = *self + rhs
    }
}

impl Direction {
    pub const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    pub fn opposite(self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

pub const UP: Point = Point { x: 0, y: -1 };
pub const DOWN: Point = Point { x: 0, y: 1 };
pub const LEFT: Point = Point { x: -1, y: 0 };
pub const RIGHT: Point = Point { x: 1, y: 0 };
pub const UP_LEFT: Point = Point { x: -1, y: -1 };
pub const UP_RIGHT: Point = Point { x: 1, y: -1 };
pub const DOWN_LEFT: Point = Point { x: -1, y: 1 };
pub const DOWN_RIGHT: Point = Point { x: 1, y: 1 };

pub const DIRECTIONS_CARDINAL: [Point; 4] = [UP, DOWN, LEFT, RIGHT];
pub const DIRECTIONS_ALL: [Point; 8] = [
    UP, DOWN, LEFT, RIGHT, UP_LEFT, UP_RIGHT, DOWN_LEFT, DOWN_RIGHT,
];

impl<T> GridExt<T> for Grid<T> {
    fn in_bounds(&self, point: &Point) -> bool {
        point.x >= 0
            && point.y >= 0
            && (point.y as usize) < self.len()
            && (point.x as usize) < self[point.y as usize].len()
    }

    fn get_grid(&self, point: &Point) -> Option<&T> {
        if self.in_bounds(point) {
            Some(&self[point.y as usize][point.x as usize])
        } else {
            None
        }
    }

    fn get_mut_grid(&mut self, point: &Point) -> Option<&mut T> {
        if self.in_bounds(point) {
            Some(&mut self[point.y as usize][point.x as usize])
        } else {
            None
        }
    }

    fn set(&mut self, point: &Point, value: T) -> Result<(), String> {
        if self.in_bounds(point) {
            self[point.y as usize][point.x as usize] = value;
            Ok(())
        } else {
            Err(format!("Point {:?} out of bounds", point))
        }
    }

    fn print_grid(&self)
    where
        T: std::fmt::Display,
    {
        for row in self {
            for item in row {
                print!("{item}");
            }
            println!();
        }
    }

    fn to_image<F>(&self, f: F) -> ImageBuffer<image::Rgb<u8>, Vec<u8>>
    where
        F: Fn(&T) -> [u8; 3],
    {
        let width = self[0].len() as u32;
        let height = self.len() as u32;
        let mut img = ImageBuffer::new(width, height);

        for (y, row) in self.iter().enumerate() {
            for (x, item) in row.iter().enumerate() {
                let pixel = image::Rgb(f(item));
                img.put_pixel(x as u32, y as u32, pixel);
            }
        }

        img
    }

    fn to_image_multi<const N: usize, F>(&self, f: F) -> ImageBuffer<Rgb<u8>, Vec<u8>>
    where
        F: Fn(&T) -> [[Rgb<u8>; N]; N],
    {
        let width = (self[0].len() * N) as u32;
        let height = (self.len() * N) as u32;
        let mut img = ImageBuffer::<Rgb<u8>, Vec<u8>>::new(width, height);

        for (i, row) in self.iter().enumerate() {
            for (j, item) in row.iter().enumerate() {
                let tile = f(item);
                for (dy, tile_row) in tile.iter().enumerate() {
                    for (dx, &value) in tile_row.iter().enumerate() {
                        img.put_pixel((j * N + dx) as u32, (i * N + dy) as u32, value);
                    }
                }
            }
        }

        img
    }
}
