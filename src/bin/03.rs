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
    let col = grid.col;
    for (x, val) in grid.flatten.iter().enumerate() {
        if !val {
            continue;
        }
        let i = x / row;
        let j = x % row;
        for t in 1.. {
            let mut x = i + t;
            let mut y = j + t;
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
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = advent_of_code::template::read_file("examples", DAY);
        let maps = input.trim().split("\n\n").collect::<Vec<_>>();
        let expected = [1, 1, 1, 1, 2, 2, 2, 2, 5, 30];
        assert_eq!(maps.len(), expected.len());
        for (map, squares) in maps.into_iter().zip(expected) {
            assert_eq!(part_one(map), Some(squares), "map:\n{map}");
        }
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
