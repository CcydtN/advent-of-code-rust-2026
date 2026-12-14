use itertools::Itertools;
use pathfinding::prelude::dijkstra_all;

advent_of_code::solution!(12, 1);

const EXPANSIONS: usize = 8;
const INFINITE: u64 = u64::MAX;

// The sides of a room, in the order of the door tables.
const LEFT: usize = 0;
const RIGHT: usize = 1;
const UP: usize = 2;
const DOWN: usize = 3;

/// Fewest steps between the centre door of one side of a room and the centre door of another.
type Table = [[u64; 4]; 4];

struct Room {
    recursive: Vec<Vec<usize>>,
    mundane: Vec<Vec<u8>>,
}

/// Returns the rooms and the index of room `T`.
fn parse(input: &str) -> Option<(Vec<Room>, usize)> {
    // Rooms may be separated by more than one blank line.
    let chunks = input
        .split("\n\n")
        .map(str::trim)
        .filter(|chunk| !chunk.is_empty())
        .collect_vec();
    // A header reads `Room "X":`, so the name is the seventh byte.
    let names = chunks
        .chunks(3)
        .map(|chunk| chunk[0].as_bytes()[6])
        .collect_vec();
    let index_of = |name: u8| names.iter().position(|&known| known == name);
    let rooms = chunks
        .chunks(3)
        .map(|chunk| {
            let recursive = chunk[1]
                .lines()
                .map(|line| line.bytes().map(index_of).collect::<Option<Vec<_>>>())
                .collect::<Option<Vec<_>>>()?;
            let mundane = chunk[2]
                .lines()
                .map(|line| line.bytes().collect_vec())
                .collect_vec();
            Some(Room {
                recursive,
                mundane,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some((rooms, index_of(b'T')?))
}

/// The centre door of each side, in the order of the sides.
fn door_cells(side_length: usize) -> [(usize, usize); 4] {
    let centre = side_length / 2;
    let last = side_length - 1;
    [(centre, 0), (centre, last), (0, centre), (last, centre)]
}

/// The table of a room deployed in mundane mode.
fn mundane_table(mundane: &[Vec<u8>]) -> Table {
    let doors = door_cells(mundane.len());
    let is_open = |&(row, col): &(usize, usize)| {
        mundane.get(row).and_then(|line| line.get(col)) == Some(&b'.')
    };
    let mut table = [[INFINITE; 4]; 4];
    for (from, door) in doors.iter().enumerate() {
        if !is_open(door) {
            continue;
        }
        let reached = dijkstra_all(door, |&(row, col)| {
            [
                (row.wrapping_sub(1), col),
                (row + 1, col),
                (row, col.wrapping_sub(1)),
                (row, col + 1),
            ]
            .into_iter()
            .filter(|next| is_open(next))
            .map(|next| (next, 1u64))
            .collect_vec()
        });
        table[from][from] = 0;
        for (to, other) in doors.iter().enumerate() {
            if let Some(&(_, cost)) = reached.get(other) {
                table[from][to] = cost;
            }
        }
    }
    table
}

/// One recursive expansion. A room becomes a grid of the rooms it names, and its table
/// follows from their tables. Only the centre doors are tracked: on this map every other
/// door of a room is a dead end, so a route never crosses a room through one.
fn next_level(rooms: &[Room], tables: &[Table]) -> Vec<Table> {
    rooms
        .iter()
        .map(|room| {
            let size = room.recursive.len();
            let centre = size / 2;
            let last = size - 1;
            let entries = [
                (centre, 0, LEFT),
                (centre, last, RIGHT),
                (0, centre, UP),
                (last, centre, DOWN),
            ];
            // A node is the door cell of one side of one inner room.
            let successors = |&(row, col, side): &(usize, usize, usize)| {
                let inner = &tables[room.recursive[row][col]][side];
                let mut next = (0..4)
                    .filter(|&other| other != side && inner[other] != INFINITE)
                    .map(|other| ((row, col, other), inner[other]))
                    .collect_vec();
                // The door cell of the neighbouring room is one step away.
                match side {
                    LEFT if col > 0 => next.push(((row, col - 1, RIGHT), 1)),
                    RIGHT if col < last => next.push(((row, col + 1, LEFT), 1)),
                    UP if row > 0 => next.push(((row - 1, col, DOWN), 1)),
                    DOWN if row < last => next.push(((row + 1, col, UP), 1)),
                    _ => {}
                }
                next
            };

            let mut table = [[INFINITE; 4]; 4];
            for (from, entry) in entries.iter().enumerate() {
                let reached = dijkstra_all(entry, &successors);
                table[from][from] = 0;
                for (to, other) in entries.iter().enumerate() {
                    if let Some(&(_, cost)) = reached.get(other) {
                        table[from][to] = cost;
                    }
                }
            }
            table
        })
        .collect_vec()
}

pub fn part_one(input: &str) -> Option<u64> {
    let (rooms, start) = parse(input)?;
    let mut tables = rooms
        .iter()
        .map(|room| mundane_table(&room.mundane))
        .collect_vec();
    // Level 0 is the mundane room. Zero expansions already deploy the names of `T` once,
    // so the map after `EXPANSIONS` expansions needs `EXPANSIONS + 1` steps up.
    for _ in 0..=EXPANSIONS {
        tables = next_level(&rooms, &tables);
    }
    let cost = tables[start][LEFT][RIGHT];
    (cost != INFINITE).then_some(cost)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }
}
