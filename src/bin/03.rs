use std::collections::HashSet;

use itertools::Itertools;

advent_of_code::solution!(3);

#[derive(Default, Debug)]
struct Grid {
    pub row: usize,
    pub col: usize,
    pub flatten: Vec<bool>,
}

impl Grid {
    fn get(&self, row: usize, col: usize) -> Option<&bool> {
        if row >= self.row || col >= self.col {
            return None;
        }
        return self.flatten.get(row * self.col + col);
    }

    fn parse_input(input: &str) -> Option<Self> {
        let row = input.lines().count();
        let col = input.lines().next()?.chars().count();
        let flatten = input
            .lines()
            .map(|row| row.chars())
            .flatten()
            .map(|cell| cell == '#')
            .collect_vec();
        Some(Self { row, col, flatten })
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut count = 0;
    let grid = Grid::parse_input(input)?;
    // dbg!(grid);
    let col = grid.col;
    for (x, val) in grid.flatten.iter().enumerate() {
        if !val {
            continue;
        }
        let i = x / col;
        let j = x % col;
        for t in 1.. {
            let x = i + t;
            let y = j + t;
            let is_square = [(x, y), (i, y), (x, j)]
                .map(|(a, b)| grid.get(a, b))
                .into_iter()
                .fold_options(true, |a, &b| a && b);
            match is_square {
                None => break,
                Some(false) => {}
                Some(true) => {
                    count += 1;
                }
            }
        }
    }
    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let points = input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.bytes()
                .enumerate()
                .filter(|&(_, cell)| cell == b'#')
                .map(move |(column, _)| (row as isize, column as isize))
        })
        .collect::<Vec<_>>();
    let point_set = points.iter().copied().collect::<HashSet<_>>();

    let mut sides = 0;
    for (index, &(a, b)) in points.iter().enumerate() {
        for &(x, y) in &points[index + 1..] {
            let (row_step, column_step) = (x - a, y - b);
            if point_set.contains(&(a - column_step, b + row_step))
                && point_set.contains(&(x - column_step, y + row_step))
            {
                sides += 1;
            }
        }
    }
    // With pairs in reading order, each square matches on 1 side of each parallel pair.
    Some(sides / 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = advent_of_code::template::read_file_part("examples", DAY, 1);
        let maps = input.trim().split("\n\n").collect::<Vec<_>>();
        let expected = [1, 1, 1, 1, 2, 2, 2, 2, 5, 30];
        assert_eq!(maps.len(), expected.len());
        for (map, squares) in maps.into_iter().zip(expected) {
            assert_eq!(part_one(map), Some(squares), "map:\n{map}");
        }
    }

    #[test]
    fn test_part_two() {
        let input = advent_of_code::template::read_file_part("examples", DAY, 2);
        let maps = input.trim().split("\n\n").collect::<Vec<_>>();
        let expected = [1, 1, 1, 1, 6, 6, 5, 196];
        assert_eq!(maps.len(), expected.len());
        for (map, squares) in maps.into_iter().zip(expected) {
            assert_eq!(part_two(map), Some(squares), "map:\n{map}");
        }
    }

    #[test]
    fn test_non_square_maps() {
        for map in ["##..\n##..", "##\n##\n..\n.."] {
            assert_eq!(part_one(map), Some(1), "map:\n{map}");
            assert_eq!(part_two(map), Some(1), "map:\n{map}");
        }
    }
}
