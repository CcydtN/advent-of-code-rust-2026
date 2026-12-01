advent_of_code::solution!(1);

use std::{cmp::Reverse, collections::BinaryHeap};

use itertools::Itertools;

pub fn part_one(input: &str) -> Option<u64> {
    let ids = input
        .lines()
        .map(|line| line.parse::<u64>().ok())
        .collect::<Option<Vec<u64>>>()?;
    // println!("{ids:?}");

    let counts = ids.into_iter().counts();
    // println!("{counts:?}");

    let mut heap = BinaryHeap::new();
    for count in counts {
        heap.push((count.1, count.0));
    }
    let a = heap.pop()?.1;
    let b = heap.pop()?.1;
    let c = heap.pop()?.1;
    return Some(a * b * c);
}

pub fn part_two(input: &str) -> Option<u64> {
    let ids = input
        .lines()
        .map(|line| line.parse::<u64>().ok())
        .collect::<Option<Vec<u64>>>()?;
    // println!("{ids:?}");

    let counts = ids.into_iter().counts();
    // println!("{counts:?}");

    let mut heap = BinaryHeap::new();
    for count in counts {
        heap.push((Reverse(count.1), count.0));
    }
    let a = heap.pop()?.1;
    let b = heap.pop()?.1;
    let c = heap.pop()?.1;
    return Some(a * b * c);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
