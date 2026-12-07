use crate::day::AoCError::LogicError;
use crate::day::{AoCError, Day, Int, Res};
use std::collections::HashMap;

pub struct Day1 {
    number_of_ids: Vec<(Int, Int)>,
}

impl Day1 {
    pub fn new(input: &str) -> Result<Self, AoCError> {
        let mut number_of_ids = HashMap::new();
        for line in input.trim().lines() {
            let number: Int = line.parse()?;
            number_of_ids
                .entry(number)
                .and_modify(|e| *e += 1)
                .or_insert(1);
        }

        let mut number_of_ids = number_of_ids.into_iter().collect::<Vec<_>>();
        number_of_ids.sort_by_key(|(_, b)| *b);
        Ok(Self { number_of_ids })
    }
}

impl Day for Day1 {
    fn part_1(&self) -> Res {
        if self.number_of_ids.len() < 3 {
            return Err(LogicError("Expected at least three ids".to_string()));
        }

        Ok(self
            .number_of_ids
            .iter()
            .rev()
            .take(3)
            .map(|(a, _)| *a)
            .fold(1, |acc, id| acc * id).into())
    }

    fn part_2(&self) -> Res {
        if self.number_of_ids.len() < 3 {
            return Err(LogicError("Expected at least three ids".to_string()));
        }

        Ok(self
            .number_of_ids
            .iter()
            .take(3)
            .map(|(a, _)| *a)
            .fold(1, |acc, id| acc * id).into())
    }
}
