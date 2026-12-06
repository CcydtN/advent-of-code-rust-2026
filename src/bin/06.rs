use std::collections::{HashMap, HashSet};

use itertools::Itertools;

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    let mut neighbors: HashMap<u64, Vec<u64>> = HashMap::new();
    for line in input.lines() {
        let (src, dest) = line.split_once('-')?;
        let src = src.parse::<u64>().ok()?;
        for d in dest.split(',') {
            let d = d.parse::<u64>().ok()?;
            neighbors.entry(src).or_default().push(d);
            neighbors.entry(d).or_default().push(src);
        }
    }
    let mut cur = neighbors
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(id, _)| id)
        .cloned()
        .collect_vec();
    let mut visited = cur.iter().cloned().collect::<HashSet<_>>();
    while cur.len() != 1 {
        let mut next = vec![];
        for c in cur {
            for &nei in neighbors.get(&c)? {
                if visited.insert(nei) {
                    next.push(nei);
                }
            }
        }
        cur = next;
    }

    cur.pop()
}

#[cfg(test)]
fn anchors() -> [(i64, i64); 3] {
    [(11, 20), (10, 22), (12, 20)]
}

#[cfg(not(test))]
fn anchors() -> [(i64, i64); 3] {
    [(47, 30), (29, 59), (56, 35)]
}

#[cfg(test)]
fn target_id() -> u64 {
    7
}

#[cfg(not(test))]
fn target_id() -> u64 {
    2026
}

pub fn part_two(input: &str) -> Option<String> {
    let mut neighbors: HashMap<u64, Vec<u64>> = HashMap::new();
    for line in input.lines() {
        let (src, dest) = line.split_once('-')?;
        let src = src.parse::<u64>().ok()?;
        for d in dest.split(',') {
            let d = d.parse::<u64>().ok()?;
            neighbors.entry(src).or_default().push(d);
            neighbors.entry(d).or_default().push(src);
        }
    }

    let corner = neighbors
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(id, _)| id)
        .cloned()
        .collect::<HashSet<_>>();

    let mut current: Vec<u64> = vec![corner.iter().next().cloned()?];
    let mut dist1 = HashMap::new();
    dist1.insert(current[0], 0);
    let mut corner_b = vec![];

    let mut level = 1;
    while !current.is_empty() {
        let mut next = vec![];
        for c in current {
            for &nei in neighbors.get(&c)? {
                if dist1.contains_key(&nei) {
                    continue;
                }
                dist1.insert(nei, level);
                next.push(nei);
                if corner.contains(&nei) && corner_b.is_empty() {
                    corner_b.push(nei);
                }
            }
        }
        current = next;
        level += 1;
    }

    current = corner_b;
    let mut dist2 = HashMap::new();
    dist2.insert(current[0], 0);

    level = 1;
    while !current.is_empty() {
        let mut next = vec![];
        for c in current {
            for &nei in neighbors.get(&c)? {
                if dist2.contains_key(&nei) {
                    continue;
                }
                dist2.insert(nei, level);
                next.push(nei);
            }
        }
        current = next;
        level += 1;
    }

    // Signed: dist_a - dist_b is negative for lights closer to corner B.
    let side = neighbors.len().isqrt() as i64;
    let mut coordinate = HashMap::<u64, (i64, i64)>::new();
    for &id in neighbors.keys() {
        let dist_a = *dist1.get(&id)? as i64;
        let dist_b = *dist2.get(&id)? as i64;
        let x = (dist_a - dist_b + side - 1) / 2;
        coordinate.insert(id, (x, dist_a - x));
    }

    let [anchor_1, anchor_2, anchor_3] = anchors();
    let local_1 = *coordinate.get(&1)?;
    let local_2 = *coordinate.get(&2)?;
    let local_3 = *coordinate.get(&3)?;
    let target_local = *coordinate.get(&target_id())?;

    // Vectors from light 1 cancel the shift. Solve M*v = w for v = (a,b), (c,d) in the layout
    // and w = (p,q), (r,s) on the real grid, so M = W * V^-1. M is the rotation or flip.
    let (a, b) = (local_2.0 - local_1.0, local_2.1 - local_1.1);
    let (c, d) = (local_3.0 - local_1.0, local_3.1 - local_1.1);
    let (p, q) = (anchor_2.0 - anchor_1.0, anchor_2.1 - anchor_1.1);
    let (r, s) = (anchor_3.0 - anchor_1.0, anchor_3.1 - anchor_1.1);
    let det = a * d - b * c;
    if det == 0 {
        return None;
    }
    let m = [
        [(p * d - r * b) / det, (r * a - p * c) / det],
        [(q * d - s * b) / det, (s * a - q * c) / det],
    ];

    let (dx, dy) = (target_local.0 - local_1.0, target_local.1 - local_1.1);
    let x = anchor_1.0 + m[0][0] * dx + m[0][1] * dy;
    let y = anchor_1.1 + m[1][0] * dx + m[1][1] * dy;
    Some(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("12,22".to_string()));
    }
}
