use itertools::Itertools;
use pathfinding::prelude::{Matrix, astar, dijkstra_all, kuhn_munkres_min};

advent_of_code::solution!(10);

/// Stands in for "this shelter cannot be reached"; far above any real route length.
const UNREACHABLE: i64 = 1_000_000;

type Position = (usize, usize);

const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn find_tiles(grid: &[&[u8]], tile: u8) -> Vec<Position> {
    grid.iter()
        .enumerate()
        .flat_map(|(row, line)| {
            line.iter()
                .positions(move |&cell| cell == tile)
                .map(move |col| (row, col))
        })
        .collect_vec()
}

/// Where a robot ends up after one move. A crystal or the edge of the map keeps it in place.
fn step(grid: &[&[u8]], (row, col): Position, (step_row, step_col): (isize, isize)) -> Position {
    let next = (
        row.wrapping_add_signed(step_row),
        col.wrapping_add_signed(step_col),
    );
    let is_open = grid
        .get(next.0)
        .and_then(|line| line.get(next.1))
        .is_some_and(|&cell| cell != b'#');
    if is_open { next } else { (row, col) }
}

/// The tiles a robot can walk to in one move, each at cost 1.
fn neighbours(grid: &[&[u8]], position: &Position) -> Vec<(Position, i64)> {
    DIRECTIONS
        .iter()
        .map(|&direction| step(grid, *position, direction))
        .filter(|next| next != position)
        .map(|next| (next, 1))
        .collect_vec()
}

/// Fewest instructions to move every robot of one region onto its own shelter.
/// Each robot takes its shortest path on its own. Robots blocking each other is not modelled.
fn region_cost(region: &str) -> Option<u64> {
    let grid = region.lines().map(str::as_bytes).collect_vec();
    let robots = find_tiles(&grid, b'@');
    let shelters = find_tiles(&grid, b'S');
    if robots.len() > shelters.len() {
        return None;
    }

    let costs = robots
        .iter()
        .map(|robot| {
            let reached = dijkstra_all(robot, |position| neighbours(&grid, position));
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

/// Fewest instructions that put every robot of one region on a shelter at the same moment.
/// One instruction goes to all robots at once. Robots never meet, because on the real input
/// each one lives in its own closed area with one shelter, so collisions are not modelled.
fn region_lockstep(region: &str) -> Option<u64> {
    let grid = region.lines().map(str::as_bytes).collect_vec();
    let cols = grid.first()?.len();
    let robots = find_tiles(&grid, b'@');
    let shelters = find_tiles(&grid, b'S');

    // distance_tables[i][row * cols + col]: moves from that tile to the shelter of robot i.
    let mut distance_tables = vec![];
    for robot in &robots {
        let reached = dijkstra_all(robot, |position| neighbours(&grid, position));
        let mut own_shelters = shelters
            .iter()
            .filter(|shelter| reached.contains_key(*shelter));
        let (Some(shelter), None) = (own_shelters.next(), own_shelters.next()) else {
            return None;
        };

        let mut table = vec![UNREACHABLE; grid.len() * cols];
        table[shelter.0 * cols + shelter.1] = 0;
        let from_shelter = dijkstra_all(shelter, |position| neighbours(&grid, position));
        for (&(row, col), &(_, cost)) in &from_shelter {
            table[row * cols + col] = cost;
        }
        distance_tables.push(table);
    }

    // The largest distance never overestimates: one instruction moves a robot by one tile at most.
    let remaining = |state: &Vec<Position>| {
        state
            .iter()
            .zip(&distance_tables)
            .map(|(&(row, col), table)| table[row * cols + col])
            .max()
            .unwrap_or(0)
    };
    let (_, cost) = astar(
        &robots,
        |state| {
            DIRECTIONS
                .iter()
                .map(|&direction| {
                    state
                        .iter()
                        .map(|&position| step(&grid, position, direction))
                        .collect_vec()
                })
                .filter(|next| next != state)
                .map(|next| (next, 1i64))
                .collect_vec()
        },
        remaining,
        |state| remaining(state) == 0,
    )?;
    u64::try_from(cost).ok()
}

pub fn part_two(input: &str) -> Option<u64> {
    input
        .trim_end()
        .split("\n\n")
        .map(region_lockstep)
        .product()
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
        assert_eq!(result, Some(11424));
    }
}
