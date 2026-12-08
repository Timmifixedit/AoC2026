use crate::day::{AoCError, Day, Res};

#[derive(Debug)]
pub struct Day8 {
    seed: String,
    offset: usize,
    len: usize,
}

impl Day8 {
    pub fn new(input: &str) -> Result<Self, AoCError> {
        let lines: Vec<&str> = input.trim().lines().collect();
        if lines.len() != 3 {
            return Err(AoCError::ParseError("Expected exactly 3 lines".into()));
        }
        let seed = lines[0]
            .split_whitespace()
            .last()
            .ok_or(AoCError::ParseError("Expected at least one number".into()))?
            .to_string();
        let offset = lines[1]
            .split_whitespace()
            .last()
            .ok_or(AoCError::ParseError("Expected at least one number".into()))?
            .parse::<usize>()?
            - 1;
        let len = lines[2]
            .split_whitespace()
            .last()
            .ok_or(AoCError::ParseError("Expected at least one number".into()))?
            .parse()?;
        Ok(Self { seed, offset, len })
    }
}

fn group_from_start_idx(seed_len: usize, idx: usize) -> usize {
    ((8 * (idx - seed_len) + 1).isqrt() + 1) / 2
}

fn src_idx_from_group_and_pos(group: usize, pos: usize) -> usize {
    if pos >= group {
        panic!("pos must be less than group");
    }

    2 * (group - 1) - pos
}

fn resolve_char(idx: usize, chars: &Vec<char>) -> char {
    if idx < chars.len() {
        chars[idx]
    } else {
        let group = group_from_start_idx(chars.len(), idx);
        let group_start = group * (group - 1) / 2 + chars.len();
        let index_in_group = idx - group_start;
        let src = src_idx_from_group_and_pos(group, index_in_group);
        resolve_char(src, chars)
    }
}

impl Day for Day8 {
    fn part_1(&self) -> Res {
        let target_len = self.offset + self.len;
        let mut base = self.seed.clone();
        for n in 0usize.. {
            if base.len() >= target_len {
                break;
            }

            let new = base[n..2 * n + 1].chars().rev().collect::<String>();
            base.push_str(&new);
        }
        let pw = base[self.offset..self.offset + self.len].to_string();
        Ok(pw.into())
    }

    fn part_2(&self) -> Res {
        let start_index = self.offset + 100000000000000;
        let seed = self.seed.chars().collect::<Vec<_>>();
        let mut pw = Vec::with_capacity(self.len);
        for idx in start_index..start_index + self.len {
            pw.push(resolve_char(idx, &seed));
        }

        Ok(pw.into_iter().collect::<String>().into())
    }
}
