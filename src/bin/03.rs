use std::collections::{HashMap, HashSet};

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

#[derive(Default, Hash, PartialEq, Eq, Debug)]
struct Line {
    center: (isize, isize),
    vector: (isize, isize),
}

impl Line {
    pub fn new(a: isize, b: isize, x: isize, y: isize) -> Self {
        Line {
            center: ((x + a) as isize, (y + b) as isize),
            vector: ((x - a) as isize, (y - b) as isize),
        }
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let width = input.trim().lines().next()?.len();
    let mut points: Vec<(isize, isize)> = vec![];
    let mut lines: HashMap<(isize, isize), Vec<(isize, isize)>> = HashMap::new();
    let mut count = 0;
    for (idx, cell) in input.trim().lines().flat_map(str::chars).enumerate() {
        if cell != '#' {
            continue;
        }
        let (a, b) = ((idx / width) as isize, (idx % width) as isize);

        for &(x, y) in &points {
            let line = Line::new(a, b, x, y);
            let entry = lines.entry(line.center).or_default();

            let s = line.vector;
            count += if entry.contains(&(s.1, -s.0)) || entry.contains(&(-s.1, s.0)) {
                1
            } else {
                0
            };
            entry.push(line.vector);
        }
        points.push((a, b));
    }

    Some(count)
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
