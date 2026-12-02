use crate::day::Solution;

const STARTING_PATTERN: &str = "roygbv";

pub struct Robot {
    pub intructions: Vec<char>,
}

impl Robot {
    pub fn new(input: &'static str) -> Self {
        Self {
            intructions: input.trim().chars().collect(),
        }
    }
}

impl Solution<usize, usize> for Robot {
    fn part_one(&mut self) -> usize {
        let mut pattern = STARTING_PATTERN.to_string();

        self.intructions.iter().fold(0, |total, &ch| {
            let distance = pattern
                .chars()
                .position(|c| c == ch)
                .expect("pattern should have the char");

            if distance == 0 {
                return total + 6;
            }

            let mut chars: Vec<char> = pattern.chars().collect();
            chars.rotate_left(distance);
            pattern = chars.into_iter().collect();

            total + distance
        })
    }
    fn part_two(&mut self) -> usize {
        let mut instructions = self.intructions.clone();
        let mut pattern = STARTING_PATTERN.to_string();
        let mut total = 0;
        while !instructions.is_empty() {
            let current_color = pattern.chars().next().expect("pattern should have at least one char");

            if let Some(pos) = instructions.iter().position(|&c| c == current_color) {
                total += 6;
                instructions.remove(pos);
                continue;
            }

            for clr in pattern.chars().rev() {
                if let Some(pos) = instructions.iter().position(|&char| char == clr) {
                    let distance = pattern.chars().position(|c| c == clr).expect("pattern should have the char");
                    let mut chars: Vec<char> = pattern.chars().collect();

                    chars.rotate_left(distance);
                    pattern = chars.into_iter().collect();
                    total += distance;
                    instructions.remove(pos);

                    break;
                }
            }
        }
        total
    }
}
