use crate::day::{AoCError, Day, Int, Res};
use nalgebra::{Rotation2, Vector2};
use std::collections::{HashMap, HashSet};

pub struct Day6 {
    connections: HashMap<Int, HashSet<Int>>,
}

impl Day6 {
    pub fn new(input: &str) -> Result<Self, AoCError> {
        let mut connections = HashMap::new();
        for (idx, line) in input.trim().lines().enumerate() {
            let (source, destinations) = line
                .split_once('-')
                .ok_or(AoCError::ParseError(format!("wrong format in line {idx}")))?;
            let source = source.parse()?;
            let destinations = destinations
                .split(',')
                .map(|s| s.parse::<Int>().map_err(|e| e.into()))
                .collect::<Result<Vec<Int>, AoCError>>()?;
            for dest in destinations {
                connections
                    .entry(source)
                    .or_insert_with(HashSet::new)
                    .insert(dest);
                connections
                    .entry(dest)
                    .or_insert_with(HashSet::new)
                    .insert(source);
            }
        }

        Ok(Self { connections })
    }

    fn find_corners_and_edges(&self) -> Result<([Int; 4], HashSet<Int>), AoCError> {
        let mut corners = [0; 4];
        let mut corner_idx = 0;
        let mut edges = HashSet::new();
        for (src, destinations) in &self.connections {
            let num_neighbors = destinations.len();
            if num_neighbors == 2 {
                if corner_idx < 4 {
                    corners[corner_idx] = *src;
                    corner_idx += 1;
                } else {
                    return Err(AoCError::LogicError("Too many corners".to_string()));
                }
            } else if num_neighbors == 3 {
                edges.insert(*src);
            }
        }

        if corner_idx != 4 {
            return Err(AoCError::LogicError("Not enough corners".to_string()));
        }

        Ok((corners, edges))
    }

    fn construct_top_edge(
        &self,
        corners: &[Int; 4],
        edges: &HashSet<Int>,
    ) -> Result<Vec<Int>, AoCError> {
        let mut current_light = corners[0];
        let mut top_edge = vec![current_light];
        loop {
            let mut found = false;
            for &n in &self.connections[&current_light] {
                if edges.contains(&n) && (top_edge.len() == 1 || top_edge[top_edge.len() - 2] != n)
                {
                    top_edge.push(n);
                    current_light = n;
                    found = true;
                    break;
                }
            }

            if !found {
                let other_corner = corners
                    .iter()
                    .find(|&c| {
                        c != top_edge.first().unwrap()
                            && self.connections[&current_light].contains(&c)
                    })
                    .ok_or(AoCError::LogicError("No other corner found".to_string()))?;
                top_edge.push(*other_corner);
                break;
            }
        }

        Ok(top_edge)
    }

    fn construct_row(
        &self,
        previous_row: &[Int],
        assigned: &mut HashSet<Int>,
    ) -> Result<Vec<Int>, AoCError> {
        let mut ret = Vec::with_capacity(previous_row.len());
        for curr in previous_row {
            let neighbor = *self.connections[curr]
                .iter()
                .find(|&n| !assigned.contains(n))
                .ok_or(AoCError::LogicError("No neighbor found".to_string()))?;
            assigned.insert(neighbor);
            ret.push(neighbor);
        }
        Ok(ret)
    }

    fn construct_grid(&self) -> Result<Vec<Vec<Int>>, AoCError> {
        let (corners, edges) = self.find_corners_and_edges()?;
        let mut grid = vec![self.construct_top_edge(&corners, &edges)?];
        let mut assigned: HashSet<Int> = grid[0].iter().copied().collect();
        while assigned.len() < self.connections.len() {
            let row = self.construct_row(grid.iter().last().unwrap(), &mut assigned)?;
            grid.push(row);
        }

        Ok(grid)
    }
}

fn get_anchors_and_target(
    grid: &[Vec<Int>],
    target: Int,
) -> Result<([Vector2<f64>; 3], Vector2<f64>), AoCError> {
    let mut anchor_coords = [Vector2::new(0.0, 0.0); 3];
    let mut target_coords = Vector2::new(0.0, 0.0);
    let mut n_found = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, val) in row.iter().enumerate() {
            if *val <= 3 {
                anchor_coords[(*val - 1) as usize] = Vector2::new(x as f64, y as f64);
                n_found += 1;
            }

            if *val == target {
                target_coords = Vector2::new(x as f64, y as f64);
                n_found += 1;
            }

            if n_found == 4 {
                return Ok((anchor_coords, target_coords));
            }
        }
    }

    Err(AoCError::LogicError(
        "Could not find target or anchors".to_string(),
    ))
}

fn angle(src: &Vector2<f64>, dest: &Vector2<f64>) -> f64 {
    let d = dest - src;
    let angle = d.y.atan2(d.x);
    if angle < 0.0 {
        angle + 2.0 * std::f64::consts::PI
    } else {
        angle
    }
}

fn get_angles(anchors: &[Vector2<f64>; 3], target: &[Vector2<f64>; 3]) -> (f64, f64, f64, f64) {
    let angle12 = angle(&anchors[0], &anchors[1]);
    let angle13 = angle(&anchors[0], &anchors[2]);
    let target_angle12 = angle(&target[0], &target[1]);
    let target_angle13 = angle(&target[0], &target[2]);
    let diff = angle12 - angle13;
    let target_diff = target_angle12 - target_angle13;
    (angle12, target_angle12, diff, target_diff)
}

impl Day for Day6 {
    fn part_1(&self) -> Res {
        let grid = self.construct_grid()?;
        Ok(grid[grid.len() / 2][grid[0].len() / 2].into())
    }

    fn part_2(&self) -> Res {
        let grid = self.construct_grid()?;
        const TARGET_LIGHT: Int = 2026;
        const REAL_COORDS: [Vector2<f64>; 3] = [
            Vector2::new(47., 30.),
            Vector2::new(29., 59.),
            Vector2::new(56., 35.),
        ];
        let (anchors, target) = get_anchors_and_target(&grid, TARGET_LIGHT)?;
        let (angle, target_angle, _, _) = get_angles(&anchors, &REAL_COORDS);
        let rotation = target_angle - angle;
        println!("rotation: {}", rotation.to_degrees());
        let rot = Rotation2::new(rotation);
        let translation = REAL_COORDS[0] - rot * anchors[0];
        let target_coords = rot * target + translation;
        println!("target_coords: {:?}", target_coords);
        let point = (target_coords.x as Int, target_coords.y as Int);
        Ok(point.into())
    }
}
