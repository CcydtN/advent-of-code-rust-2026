use itertools::Itertools;
use pathfinding::prelude::{Matrix, dijkstra_all, kuhn_munkres_min};

advent_of_code::solution!(10);

/// Stands in for "this shelter cannot be reached"; far above any real route length.
const UNREACHABLE: i64 = 1_000_000;

/// Fewest instructions to move every robot of one region onto its own shelter.
/// Each robot takes its shortest path on its own. Robots blocking each other is not modelled.
fn region_cost(region: &str) -> Option<u64> {
    let grid = region.lines().map(str::as_bytes).collect_vec();
    let find = |tile: u8| {
        grid.iter()
            .enumerate()
            .flat_map(|(row, line)| {
                line.iter()
                    .positions(move |&cell| cell == tile)
                    .map(move |col| (row, col))
            })
            .collect_vec()
    };
    let robots = find(b'@');
    let shelters = find(b'S');
    if robots.len() > shelters.len() {
        return None;
    }

    let neighbours = |&(row, col): &(usize, usize)| {
        [
            (row.wrapping_sub(1), col),
            (row + 1, col),
            (row, col.wrapping_sub(1)),
            (row, col + 1),
        ]
        .into_iter()
        .filter(|&(next_row, next_col)| {
            grid.get(next_row)
                .and_then(|line| line.get(next_col))
                .is_some_and(|&cell| cell != b'#')
        })
        .map(|next| (next, 1i64))
        .collect_vec()
    };
    let costs = robots
        .iter()
        .map(|robot| {
            let reached = dijkstra_all(robot, neighbours);
            shelters
                .iter()
                .map(|shelter| reached.get(shelter).map_or(UNREACHABLE, |&(_, cost)| cost))
                .collect_vec()
        })
        .collect_vec();

    let (total, _) = kuhn_munkres_min(&Matrix::from_rows(costs).ok()?);
    (total < UNREACHABLE).then_some(total as u64)
}

pub fn part_one(input: &str) -> Option<u64> {
    input.trim_end().split("\n\n").map(region_cost).product()
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
