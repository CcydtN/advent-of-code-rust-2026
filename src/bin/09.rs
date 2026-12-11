use itertools::Itertools;

advent_of_code::solution!(9);

fn get_base_score(tile: u8) -> Option<u64> {
    match tile {
        b'|' => Some(2),
        b'-' => Some(3),
        b'F' => Some(5),
        b'7' => Some(7),
        b'L' => Some(11),
        b'J' => Some(13),
        _ => None,
    }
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

const UP: usize = 1 << 0;
const DOWN: usize = 1 << 1;
const LEFT: usize = 1 << 2;
const RIGHT: usize = 1 << 3;

pub fn part_one(input: &str) -> Option<u64> {
    let mut board = input
        .lines()
        .map(|row| row.as_bytes().iter().cloned().collect_vec())
        .collect_vec();
    let row = board.len();
    let col = board.first()?.len();

    let mut states = vec![vec![15; col + 1]; row + 1];

    // score compute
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
