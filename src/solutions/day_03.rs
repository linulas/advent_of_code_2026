use std::collections::HashMap;

use crate::day::Solution;

type Coord = (u16, u16);

#[derive(Debug)]
pub enum Point {
    Tree,
    Empty,
}

impl From<char> for Point {
    fn from(value: char) -> Self {
        match value {
            '#' => Self::Tree,
            '.' => Self::Empty,
            _ => panic!("unexpected char"),
        }
    }
}

pub struct Forrest {
    pub map: HashMap<Coord, Point>,
}

impl Forrest {
    pub fn new(input: &'static str) -> Self {
        let map = input
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.chars()
                    .enumerate()
                    .map(move |(x, c)| ((x as u16, y as u16), Point::from(c)))
            })
            .collect();

        Self { map }
    }

    pub fn grid_size(&self) -> u16 {
        (self.map.len() as u16).isqrt()
    }

    fn is_tree(&self, coord: Coord) -> bool {
        matches!(self.map.get(&coord), Some(Point::Tree))
    }

    pub fn has_square(&self, (x, y): Coord, rotation: u16, current_size: &mut u16) -> bool {
        let start = (*current_size).max(rotation + 1);
        self.is_tree((x + rotation, y))
            && (start..)
                .take_while(|&size| self.map.contains_key(&(x + size, y + size)))
                .any(|size| {
                    *current_size = size;
                    self.is_tree((x + size, y + rotation))
                        && self.is_tree((x + size - rotation, y + size))
                        && self.is_tree((x, y + size - rotation))
                })
    }
}

impl Solution<u16, u16> for Forrest {
    fn part_one(&mut self) -> u16 {
        self.map.keys().fold(0, |total, coord| {
            let mut squares = 0;
            let mut size = 1;

            loop {
                if self.has_square(*coord, 0, &mut size) {
                    squares += 1;
                }

                size += 1;

                if !self.map.contains_key(&(coord.0 + size, coord.1 + size)) {
                    break;
                }
            }

            total + squares
        })
    }
    fn part_two(&mut self) -> u16 {
        self.map.keys().fold(0, |total, coord| {
            let mut squares = 0;

            for rotation in 0..self.grid_size() {
                let mut size = rotation + 1;

                loop {
                    if self.has_square(*coord, rotation, &mut size) {
                        squares += 1;
                    }

                    size += 1;

                    if !self.map.contains_key(&(coord.0 + size, coord.1 + size)) {
                        break;
                    }
                }
            }

            total + squares
        })
    }
}
