use std::collections::HashSet;

use crate::day::Solution;

#[derive(Debug, PartialEq, Eq, Hash)]
pub enum Operation {
    Append,
    Multiply,
    Divide,
    Replace,
    Octal,
    Backspace,
}

pub struct FancyMicrowave {
    pub buttons: Vec<(Operation, Option<(i32, i32)>)>,
}

impl FancyMicrowave {
    pub fn new(input: &'static str) -> Self {
        let mut buttons = Vec::new();

        input.split_whitespace().for_each(|button| {
            let button = button.trim_matches(|c| c == '[' || c == ']');
            if let Some(rest) = button.strip_prefix('*') {
                buttons.push((
                    Operation::Multiply,
                    rest.parse::<i32>().ok().map(|n| (n, 0)),
                ));
            } else if let Some(rest) = button.strip_prefix('/') {
                buttons.push((Operation::Divide, rest.parse::<i32>().ok().map(|n| (n, 0))));
            } else if button.starts_with("oct") {
                buttons.push((Operation::Octal, None));
            } else if button.starts_with("bksp") {
                buttons.push((Operation::Backspace, None));
            } else if button.contains("->") {
                let parts: Vec<&str> = button.split("->").collect();
                if let Ok(from) = parts[0].parse::<i32>() {
                    if let Ok(to) = parts[1].parse::<i32>() {
                        buttons.push((Operation::Replace, Some((from, to))));
                    }
                }
            } else if let Ok(num) = button.parse::<i32>() {
                buttons.push((Operation::Append, Some((num, 0))));
            }
        });

        Self { buttons }
    }
}

fn apply_operation(current_value: &i32, operation: &Operation, value: Option<(i32, i32)>) -> i32 {
    match operation {
        Operation::Append => {
            if let Some((digit, _)) = value {
                if current_value == &0 {
                    digit
                } else {
                    let string_value = current_value.to_string();
                    format!("{string_value}{digit}")
                        .parse::<i32>()
                        .expect("Should be able to parse the new value")
                }
            } else {
                *current_value
            }
        }
        Operation::Multiply => {
            if let Some((factor, _)) = value {
                current_value * factor
            } else {
                *current_value
            }
        }
        Operation::Divide => {
            if let Some((divisor, _)) = value {
                current_value / divisor
            } else {
                *current_value
            }
        }
        Operation::Replace => {
            if let Some((from, to)) = value {
                let string_value = current_value
                    .to_string()
                    .replace(&from.to_string(), &to.to_string());
                string_value
                    .parse::<i32>()
                    .expect("Should be able to parse the new value")
            } else {
                *current_value
            }
        }
        Operation::Octal => {
            let octal_digits = format!("{current_value:o}");
            octal_digits.parse().expect("octal digits should parse")
        }
        Operation::Backspace => {
            let string_value = current_value.to_string();
            if string_value.len() > 1 {
                let new_value = &string_value[..string_value.len() - 1];
                new_value
                    .parse::<i32>()
                    .expect("Should be able to parse the new value")
            } else {
                0
            }
        }
    }
}

impl Solution<i32, i32> for FancyMicrowave {
    fn part_one(&mut self) -> i32 {
        let mut seen = HashSet::from([0]);
        let mut current = vec![0];
        for _ in 0..3 {
            let mut next = Vec::new();
            for value in &current {
                for (op, button_value) in &self.buttons {
                    let new_value = apply_operation(value, op, *button_value);
                    if seen.insert(new_value) {
                        next.push(new_value);
                    }
                }
            }
            current = next;
        }
        seen.iter().sum()
    }
    fn part_two(&mut self) -> i32 {
        let mut seen = HashSet::from([0]);
        let mut current = vec![0];
        loop {
            let mut next = Vec::new();
            for value in &current {
                for (op, button_value) in &self.buttons {
                    let new_value = apply_operation(value, op, *button_value);
                    if new_value < 10000 && seen.insert(new_value) {
                        next.push(new_value);
                    }
                }
            }

            if next.is_empty() {
                break;
            }

            current = next;
        }
        seen.iter().sum()
    }
}
