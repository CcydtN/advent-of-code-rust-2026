advent_of_code::solution!(4);

use itertools::Itertools;

fn is_len_valid(bytes: &[u8], len: usize) -> bool {
    let mut arr = vec![None; len];
    for (j, byte) in bytes.iter().enumerate() {
        if byte == &b'?' {
            continue;
        }
        if arr[j % len].get_or_insert(byte) != &byte {
            return false;
        }
    }
    true
}

fn find_len(barcode: &[u8]) -> u64 {
    for len in 1..barcode.len() {
        if is_len_valid(&barcode, len) {
            return len as u64;
        }
    }
    barcode.len() as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    input
        .lines()
        // .inspect(|line| {
        //     dbg!(line);
        // })
        .map(|barcode| find_len(barcode.as_bytes()))
        // .inspect(|val| {
        //     dbg!(val);
        // })
        .sum1()
}

pub fn part_two(input: &str) -> Option<u64> {
    let barcode = input.lines().flat_map(str::bytes).collect_vec();
    Some(find_len(&barcode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
