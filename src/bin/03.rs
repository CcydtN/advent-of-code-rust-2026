use std::collections::HashSet;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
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

    let mut squares = 0;
    for (index, &(a, b)) in points.iter().enumerate() {
        for &(x, y) in &points[index + 1..] {
            if x != a {
                break; // Reading order: the rest of this row is done.
            }
            let column_step = y - b;
            if point_set.contains(&(a - column_step, b))
                && point_set.contains(&(x - column_step, y))
            {
                squares += 1;
            }
        }
    }
    Some(squares)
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
