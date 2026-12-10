use std::fmt::{Display, Formatter};
use crate::day::AoCError::{DayError, DayNotImplemented};
use crate::day1::Day1;
use std::num::{NonZero, ParseIntError};
use thiserror::Error;
use crate::day10::Day10;
use crate::day2::Day2;
use crate::day3::Day3;
use crate::day4::Day4;
use crate::day5::Day5;
use crate::day6::Day6;
use crate::day7::Day7;
use crate::day8::Day8;
use crate::day9::Day9;

const INPUTS: &[&'static str] = &[
    include_str!("../inputs/day1.txt"),
    include_str!("../inputs/day2.txt"),
    include_str!("../inputs/day3.txt"),
    include_str!("../inputs/day4.txt"),
    include_str!("../inputs/day5.txt"),
    include_str!("../inputs/day6.txt"),
    include_str!("../inputs/day7.txt"),
    include_str!("../inputs/day8.txt"),
    include_str!("../inputs/day9.txt"),
    include_str!("../inputs/day10.txt"),
];
const TEST_INPUTS: &[&'static str] = &[
    include_str!("../tests/day1.txt"),
    include_str!("../tests/day2.txt"),
    include_str!("../tests/day3.txt"),
    include_str!("../tests/day4.txt"),
    include_str!("../tests/day5.txt"),
    include_str!("../tests/day6.txt"),
    include_str!("../tests/day7.txt"),
    include_str!("../tests/day8.txt"),
    include_str!("../tests/day9.txt"),
    include_str!("../tests/day10.txt"),
];

const fn min(a: usize, b: usize) -> usize {
    if a < b { a } else { b }
}

const N_DAYS: usize = min(INPUTS.len(), TEST_INPUTS.len());

#[derive(Error, Debug)]
pub enum AoCError {
    #[error("Parse error: {0}")]
    ParseError(String),
    #[error("Invalid day {0}. Must be in [1, {N_DAYS}]")]
    DayError(u8),
    #[error("Day {0} not implemented yet")]
    DayNotImplemented(u8),
    #[error("Logic error: {0}")]
    LogicError(String)
}

impl From<ParseIntError> for AoCError {
    fn from(value: ParseIntError) -> Self {
        Self::ParseError(value.to_string())
    }
}

pub type Int = u64;

pub enum Solution {
    Int(Int),
    Point(Int, Int),
    String(String)
}

impl From<Int> for Solution {
    fn from(value: Int) -> Self {
        Self::Int(value)
    }
}

impl From<(Int, Int)> for Solution {
    fn from(value: (Int, Int)) -> Self {
        Self::Point(value.0, value.1)
    }
}

impl From<String> for Solution {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl Display for Solution {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Solution::Int(i) => write!(f, "{}", i),
            Solution::Point(x, y) => write!(f, "({}, {})", x, y),
            Solution::String(s) => write!(f, "{}", s),
        }
    }
}

pub type Res = Result<Solution, AoCError>;

pub trait Day {
    fn part_1(&self) -> Res;
    fn part_2(&self) -> Res;
}

pub fn instantiate(day: NonZero<u8>, test_instance: bool) -> Result<Box<dyn Day>, AoCError> {
    let day = day.get();
    let day_idx = (day - 1) as usize;
    if day_idx >= INPUTS.len() {
        return Err(DayError(day));
    }

    let data = if test_instance {
        TEST_INPUTS[day_idx]
    } else {
        INPUTS[day_idx]
    };

    match day {
        1 => Ok(Box::new(Day1::new(data)?)),
        2 => Ok(Box::new(Day2::new(data)?)),
        3 => Ok(Box::new(Day3::new(data)?)),
        4 => Ok(Box::new(Day4::new(data))),
        5 => Ok(Box::new(Day5::new(data)?)),
        6 => Ok(Box::new(Day6::new(data)?)),
        7 => Ok(Box::new(Day7::new(data)?)),
        8 => Ok(Box::new(Day8::new(data)?)),
        9 => Ok(Box::new(Day9::new(data)?)),
        10 => Ok(Box::new(Day10::new(data))),
        _ => Err(DayNotImplemented(day)),
    }
}
