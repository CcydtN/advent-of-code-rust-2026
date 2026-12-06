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

pub fn part_two(input: &str) -> Option<u64> {
    None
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
        assert_eq!(result, None);
    }
}
