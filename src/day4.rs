use crate::day::{AoCError, Day, Int, Res};
use std::cmp::{max, min};
use std::collections::HashSet;

pub struct Day4 {
    barcodes: Vec<String>,
}

#[derive(Debug)]
struct Pattern {
    colors: Vec<char>,
}

impl Pattern {
    fn new(len: usize) -> Pattern {
        Self {
            colors: std::iter::repeat('?').take(len).collect(),
        }
    }

    fn len(&self) -> usize {
        self.colors.len()
    }

    fn adapt(&mut self, target: &str) -> bool {
        if target.len() > self.colors.len() {
            return false;
        }

        for (c, t) in self.colors.iter_mut().zip(target.chars()) {
            if *c == '?' && t != '?' {
                *c = t;
            } else if t != '?' && *c != t {
                return false;
            }
        }

        true
    }

    fn matches(mut self, barcode: &str) -> bool {
        for idx in 0..=(barcode.len() / self.len()) {
            let slice = &barcode[idx * self.len()..min((idx + 1) * self.len(), barcode.len())];
            if !self.adapt(slice) {
                return false;
            }
        }

        true
    }
}

fn min_len(a: &str) -> usize {
    let uniq = a.chars().collect::<HashSet<char>>();
    max(1, uniq.len() - uniq.contains(&'?') as usize)
}

impl Day4 {
    pub fn new(input: &str) -> Self {
        Self {
            barcodes: input
                .trim()
                .lines()
                .map(|l| l.to_string())
                .collect::<Vec<_>>(),
        }
    }
}

impl Day for Day4 {
    fn part_1(&self) -> Res {
        let mut sum = 0;
        for barcode in &self.barcodes {
            let min_len = min_len(&barcode);
            for len in min_len..=barcode.len() {
                let pattern = Pattern::new(len);
                if pattern.matches(&barcode) {
                    sum += len as Int;
                    break;
                }
            }
        }

        Ok(sum.into())
    }

    fn part_2(&self) -> Res {
        let barcode = self.barcodes.join("");
        let min_len = min_len(&barcode);
        for len in min_len..=barcode.len() {
            let pattern = Pattern::new(len);
            if pattern.matches(&barcode) {
                return Ok((len as Int).into());
            }
        }

        Err(AoCError::LogicError(
            "No matching pattern found.".to_string(),
        ))
    }
}
