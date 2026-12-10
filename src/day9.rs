use crate::day::{AoCError, Day, Int, Res};
use nalgebra::DMatrix;
use std::collections::HashSet;

pub struct Day9 {
    grid: DMatrix<char>,
}

impl Day9 {
    pub fn new(input: &str) -> Result<Self, AoCError> {
        let input = input.trim();
        let n_cols = input
            .lines()
            .find(|_| true)
            .ok_or(AoCError::ParseError("No lines".into()))?
            .len();
        let n_rows = input.lines().count();
        let grid = DMatrix::from_row_iterator(n_rows, n_cols, input.chars().filter(|&c| c != '\n'));
        Ok(Self { grid })
    }
}

fn above(_grid: &DMatrix<char>, pos: &(usize, usize)) -> Option<(usize, usize)> {
    if pos.0 > 0 {
        Some((pos.0 - 1, pos.1))
    } else {
        None
    }
}

fn right(grid: &DMatrix<char>, pos: &(usize, usize)) -> Option<(usize, usize)> {
    if pos.1 < grid.ncols() - 1 {
        Some((pos.0, pos.1 + 1))
    } else {
        None
    }
}

fn below(grid: &DMatrix<char>, pos: &(usize, usize)) -> Option<(usize, usize)> {
    if pos.0 < grid.nrows() - 1 {
        Some((pos.0 + 1, pos.1))
    } else {
        None
    }
}

fn left(_grid: &DMatrix<char>, pos: &(usize, usize)) -> Option<(usize, usize)> {
    if pos.1 > 0 {
        Some((pos.0, pos.1 - 1))
    } else {
        None
    }
}

fn get_neighbors(grid: &DMatrix<char>, pos: (usize, usize)) -> (char, char, char, char) {
    let above = above(grid, &pos).map_or('#', |p| grid[p]);
    let right = right(grid, &pos).map_or('#', |p| grid[p]);
    let below = below(grid, &pos).map_or('#', |p| grid[p]);
    let left = left(grid, &pos).map_or('#', |p| grid[p]);
    (left, right, above, below)
}

fn left_blocked(c: char) -> bool {
    matches!(c, '#' | '|' | '7' | 'J')
}

fn right_blocked(c: char) -> bool {
    matches!(c, '#' | '|' | 'F' | 'L')
}

fn above_blocked(c: char) -> bool {
    matches!(c, '#' | '-' | 'L' | 'J')
}

fn below_blocked(c: char) -> bool {
    matches!(c, '#' | '-' | 'F' | '7')
}

fn is_failure(grid: &DMatrix<char>, pos: (usize, usize)) -> bool {
    let tile = grid.get(pos);
    if tile.is_none_or(|c| *c == '#') {
        return false;
    }

    let tile = *tile.unwrap();
    let (left, right, above, below) = get_neighbors(grid, pos);
    let left_blocked = left_blocked(left);
    let right_blocked = right_blocked(right);
    let above_blocked = above_blocked(above);
    let below_blocked = below_blocked(below);

    let bad_connection = (tile == '-' && (left_blocked || right_blocked))
        || (tile == '|' && (above_blocked || below_blocked))
        || (tile == 'F' && (right_blocked || below_blocked))
        || (tile == '7' && (left_blocked || below_blocked))
        || (tile == 'J' && (left_blocked || above_blocked))
        || (tile == 'L' && (right_blocked || above_blocked));

    let num_blocked: u32 =
        left_blocked as u32 + right_blocked as u32 + above_blocked as u32 + below_blocked as u32;
    bad_connection || num_blocked >= 3
}

fn is_inconsistent(grid: &DMatrix<char>) -> bool {
    for row in 0..grid.nrows() {
        for col in 0..grid.ncols() {
            if is_failure(grid, (row, col)) {
                return true;
            }
        }
    }

    false
}

fn deduce_tile(grid: &DMatrix<char>, pos: (usize, usize)) -> Option<char> {
    if grid.get(pos).is_none_or(|c| *c != '.') {
        return None;
    }

    match get_neighbors(grid, pos) {
        (_, '-' | '7' | 'J', _, '|' | 'L' | 'J') // corner needed because no T-shape allowed
        | ('#' | '|' | '7' | 'J', _, '#' | '-' | 'J' | 'L', _) => Some('F'),
        ('-' | 'F' | 'L', _, _, '|' | 'L' | 'J')
        | (_, '#' | '|' | 'L' | 'F', '#' | '-' | 'L' | 'J', _) => Some('7'),
        ('-' | 'F' | 'L', _, '|' | 'F' | '7', _)
        | (_, '#' | '|' | 'F' | 'L', _, '#' | '-' | 'F' | '7') => Some('J'),
        (_, '-' | '7' | 'J', '|' | 'F' | '7', _)
        | ('#' | '|' | '7' | 'J', _, _, '#' | '-' | 'F' | '7') => Some('L'),
        (_, _, '#' | '-' | 'J' | 'L', '#' | '-' | 'F' | '7')
        | ('-' | 'F' | 'L', '-' | '7' | 'J', _, _) => Some('-'),
        ('#' | '|' | '7' | 'J', '#' | '|' | 'F' | 'L', _, _)
        | (_, _, '|' | 'F' | '7', '|' | 'J' | 'L') => Some('|'),
        _ => None,
    }
}

fn print_time(grid: &DMatrix<char>, pos: (usize, usize)) -> Int {
    let base = grid.get(pos).map_or(0, |&c| match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    });
    let pos_factor = 1 + pos.0 + 1000 * pos.1;
    base * pos_factor as Int
}

fn propagate(mut grid: DMatrix<char>) -> DMatrix<char> {
    loop {
        let mut stable = true;
        for row in 0..grid.nrows() {
            for col in 0..grid.ncols() {
                let pos = (row, col);
                if let Some(c) = deduce_tile(&grid, pos) {
                    grid[pos] = c;
                    stable = false;
                }
            }
        }

        if stable {
            break;
        }
    }
    grid
}

fn adjacent(grid: &DMatrix<char>, pos: (usize, usize)) -> Vec<(usize, usize)> {
    let left = left(grid, &pos).and_then(|p| {
        if matches!(grid[p], '-' | 'L' | 'F') {
            Some(p)
        } else {
            None
        }
    });
    let right = right(grid, &pos).and_then(|p| {
        if matches!(grid[p], '-' | 'J' | '7') {
            Some(p)
        } else {
            None
        }
    });
    let above = above(grid, &pos).and_then(|p| {
        if matches!(grid[p], '|' | 'F' | '7') {
            Some(p)
        } else {
            None
        }
    });
    let below = below(grid, &pos).and_then(|p| {
        if matches!(grid[p], '|' | 'L' | 'J') {
            Some(p)
        } else {
            None
        }
    });
    match grid[pos] {
        '-' => [left, right].into_iter().filter_map(|p| p).collect(),
        '|' => [above, below].into_iter().filter_map(|p| p).collect(),
        'F' => [below, right].into_iter().filter_map(|p| p).collect(),
        '7' => [below, left].into_iter().filter_map(|p| p).collect(),
        'L' => [above, right].into_iter().filter_map(|p| p).collect(),
        'J' => [above, left].into_iter().filter_map(|p| p).collect(),
        _ => vec![],
    }
}

fn get_loop(grid: &DMatrix<char>, pos: (usize, usize)) -> (bool, Vec<(usize, usize)>) {
    let tile = grid[pos];
    if tile == '#' || tile == '.' {
        return (false, vec![]);
    }

    let adj = adjacent(grid, pos);
    if adj.is_empty() {
        return (false, vec![pos]);
    }

    let mut curr = *adj.first().unwrap();
    let mut prev = pos;
    let mut ret = Vec::new();
    ret.push(prev);
    loop {
        if curr == pos {
            return (true, ret);
        }

        ret.push(curr);
        let next = adjacent(grid, curr)
            .iter()
            .filter(|&&p| p != prev)
            .next()
            .cloned();
        if next.is_none() {
            return (false, ret);
        }
        prev = curr;
        curr = next.unwrap();
    }
}

fn short_loop(grid: &DMatrix<char>, variables: &Vec<(usize, usize)>) -> Option<usize> {
    let mut to_visit = variables
        .iter()
        .filter(|&&pos| grid[pos] != '.' && grid[pos] != '#')
        .cloned()
        .collect::<HashSet<_>>();
    while !to_visit.is_empty() {
        let (is_loop, visited) = get_loop(grid, *to_visit.iter().next().unwrap());
        if is_loop {
            return Some(visited.len());
        }

        for pos in visited {
            to_visit.remove(&pos);
        }
    }

    None
}

fn solve(
    mut grid: DMatrix<char>,
    open: &Vec<(usize, usize)>,
    max_loop_size: usize,
) -> Option<DMatrix<char>> {
    grid = propagate(grid);
    if is_inconsistent(&grid) || short_loop(&grid, open).is_some_and(|size| size < max_loop_size) {
        return None;
    }

    let pos = open.iter().find(|&&pos| grid[pos] == '.').copied();
    if pos.is_none() {
        return Some(grid);
    }

    let pos = pos.unwrap();
    for wire in ['-', '|', 'F', '7', 'J', 'L'] {
        let mut g = grid.clone();
        g[pos] = wire;
        if let Some(solved) = solve(g, open, max_loop_size) {
            return Some(solved);
        }
    }

    None
}

impl Day for Day9 {
    fn part_1(&self) -> Res {
        let deduced = propagate(self.grid.clone());
        let mut total_print_time = 0;
        for row in 0..deduced.nrows() {
            for col in 0..deduced.ncols() {
                total_print_time += print_time(&deduced, (row, col));
            }
        }

        Ok(total_print_time.into())
    }

    fn part_2(&self) -> Res {
        let mut open_pos = Vec::new();
        let mut max_loop_size = 0;
        for row in 0..self.grid.nrows() {
            for col in 0..self.grid.ncols() {
                max_loop_size += (self.grid[(row, col)] != '#') as usize;
                if self.grid[(row, col)] == '.' {
                    open_pos.push((row, col));
                }
            }
        }
        let solved = solve(self.grid.clone(), &open_pos, max_loop_size)
            .ok_or(AoCError::LogicError("No solution found".into()))?;
        let mut total_print_time = 0;
        for row in 0..solved.nrows() {
            for col in 0..solved.ncols() {
                total_print_time += print_time(&solved, (row, col));
            }
        }

        Ok(total_print_time.into())
    }
}
