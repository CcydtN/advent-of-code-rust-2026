use core::panic;

use itertools::Itertools;

advent_of_code::solution!(11);

pub fn part_one(input: &str) -> Option<i64> {
    let mut acc = 2026;
    for line in input.lines() {
        match line.split_whitespace().collect_vec()[..] {
            ["acc", "=", arg1, sign, arg2, "if", "acc", ">", other] => {
                if acc > other.parse().ok()? {
                    apply_accumulator(&mut acc, arg1, sign, arg2);
                }
            }
            ["acc", "=", arg1, sign, arg2, "if", "acc", "<", other] => {
                if acc < other.parse().ok()? {
                    apply_accumulator(&mut acc, arg1, sign, arg2);
                }
            }
            ["acc", "=", arg1, sign, arg2] => apply_accumulator(&mut acc, arg1, sign, arg2),
            _ => {}
        }
    }
    Some(acc)
}

fn apply_accumulator(acc: &mut i64, arg1: &str, sign: &str, arg2: &str) {
    match sign {
        "+" => *acc = arg1.parse::<i64>().unwrap_or(*acc) + arg2.parse::<i64>().unwrap_or(*acc),
        "-" => *acc = arg1.parse::<i64>().unwrap_or(*acc) - arg2.parse::<i64>().unwrap_or(*acc),
        _ => panic!(),
    }
}

/// Inclusive on both ends.
type Range = (i64, i64);

pub fn part_two(input: &str) -> Option<usize> {
    let mut ranges: Vec<Range> = vec![(2026, 2026)];
    for line in input.lines().rev() {
        let words = line.split_whitespace().collect_vec();
        let (update, condition) = match &words[..] {
            [update @ .., "if", "acc", ">", other] => {
                (update, Some((true, other.parse::<i64>().unwrap())))
            }
            [update @ .., "if", "acc", "<", other] => {
                (update, Some((false, other.parse::<i64>().unwrap())))
            }
            update => (update, None),
        };
        let reverse = get_reverse(update);
        let moved = ranges.iter().map(|&range| apply(reverse, range));
        ranges = match condition {
            None => moved.collect(),
            // A value is a start if it was kept (condition false) or if it moved here (condition true).
            Some((true, other)) => ranges
                .iter()
                .filter_map(|&range| clip(range, i64::MIN, other))
                .chain(moved.filter_map(|range| clip(range, other + 1, i64::MAX)))
                .collect(),
            Some((false, other)) => ranges
                .iter()
                .filter_map(|&range| clip(range, other, i64::MAX))
                .chain(moved.filter_map(|range| clip(range, i64::MIN, other - 1)))
                .collect(),
        };
        ranges = merge(ranges);
    }
    Some(
        ranges
            .iter()
            .map(|&(low, high)| (high - low + 1) as usize)
            .sum(),
    )
}

/// Reverse of one update line, as the map `x -> sign * x + offset`.
fn get_reverse(update: &[&str]) -> (i64, i64) {
    match update {
        ["acc", "=", "acc", "+", other] | ["acc", "=", other, "+", "acc"] => {
            (1, -other.parse::<i64>().unwrap())
        }
        ["acc", "=", "acc", "-", other] => (1, other.parse().unwrap()),
        ["acc", "=", other, "-", "acc"] => (-1, other.parse().unwrap()),
        _ => panic!(),
    }
}

fn apply((sign, offset): (i64, i64), (low, high): Range) -> Range {
    if sign == 1 {
        (low + offset, high + offset)
    } else {
        (offset - high, offset - low)
    }
}

fn clip((low, high): Range, from: i64, to: i64) -> Option<Range> {
    let (low, high) = (low.max(from), high.min(to));
    (low <= high).then_some((low, high))
}

fn merge(mut ranges: Vec<Range>) -> Vec<Range> {
    ranges.sort_unstable();
    let mut merged: Vec<Range> = Vec::with_capacity(ranges.len());
    for (low, high) in ranges {
        match merged.last_mut() {
            Some(last) if low <= last.1 + 1 => last.1 = last.1.max(high),
            _ => merged.push((low, high)),
        }
    }
    merged
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
