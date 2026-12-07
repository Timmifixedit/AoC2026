use crate::day::{AoCError, Day, Int, Res};
use nalgebra::{Complex, ComplexField, DMatrix};
use regex::Regex;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
enum Position {
    Variable(String),
    Known((i32, i32)),
}

#[derive(Debug, Clone)]
enum Waypoint {
    At(Position),
    RelativeTo((i32, i32), Position),
    Between(Position, Position),
}

pub struct Day7 {
    waypoints: HashMap<String, Waypoint>,
    all_lines: Vec<(String, Waypoint)>,
    names: HashSet<String>,
}

impl Day7 {
    pub fn new(input: &str) -> Result<Self, AoCError> {
        let mut waypoints = HashMap::new();
        let mut all_lines = Vec::new();
        let mut names = HashSet::new();
        let at_re = Regex::new(r"^(\S+) is at ([-+]?\d+),([+-]?\d+)$").unwrap();
        let from_re = Regex::new(r"^(\S+) is ([+-]?\d+),([+-]?\d+) from (\S+)$").unwrap();
        let between_re = Regex::new(r"^(\S+) is between (\S+) and (\S+)$").unwrap();

        for line in input.trim().lines() {
            if let Some(caps) = at_re.captures(line) {
                let name = caps[1].to_string();
                let x: i32 = caps[2].parse()?;
                let y: i32 = caps[3].parse()?;
                let wp = Waypoint::At(Position::Known((x, y)));
                waypoints.insert(name.clone(), wp.clone());
                names.insert(name.clone());
                all_lines.push((name, wp));
            } else if let Some(caps) = from_re.captures(line) {
                let name = caps[1].to_string();
                let dx: i32 = caps[2].parse()?;
                let dy: i32 = caps[3].parse()?;
                let ref_name = caps[4].to_string();
                let wp = Waypoint::RelativeTo((dx, dy), Position::Variable(ref_name.clone()));
                names.insert(name.clone());
                names.insert(ref_name);
                waypoints.insert(name.clone(), wp.clone());
                all_lines.push((name, wp));
            } else if let Some(caps) = between_re.captures(line) {
                let name = caps[1].to_string();
                let p1 = caps[2].to_string();
                let p2 = caps[3].to_string();
                let wp = Waypoint::Between(
                    Position::Variable(p1.clone()),
                    Position::Variable(p2.clone()),
                );
                names.insert(name.clone());
                names.insert(p1);
                names.insert(p2);
                waypoints.insert(name.clone(), wp.clone());
                all_lines.push((name, wp));
            } else {
                return Err(AoCError::ParseError(format!(
                    "Unrecognized line format: {line}"
                )));
            }
        }

        Ok(Self {
            waypoints,
            all_lines,
            names,
        })
    }

    fn resolve(&self, waypoint: &Waypoint) -> Result<(i32, i32), AoCError> {
        let resolve_position = |pos: &Position| match pos {
            Position::Variable(name) => {
                let waypoint = self
                    .waypoints
                    .get(name)
                    .ok_or(AoCError::LogicError(format!("Unknown waypoint: {}", name)))?;
                Ok(self.resolve(waypoint)?)
            }
            Position::Known(pos) => Ok(pos.clone()),
        };

        match waypoint {
            Waypoint::At(pos) => resolve_position(pos),
            Waypoint::RelativeTo(offset, pos) => {
                let (x, y) = resolve_position(pos)?;
                Ok((x + offset.0, y + offset.1))
            }
            Waypoint::Between(a, b) => {
                let (x1, y1) = resolve_position(a)?;
                let (x2, y2) = resolve_position(b)?;
                Ok(((x1 + x2) / 2, (y1 + y2) / 2))
            }
        }
    }
}
fn gauss(mut mat: DMatrix<Complex<f64>>) -> (DMatrix<Complex<f64>>, Vec<usize>) {
    let rows = mat.nrows();
    let cols = mat.ncols() - 1;
    let mut pivots = Vec::new();

    for col in 0..cols {
        let row = pivots.len();
        if row == rows {
            break;
        }
        let mut max_row = row;
        for k in row + 1..rows {
            if mat[(k, col)].abs() > mat[(max_row, col)].abs() {
                max_row = k;
            }
        }
        if mat[(max_row, col)].abs() < 1e-10 {
            continue;
        }
        mat.swap_rows(row, max_row);

        let div = mat[(row, col)];
        for j in 0..mat.ncols() {
            mat[(row, j)] /= div;
        }

        for k in 0..rows {
            if k != row {
                let factor = mat[(k, col)];
                for j in 0..mat.ncols() {
                    let decrement = factor * mat[(row, j)];
                    mat[(k, j)] -= decrement;
                }
            }
        }
        pivots.push(col);
    }
    (mat, pivots)
}

impl Day for Day7 {
    fn part_1(&self) -> Res {
        let shovel = self.waypoints.get("SHOVEL").ok_or(AoCError::LogicError(
            "SHOVEL waypoint not found".to_string(),
        ))?;
        let coords = self.resolve(shovel)?;
        Ok((coords.0 as Int, coords.1 as Int).into())
    }

    fn part_2(&self) -> Res {
        let mut equations =
            DMatrix::<Complex<f64>>::zeros(self.all_lines.len(), self.names.len() + 1);
        let mut names = self.names.iter().cloned().collect::<Vec<_>>();
        names.sort();
        let vars = names
            .into_iter()
            .enumerate()
            .map(|(i, var)| (var, i))
            .collect::<HashMap<_, _>>();
        let last_col = equations.ncols() - 1;
        for (row, (var, eq)) in self.all_lines.iter().enumerate() {
            match eq {
                Waypoint::At(pos) => {
                    if let Position::Known((x, y)) = pos {
                        equations[(row, vars[var])] = 1.0.into();
                        equations[(row, last_col)] = Complex::new(*x as f64, *y as f64);
                    }
                }
                Waypoint::RelativeTo((x, y), other) => {
                    if let Position::Variable(name) = other {
                        equations[(row, vars[var])] += 1.0;
                        equations[(row, vars[name])] -= 1.0;
                        equations[(row, last_col)] = Complex::new(*x as f64, *y as f64);
                    }
                }
                Waypoint::Between(a, b) => match (a, b) {
                    (Position::Variable(a), Position::Variable(b)) => {
                        equations[(row, vars[var])] += 1.0;
                        equations[(row, vars[a])] -= 0.5;
                        equations[(row, vars[b])] -= 0.5;
                        equations[(row, last_col)] = 0.0.into();
                    }
                    _ => {}
                },
            }
        }
        let (solved, pivots) = gauss(equations.clone());
        let num_vars = vars.len();
        let mut solutions = vec![Complex::<f64>::new(0.0, 0.0); num_vars];
        for (row, &col) in pivots.iter().enumerate() {
            solutions[col] = solved[(row, last_col)];
        }

        let target_name = "X";
        let target_idx = *vars
            .get(target_name)
            .ok_or(AoCError::LogicError(format!("{} not found", target_name)))?;
        let pos = solutions[target_idx];
        Ok((pos.re.round() as Int, pos.im.round() as Int).into())
    }
}
