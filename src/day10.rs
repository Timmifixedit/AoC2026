use crate::day::{AoCError, Day, Int, Res};
use nalgebra::DMatrix;
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};
use std::rc::Rc;

pub struct Day10 {
    fields: Vec<DMatrix<char>>,
}

impl Day10 {
    pub fn new(input: &str) -> Self {
        let mut buffer = Vec::new();
        let mut width = 0;
        let mut height = 0;
        let mut fields = Vec::new();
        for line in input.trim().lines() {
            if line.is_empty() {
                let b = std::mem::take(&mut buffer);
                fields.push(DMatrix::<char>::from_row_iterator(
                    height,
                    width,
                    b.into_iter(),
                ));
                height = 0;
            } else {
                height += 1;
                width = line.len();
                buffer.extend(line.chars());
            }
        }

        let b = std::mem::take(&mut buffer);
        fields.push(DMatrix::<char>::from_row_iterator(
            height,
            width,
            b.into_iter(),
        ));

        Self { fields }
    }
}

fn adjacent_candidates(grid: &DMatrix<char>, pos: &(usize, usize)) -> [Option<(usize, usize)>; 4] {
    let above = pos.0.checked_sub(1).map(|y| (y, pos.1));
    let below = if pos.0 < grid.nrows() - 1 {
        Some((pos.0 + 1, pos.1))
    } else {
        None
    };
    let left = pos.1.checked_sub(1).map(|x| (pos.0, x));
    let right = if pos.1 < grid.ncols() - 1 {
        Some((pos.0, pos.1 + 1))
    } else {
        None
    };

    [
        above.and_then(|pos| if grid[pos] != '#' { Some(pos) } else { None }),
        below.and_then(|pos| if grid[pos] != '#' { Some(pos) } else { None }),
        left.and_then(|pos| if grid[pos] != '#' { Some(pos) } else { None }),
        right.and_then(|pos| if grid[pos] != '#' { Some(pos) } else { None }),
    ]
}

fn adjacent(grid: &DMatrix<char>, pos: &(usize, usize)) -> Vec<(usize, usize)> {
    adjacent_candidates(grid, pos)
        .into_iter()
        .flatten()
        .collect()
}

#[derive(Debug, Clone)]
struct SearchNode<T> {
    state: T,
    parent: Option<Rc<SearchNode<T>>>,
    g_value: usize,
    f_value: usize,
}

impl<T> PartialEq<Self> for SearchNode<T> {
    fn eq(&self, other: &Self) -> bool {
        self.f_value == other.f_value
    }
}

impl<T> PartialOrd for SearchNode<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.f_value.partial_cmp(&other.f_value)
    }
}

impl<T> Eq for SearchNode<T> {}

impl<T> Ord for SearchNode<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}

impl<T: Hash> SearchNode<T> {
    fn descendent_of(parent: Option<Rc<SearchNode<T>>>, state: T, h_value: usize) -> Reverse<Self> {
        let g_value = parent.as_ref().map(|p| p.g_value + 1).unwrap_or(0);
        Reverse(Self {
            state,
            parent,
            g_value,
            f_value: g_value + h_value,
        })
    }
}

impl<T: Hash> Hash for SearchNode<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.state.hash(state);
    }
}

fn a_star<T, H, E, C>(start: &T, goal: &T, expand: E, h: H) -> Option<SearchNode<T>>
where
    T: PartialEq + Hash + Eq + Clone,
    C: IntoIterator<Item = T>,
    E: Fn(&T) -> C,
    H: Fn(&T, &T) -> usize,
{
    let mut open = BinaryHeap::new();
    open.push(SearchNode::descendent_of(None, start.clone(), 0));
    let mut visited = HashSet::new();
    while !open.is_empty() {
        let curr = open.pop().unwrap();
        if curr.0.state == *goal {
            return Some(curr.0);
        }

        if !visited.insert(curr.0.state.clone()) {
            continue;
        }
        let neighbors = expand(&curr.0.state);
        for n in neighbors {
            if visited.contains(&n) {
                continue;
            }

            let h_value = h(&n, goal);
            open.push(SearchNode::descendent_of(
                Some(Rc::new(curr.0.clone())),
                n,
                h_value,
            ));
        }
    }

    None
}

fn reconstruct_path<T: Clone>(curr: &SearchNode<T>) -> Vec<T> {
    let mut path = vec![curr.state.clone()];
    let mut curr = curr;
    while let Some(parent) = &curr.parent {
        path.push(parent.state.clone());
        curr = parent;
    }
    path.reverse();
    path
}

/// Assumes vertically separated regions
fn get_robot_goal_pairs(grid: &DMatrix<char>) -> Vec<((usize, usize), (usize, usize))> {
    let mut ret = vec![];
    let mut pos_robot = None;
    let mut pos_goal = None;
    for col in 0..grid.ncols() {
        for row in 0..grid.nrows() {
            match grid[(row, col)] {
                '@' => pos_robot = Some((row, col)),
                'S' => pos_goal = Some((row, col)),
                _ => continue,
            }

            if pos_robot.is_some() && pos_goal.is_some() {
                ret.push((pos_robot.take().unwrap(), pos_goal.take().unwrap()));
            }
        }
    }

    ret
}

fn manhattan(pos1: &(usize, usize), pos2: &(usize, usize)) -> usize {
    (pos1.0 as isize - pos2.0 as isize).abs() as usize
        + (pos1.1 as isize - pos2.1 as isize).abs() as usize
}

fn max_manhattan(pos1: &MultiPos, pos2: &MultiPos) -> usize {
    pos1.0
        .iter()
        .zip(pos2.0.iter())
        .map(|(p1, p2)| manhattan(p1, p2))
        .max()
        .unwrap()
}

#[derive(PartialEq, Eq, Hash, Clone)]
struct MultiPos(Vec<(usize, usize)>);

fn expand_multi(grid: &DMatrix<char>, pos: &MultiPos) -> [MultiPos; 4] {
    let candidates = pos
        .0
        .iter()
        .map(|p| adjacent_candidates(grid, p).map(|c| c.unwrap_or(*p)))
        .collect::<Vec<_>>();

    [
        MultiPos(candidates.iter().map(|cdts| cdts[0]).collect()),
        MultiPos(candidates.iter().map(|cdts| cdts[1]).collect()),
        MultiPos(candidates.iter().map(|cdts| cdts[2]).collect()),
        MultiPos(candidates.iter().map(|cdts| cdts[3]).collect()),
    ]
}

fn precompute_distances(grid: &DMatrix<char>, goals: &MultiPos) -> DMatrix<i64> {
    let mut distances = DMatrix::from_iterator(
        grid.nrows(),
        grid.ncols(),
        grid.iter().map(|c| if *c == '#' { -1 } else { -2 }),
    );
    for goal in &goals.0 {
        let mut to_explore = VecDeque::new();
        to_explore.push_back(*goal);
        distances[*goal] = 0;
        while let Some(current) = to_explore.pop_front() {
            for neighbor in adjacent(grid, &current) {
                if distances[neighbor] == -2 {
                    distances[neighbor] = distances[current] + 1;
                    to_explore.push_back(neighbor);
                }
            }
        }
    }

    distances
}

impl Day for Day10 {
    fn part_1(&self) -> Res {
        let mut product = 1;
        for (n, grid) in self.fields.iter().enumerate() {
            let robot_pairs = get_robot_goal_pairs(&grid);
            let mut sum = 0;
            for (robot, goal) in robot_pairs {
                let node = a_star(&robot, &goal, |pos| adjacent(grid, pos), manhattan).ok_or(
                    AoCError::LogicError(format!(
                        "No path found for robot at {robot:?} and goal {goal:?} in field {n}"
                    )),
                )?;
                let path = reconstruct_path(&node);
                sum += path.len() - 1;
            }
            product *= sum as Int;
        }

        Ok(product.into())
    }

    fn part_2(&self) -> Res {
        let mut product = 1;
        for (n, grid) in self.fields.iter().enumerate() {
            let mut robots = Vec::new();
            let mut goals = Vec::new();
            for (robot, goal) in get_robot_goal_pairs(&grid) {
                robots.push(robot);
                goals.push(goal);
            }

            let robots = MultiPos(robots);
            let goals = MultiPos(goals);
            let h_matrix = precompute_distances(&grid, &goals);
            let node = a_star(
                &robots,
                &goals,
                |state| expand_multi(&grid, state),
                |curr, _goal| curr.0.iter().map(|robot| h_matrix[*robot]).max().unwrap() as usize,
            )
            .ok_or(AoCError::LogicError(format!(
                "No broadcast pattern found for grid {n}"
            )))?;
            let path = reconstruct_path(&node);
            println!("len {}", path.len());
            product *= (path.len() - 1) as Int;
        }

        Ok(product.into())
    }
}
