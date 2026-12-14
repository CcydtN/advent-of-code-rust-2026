use core::panic;

use itertools::Itertools;

advent_of_code::solution!(9);

const UP: usize = 1 << 0;
const DOWN: usize = 1 << 1;
const LEFT: usize = 1 << 2;
const RIGHT: usize = 1 << 3;

const LETTERS: &[u8] = &[b'#', b'|', b'-', b'F', b'7', b'L', b'J'];
const SCORES: &[u64] = &[0, 2, 3, 5, 7, 11, 13];
const ENCODES: &[usize] = &[
    0,
    UP | DOWN,
    LEFT | RIGHT,
    RIGHT | DOWN,
    LEFT | DOWN,
    RIGHT | UP,
    LEFT | UP,
];

fn get_base_score(tile: u8) -> Option<u64> {
    let pos = LETTERS.iter().position(|v| v == &tile)?;
    SCORES.get(pos).cloned()
}

fn get_tile_score(tile: u8, i: usize, j: usize) -> u64 {
    let base = get_base_score(tile).unwrap_or(0);
    base * (1 + i as u64 + j as u64 * 1000)
}

fn get_score(board: &[Vec<u8>]) -> u64 {
    let mut sum = 0;
    for (i, row) in board.iter().enumerate() {
        for (j, &tile) in row.iter().enumerate() {
            sum += get_tile_score(tile, i, j);
        }
    }
    return sum;
}

/// (bit that points at the neighbour, bit the neighbour uses to point back, row step, column step)
const DIRECTIONS: [(usize, usize, isize, isize); 4] = [
    (UP, DOWN, -1, 0),
    (DOWN, UP, 1, 0),
    (LEFT, RIGHT, 0, -1),
    (RIGHT, LEFT, 0, 1),
];

#[derive(Debug, Clone)]
enum Cell {
    Unknow(Vec<usize>),
    Done(usize),
}

impl Cell {
    fn new() -> Self {
        // A '.' is a damaged trace, so it cannot be empty.
        Self::Unknow(ENCODES[1..].to_vec())
    }

    fn options(&self) -> &[usize] {
        match self {
            Cell::Unknow(items) => items,
            Cell::Done(item) => std::slice::from_ref(item),
        }
    }

    /// Keeps the options that `keep` accepts. Returns whether the cell changed,
    /// or None if no option is left.
    fn retain(&mut self, keep: impl Fn(usize) -> bool) -> Option<bool> {
        let items = match self {
            Cell::Unknow(items) => items,
            Cell::Done(item) => return keep(*item).then_some(false),
        };
        let before = items.len();
        items.retain(|&option| keep(option));
        match items.len() {
            0 => None,
            1 => {
                *self = Cell::Done(items[0]);
                Some(true)
            }
            after => Some(after != before),
        }
    }

    fn set(&mut self, mask: usize) {
        *self = Self::Done(mask)
    }
}

impl Default for Cell {
    fn default() -> Self {
        Self::new()
    }
}

/// Makes neighbours agree: a pipe points at a neighbour only if the neighbour points back.
/// Returns None if some cell has no option left.
/// Each changed cell is pushed to `undo` before the change, so the caller can restore the board.
fn propagate(
    states: &mut [Vec<Cell>],
    mut pending: Vec<(usize, usize)>,
    undo: &mut Vec<(usize, usize, Cell)>,
) -> Option<()> {
    let rows = states.len();
    let cols = states[0].len();
    while let Some((i, j)) = pending.pop() {
        for (toward, back, step_row, step_col) in DIRECTIONS {
            let (Some(next_i), Some(next_j)) = (
                i.checked_add_signed(step_row),
                j.checked_add_signed(step_col),
            ) else {
                continue;
            };
            if next_i >= rows || next_j >= cols {
                continue;
            }
            let options = states[i][j].options();
            let can_connect = options.iter().any(|option| option & toward != 0);
            let can_stay_open = options.iter().any(|option| option & toward == 0);
            let keep = |option: usize| {
                if option & back != 0 {
                    can_connect
                } else {
                    can_stay_open
                }
            };
            let cell = &mut states[next_i][next_j];
            if cell.options().iter().all(|&option| keep(option)) {
                continue;
            }
            undo.push((next_i, next_j, cell.clone()));
            if cell.retain(keep)? {
                pending.push((next_i, next_j));
            }
        }
    }
    Some(())
}

/// Parses the board and applies every constraint that follows from the neighbours.
fn read_states(input: &str) -> Option<Vec<Vec<Cell>>> {
    let board = input
        .lines()
        .map(|row| row.as_bytes().to_vec())
        .collect_vec();
    let rows = board.len();
    let cols = board.first()?.len();

    // A known tile has one option. Every '.' starts with all of them.
    let mut states: Vec<Vec<Cell>> = board
        .iter()
        .map(|row| {
            row.iter()
                .map(
                    |tile| match LETTERS.iter().position(|letter| letter == tile) {
                        Some(pos) => Cell::Done(ENCODES[pos]),
                        None => Cell::default(),
                    },
                )
                .collect()
        })
        .collect();

    // A pipe cannot point outside the board.
    for i in 0..rows {
        for j in 0..cols {
            let mut outward = 0;
            if i == 0 {
                outward |= UP;
            }
            if i == rows - 1 {
                outward |= DOWN;
            }
            if j == 0 {
                outward |= LEFT;
            }
            if j == cols - 1 {
                outward |= RIGHT;
            }
            states[i][j].retain(|option| option & outward == 0)?;
        }
    }

    let all = (0..rows).cartesian_product(0..cols).collect_vec();
    propagate(&mut states, all, &mut Vec::new())?;
    Some(states)
}

/// Print time of the known tiles. The cells that are still open stay '.'.
fn score(states: &[Vec<Cell>]) -> Option<u64> {
    let mut board = vec![];
    for row in states {
        let mut letters = vec![];
        for cell in row {
            letters.push(match cell {
                Cell::Done(encoding) => {
                    LETTERS[ENCODES.iter().position(|known| known == encoding)?]
                }
                Cell::Unknow(_) => b'.',
            });
        }
        board.push(letters);
    }
    Some(get_score(&board))
}

pub fn part_one(input: &str) -> Option<u64> {
    score(&read_states(input)?)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut states = read_states(input)?;
    let trace_count = states
        .iter()
        .flatten()
        .filter(|cell| !matches!(cell, Cell::Done(0)))
        .count();
    if !search(&mut states, trace_count) {
        return None;
    }
    score(&states)
}

/// Backtracking: fix the cell with the fewest options, propagate, and go back if that fails.
/// Returns true with the finished board left in `states`. On false, `states` is as it was.
fn search(states: &mut [Vec<Cell>], trace_count: usize) -> bool {
    if has_short_loop(states, trace_count) {
        return false;
    }
    let open = states
        .iter()
        .enumerate()
        .flat_map(|(i, row)| row.iter().enumerate().map(move |(j, cell)| (i, j, cell)))
        .filter_map(|(i, j, cell)| match cell {
            Cell::Unknow(items) => Some((items.len(), i, j)),
            Cell::Done(_) => None,
        })
        .min();
    let Some((_, i, j)) = open else {
        return true;
    };
    for option in states[i][j].options().to_vec() {
        let mut undo = vec![(i, j, states[i][j].clone())];
        states[i][j] = Cell::Done(option);
        if propagate(states, vec![(i, j)], &mut undo).is_some() && search(states, trace_count) {
            return true;
        }
        for (row, col, previous) in undo.into_iter().rev() {
            states[row][col] = previous;
        }
    }
    false
}

/// True if the known traces already close a loop that leaves some trace outside it.
fn has_short_loop(states: &[Vec<Cell>], trace_count: usize) -> bool {
    let rows = states.len();
    let cols = states[0].len();
    let mut seen = vec![vec![false; cols]; rows];
    for i in 0..rows {
        for j in 0..cols {
            let Cell::Done(first) = &states[i][j] else {
                continue;
            };
            let first = *first;
            if first == 0 || seen[i][j] {
                continue;
            }
            // Walk along the trace, leaving each tile through the side it was not entered from.
            let mut position = (i, j);
            let mut toward = first & first.wrapping_neg(); // lowest set bit
            let mut length = 0;
            loop {
                seen[position.0][position.1] = true;
                length += 1;
                let &(_, back, step_row, step_col) = DIRECTIONS
                    .iter()
                    .find(|direction| direction.0 == toward)
                    .unwrap();
                let (Some(next_i), Some(next_j)) = (
                    position.0.checked_add_signed(step_row),
                    position.1.checked_add_signed(step_col),
                ) else {
                    break;
                };
                let Some(Cell::Done(encoding)) = states.get(next_i).and_then(|row| row.get(next_j))
                else {
                    break;
                };
                if (next_i, next_j) == (i, j) {
                    if length < trace_count {
                        return true;
                    }
                    break;
                }
                if seen[next_i][next_j] {
                    break;
                }
                position = (next_i, next_j);
                toward = *encoding & !back;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tile_score_compute() {
        assert_eq!(get_tile_score(b'J', 25, 2), 26338);
    }

    #[test]
    fn test_score_compute() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(50104));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(2663193));
        let result = part_two(&&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(662985));
    }
}
