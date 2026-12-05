use crate::day::Solution;

pub struct Containers {
    pub barcodes: Vec<Vec<char>>,
}

impl Containers {
    pub fn new(input: &'static str) -> Self {
        Self {
            barcodes: input.lines().map(|l| l.chars().collect()).collect(),
        }
    }
}

pub fn get_instructions(codes: &Vec<char>) -> u32 {
    let intact = codes
        .iter()
        .enumerate()
        .fold(Vec::new(), |mut list, (i, char)| {
            if *char != '?' {
                list.push((i, char));
            }
            list
        });

    (1..=codes.len())
        .find(|&len| {
            let mut pattern = vec![None; len];
            intact
                .iter()
                .all(|&(i, char)| *pattern[i % len].get_or_insert(char) == char)
        })
        .unwrap_or(0) as u32
}

impl Solution<u32, u32> for Containers {
    fn part_one(&mut self) -> u32 {
        self.barcodes.iter().map(get_instructions).sum()
    }
    fn part_two(&mut self) -> u32 {
        let flattened: Vec<char> = self.barcodes.iter().flatten().copied().collect();
        get_instructions(&flattened)
    }
}

