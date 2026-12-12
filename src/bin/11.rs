use core::panic;
use std::collections::HashSet;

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

pub fn part_two(input: &str) -> Option<usize> {
    let mut accs = HashSet::new();
    accs.insert(2026);
    for line in input.lines().rev() {
        let words = line.split_whitespace().collect_vec();
        match &words[..] {
            [accumulator @ .., "if", "acc", ">", other] => {
                let mut next = HashSet::new();
                let other = other.parse().unwrap();
                let reverse_accumulator = get_reverse(accumulator);
                for acc in accs.into_iter() {
                    if acc <= other {
                        next.insert(acc);
                    }
                    let acc = reverse_accumulator(acc);
                    if acc > other {
                        next.insert(acc);
                    }
                }
                accs = next;
            }
            [accumulator @ .., "if", "acc", "<", other] => {
                let mut next = HashSet::new();
                let other = other.parse().unwrap();
                let reverse_accumulator = get_reverse(accumulator);
                for acc in accs.into_iter() {
                    if acc >= other {
                        next.insert(acc);
                    }
                    let acc = reverse_accumulator(acc);
                    if acc < other {
                        next.insert(acc);
                    }
                }
                accs = next;
            }
            [accumulator @ ..] => {
                let reverse_accumulator = get_reverse(accumulator);
                accs = accs.into_iter().map(reverse_accumulator).collect();
            }
        }
        // dbg!(&accs);
    }
    // dbg!(&accs, &accs.len());
    // None
    Some(accs.len())
}

fn get_reverse(accumulator: &[&str]) -> Box<dyn Fn(i64) -> i64> {
    match accumulator {
        ["acc", "=", "acc", "+", other] | ["acc", "=", other, "+", "acc"] => {
            let other: i64 = other.parse().unwrap();
            Box::new(move |acc| acc - other)
        }
        ["acc", "=", "acc", "-", other] => {
            let other: i64 = other.parse().unwrap();
            Box::new(move |acc| acc + other)
        }
        ["acc", "=", other, "-", "acc"] => {
            let other: i64 = other.parse().unwrap();
            Box::new(move |acc| other - acc)
        }
        _ => panic!(),
    }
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
