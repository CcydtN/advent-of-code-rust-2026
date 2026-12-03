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
        return self.flatten.get(row * self.row + col);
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
    let row = grid.row;
    for (x, val) in grid.flatten.iter().enumerate() {
        if !val {
            continue;
        }
        let i = x / row;
        let j = x % row;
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
    let mut points: Vec<(isize, isize)> = vec![];
    for (i, row) in input.trim().lines().enumerate() {
        for (j, cell) in row.chars().enumerate() {
            if cell != '#' {
                continue;
            }
            points.push((i as isize, j as isize));
        }
    }
    dbg!(points.len());

    let mut lines: HashMap<(isize, isize), Vec<(isize, isize)>> = HashMap::new();
    for (i, &(a, b)) in points.iter().enumerate() {
        for &(x, y) in &points[i + 1..] {
            let line = Line::new(a, b, x, y);
            lines.entry(line.center).or_insert(vec![]).push(line.vector);
        }
    }
    dbg!(lines.values().flatten().count());

    let mut count = 0;

    for slopes in lines.values() {
        for (i, s) in slopes.iter().enumerate() {
            let mag = s.0.pow(2) + s.1.pow(2);
            for t in &slopes[i + 1..] {
                if mag != t.0.pow(2) + t.1.pow(2) {
                    continue;
                }
                // dot product check
                if s.0 * t.0 != -s.1 * t.1 {
                    continue;
                }
                count += 1;
            }
        }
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
}
