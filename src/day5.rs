use crate::day::{AoCError, Day, Int, Res};
use std::collections::HashSet;

#[derive(Debug)]
enum Instruction {
    Del,
    Append(Int),
    Mul(Int),
    Div(Int),
    Replace(Int, Int),
    Oct,
}

impl Instruction {
    fn apply(&self, mut number: Vec<Int>) -> Int {
        match self {
            Instruction::Del => {
                number.pop();
                to_number(number)
            }
            Instruction::Append(n) => {
                number.push(*n);
                to_number(number)
            }
            Instruction::Mul(n) => {
                let val = to_number(number);
                val * n
            }
            Instruction::Div(n) => {
                let val = to_number(number);
                val / n
            }
            Instruction::Replace(a, b) => {
                if number.is_empty() {
                    number.push(0);
                }
                for x in number.iter_mut() {
                    if *x == *a {
                        *x = *b;
                    }
                }

                to_number(number)
            }
            Instruction::Oct => {
                let mut val = to_number(number);
                number = Vec::new();
                while val > 0 {
                    let quotient = val / 8;
                    let rest = val % 8;
                    number.push(rest);
                    val = quotient;
                }

                to_number(number.into_iter().rev().collect())
            }
        }
    }
    fn parse(string: &str) -> Result<Instruction, AoCError> {
        let digit = |n: &u8| (*n - b'0') as Int;

        match string.as_bytes() {
            [b'[', n @ b'0'..=b'9', b']'] => Ok(Instruction::Append(digit(n))),
            [b'[', b'*', n @ b'0'..=b'9', b']'] => Ok(Instruction::Mul(digit(n))),
            [b'[', b'/', n @ b'0'..=b'9', b']'] => Ok(Instruction::Div(digit(n))),
            [b'[', a @ b'0'..=b'9', b'-', b'>', b @ b'0'..=b'9', b']'] => {
                Ok(Instruction::Replace(digit(a), digit(b)))
            }
            b"[bksp]" => Ok(Instruction::Del),
            b"[oct]" => Ok(Instruction::Oct),
            _ => Err(AoCError::ParseError("no instruction found".to_string())),
        }
    }
}

fn to_number(number: Vec<Int>) -> Int {
    number
        .into_iter()
        .rev()
        .zip(0..)
        .fold(0, |acc, (x, idx)| acc + x * 10i32.pow(idx as u32) as Int)
}

fn to_vec(number: Int) -> Vec<Int> {
    if number == 0 {
        vec![]
    } else {
        number
            .to_string()
            .chars()
            .map(|c| c.to_digit(10).unwrap() as Int)
            .collect()
    }
}

pub struct Day5 {
    instructions: Vec<Instruction>,
}

impl Day5 {
    pub fn new(input: &str) -> Result<Self, AoCError> {
        let instructions = input
            .trim()
            .split_whitespace()
            .map(Instruction::parse)
            .collect::<Result<Vec<Instruction>, AoCError>>()?;
        Ok(Self { instructions })
    }
}

impl Day for Day5 {
    fn part_1(&self) -> Res {
        let mut results = HashSet::new();
        results.insert(0 as Int);
        let mut last = vec![0];
        for _ in 1..=3 {
            let mut new = HashSet::new();
            for i in &self.instructions {
                new.extend(last.iter().map(|&x| i.apply(to_vec(x))));
            }

            last = new
                .iter()
                .filter_map(|x| if results.contains(x) { None } else { Some(*x) })
                .collect();
            results.extend(new);
        }

        Ok(results.into_iter().fold(0, |acc, x| acc + x).into())
    }

    fn part_2(&self) -> Res {
        let mut results = HashSet::new();
        results.insert(0 as Int);
        let mut last = vec![0];
        loop {
            let mut new = HashSet::new();
            for i in &self.instructions {
                new.extend(last.iter().filter_map(|&x| {
                    let res = i.apply(to_vec(x));
                    if to_vec(res).len() > 4 {
                        None
                    } else {
                        Some(res)
                    }
                }));
            }

            last = new
                .iter()
                .filter_map(|x| if results.contains(x) { None } else { Some(*x) })
                .collect();
            if last.is_empty() {
                break;
            }

            results.extend(new);
        }

        Ok(results.into_iter().fold(0, |acc, x| acc + x).into())
    }
}
