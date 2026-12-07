use crate::day::AoCError::LogicError;
use crate::day::{AoCError, Day, Int, Res, Solution};

pub struct Day2 {
    program: String,
}

fn map_char(c: char) -> Result<Int, AoCError> {
    match c {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => Err(LogicError(format!("Invalid char '{}'", c))),
    }
}

fn transition(from: char, to: char) -> Result<Int, AoCError> {
    let from = map_char(from)?;
    let to = map_char(to)?;
    let mut dist = to + 6 - from;
    if dist > 6 {
        dist -= 6;
    }
    Ok(dist)
}

impl Day2 {
    pub fn new(input: &str) -> Result<Self, AoCError> {
        Ok(Self {
            program: input.trim().to_string(),
        })
    }
}

impl Day for Day2 {
    fn part_1(&self) -> Res {
        let mut sum = 0;
        let mut pos = 'r';
        for c in self.program.chars() {
            sum += transition(pos, c)?;
            pos = c;
        }
        Ok(sum.into())
    }

    fn part_2(&self) -> Res {
        let mut occurences = std::iter::repeat(0).take(6).collect::<Vec<Int>>();
        for c in self.program.chars() {
            *occurences.get_mut(map_char(c)? as usize).unwrap() += 1;
        }
        const WP: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

        let mut sum = 0;
        let mut pos = 'r';
        for &dest in WP.iter() {
            let n = *occurences.get(map_char(dest)? as usize).unwrap();
            if n == 0 {
                continue;
            }
            sum += (n - 1) * 6 + transition(pos, dest)?;
            pos = dest;
        }

        Ok(sum.into())
    }
}
