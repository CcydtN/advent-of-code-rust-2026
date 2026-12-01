advent_of_code::solution!(1);

use itertools::Itertools;

fn parse_input(input: &str) -> Option<Vec<u64>> {
    input.lines().map(|line| line.parse::<u64>().ok()).collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let ids = parse_input(input)?;
    // println!("{ids:?}");

    let counts = ids.into_iter().counts();
    // println!("{counts:?}");

    let result = counts
        .into_iter()
        .k_largest_by_key(3, |&(_, count)| count)
        .map(|(value, _)| value)
        .product();
    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let ids = parse_input(input)?;
    // println!("{ids:?}");

    let counts = ids.into_iter().counts();
    // println!("{counts:?}");

    let result = counts
        .into_iter()
        .k_smallest_by_key(3, |&(_, count)| count)
        .map(|(value, _)| value)
        .product();
    Some(result)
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
