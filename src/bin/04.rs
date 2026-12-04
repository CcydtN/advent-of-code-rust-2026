use itertools::Itertools;

advent_of_code::solution!(4);

fn part_one_impl(line: &str) -> Option<u64> {
    let bytes = line.as_bytes();
    let len = bytes.len();
    'outer: for i in 1..=len {
        let mut arr = vec![None; i];
        for (j, byte) in bytes.iter().enumerate() {
            if byte == &b'?' {
                continue;
            }
            if arr[j % i].get_or_insert(byte) != &byte {
                continue 'outer;
            }
        }
        return Some(i as u64);
    }
    None
}

pub fn part_one(input: &str) -> Option<u64> {
    input
        .lines()
        // .inspect(|line| {
        //     dbg!(line);
        // })
        .map(|line| part_one_impl(line).unwrap())
        // .inspect(|val| {
        //     dbg!(val);
        // })
        .sum1()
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
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
