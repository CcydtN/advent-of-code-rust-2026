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
fn propagate(states: &mut [Vec<Cell>], mut pending: Vec<(usize, usize)>) -> Option<()> {
    let rows = states.len();
    let cols = states[0].len();
    while let Some((i, j)) = pending.pop() {
        for (toward, back, step_row, step_col) in DIRECTIONS {
            let (Some(next_i), Some(next_j)) =
                (i.checked_add_signed(step_row), j.checked_add_signed(step_col))
            else {
                continue;
            };
            if next_i >= rows || next_j >= cols {
                continue;
            }
            let options = states[i][j].options();
            let can_connect = options.iter().any(|option| option & toward != 0);
            let can_stay_open = options.iter().any(|option| option & toward == 0);
            let changed = states[next_i][next_j].retain(|option| {
                if option & back != 0 {
                    can_connect
                } else {
                    can_stay_open
                }
            })?;
            if changed {
                pending.push((next_i, next_j));
            }
        }
    }
    Some(())
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut board = input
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
                .map(|tile| match LETTERS.iter().position(|letter| letter == tile) {
                    Some(pos) => Cell::Done(ENCODES[pos]),
                    None => Cell::default(),
                })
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
    propagate(&mut states, all)?;

    // Only the cells with one option left are filled in. The others stay '.'.
    for (i, row) in states.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if let Cell::Done(encoding) = cell {
                board[i][j] = LETTERS[ENCODES.iter().position(|known| known == encoding)?];
            }
        }
    }
    Some(get_score(&board))
}

pub fn part_two(input: &str) -> Option<u64> {
    None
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
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
