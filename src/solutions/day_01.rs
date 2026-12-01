use std::collections::HashMap;

use crate::day::Solution;

pub struct Inventory {
    pub map: HashMap<u64, u64>,
}

impl Inventory {
    pub fn new(input: &'static str) -> Self {
        let list: Vec<u64> = input.lines().map(|s| s.parse::<u64>().unwrap()).collect();
        let mut map: HashMap<u64, u64> = HashMap::new();
        list.iter().for_each(|id| match map.get(id) {
            Some(count) => {
                map.insert(*id, count + 1);
            }
            None => {
                map.insert(*id, 1);
            }
        });
        Self { map }
    }
}

impl Solution<u64, u64> for Inventory {
    fn part_one(&mut self) -> u64 {
        let mut entries: Vec<(u64, u64)> = self.map.iter().map(|(&k, &v)| (k, v)).collect();
        entries.sort_by(|a, b| b.1.cmp(&a.1));
        entries.truncate(3);
        entries.iter().fold(1, |acc, &x| acc * x.0)
    }
    fn part_two(&mut self) -> u64 {
        let mut entries: Vec<(u64, u64)> = self.map.iter().map(|(&k, &v)| (k, v)).collect();
        entries.sort_by(|a, b| b.1.cmp(&a.1));
        entries.reverse();
        entries.truncate(3);
        entries.iter().fold(1, |acc, &x| acc * x.0)
    }
}

