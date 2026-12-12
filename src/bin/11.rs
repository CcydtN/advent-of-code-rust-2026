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

pub fn part_two(input: &str) -> Option<u64> {
    None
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
        assert_eq!(result, None);
    }
}
