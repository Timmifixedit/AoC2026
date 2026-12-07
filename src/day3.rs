use crate::day::{AoCError, Day, Int, Res};
use nalgebra::{DMatrix, Point2};
use std::cmp::min;

struct Square {
    tl: Point2<usize>,
    len: usize,
    rotation: usize,
}

impl Square {
    fn new(tl: Point2<usize>, len: usize, rotation: usize) -> Result<Self, AoCError> {
        if rotation > len - 1 {
            Err(AoCError::LogicError(format!(
                "Square with len {len} must have a rotation < {}",
                len - 1
            )))
        } else {
            Ok(Self { tl, len, rotation })
        }
    }

    fn valid_rect(&self, field: &DMatrix<bool>) -> bool {
        let tr = Point2::new(
            self.tl.x + self.len - self.rotation,
            self.tl.y + self.rotation,
        );
        let br = Point2::new(tr.x - self.rotation, tr.y + self.len - self.rotation);
        let bl = Point2::new(
            self.tl.x - self.rotation,
            self.tl.y + self.len - self.rotation,
        );

        field
            .get((self.tl.y, self.tl.x))
            .cloned()
            .unwrap_or_default()
            && field.get((br.y, br.x)).cloned().unwrap_or_default()
            && field.get((bl.y, bl.x)).cloned().unwrap_or_default()
            && field.get((tr.y, tr.x)).cloned().unwrap_or_default()
    }
}

pub struct Day3 {
    field: DMatrix<bool>,
}

impl Day3 {
    pub fn new(input: &str) -> Result<Self, AoCError> {
        if input.is_empty() {
            return Err(AoCError::ParseError("Input is empty".to_string()));
        }
        let input = input.trim();
        let n_rows = input.lines().count();
        let n_cols = input.lines().find(|_| true).unwrap().len();
        let field = DMatrix::from_row_iterator(
            n_rows,
            n_cols,
            input.chars().filter(|c| *c != '\n').map(|c| c == '#'),
        );

        Ok(Self { field })
    }

    fn test_rect(&self, len: usize, rotation: usize) -> Result<Int, AoCError> {
        use nalgebra::Point2 as P;
        let mut ret = 0;
        for x in (0 + rotation)..self.field.ncols() - len + rotation {
            for y in 0..self.field.nrows() - len {
                let rect = Square::new(P::new(x, y), len, rotation)?;
                ret += rect.valid_rect(&self.field) as Int;
            }
        }
        Ok(ret)
    }
}

impl Day for Day3 {
    fn part_1(&self) -> Res {
        let mut ret = 0;
        for len in 1..min(self.field.ncols(), self.field.nrows()) {
            ret += self.test_rect(len, 0)?;
        }
        Ok(ret.into())
    }

    fn part_2(&self) -> Res {
        let mut ret = 0;
        for len in 1..min(self.field.ncols(), self.field.nrows()) {
            for rotation in 0..len {
                ret += self.test_rect(len, rotation)?;
            }
        }
        Ok(ret.into())
    }
}
