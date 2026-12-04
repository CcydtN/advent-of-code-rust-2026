use std::collections::BTreeSet;

use itertools::Itertools;

advent_of_code::solution!(4);

fn part_one_impl(line: &str) -> Option<u64> {
    let bytes = line.as_bytes();
    let len = bytes.len();
    for i in 1..=len {
        if is_len_valid(bytes, i) {
            return Some(i as u64);
        }
    }
    None
}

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

fn index(c: &u8) -> Vec<usize> {
    match c {
        b'r' => vec![0],
        b'o' => vec![1],
        b'y' => vec![2],
        b'g' => vec![3],
        b'b' => vec![4],
        b'v' => vec![5],
        _ => (0..6).collect_vec(),
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let barcode = input.lines().flat_map(str::bytes).collect_vec();
    // let mut possible_len = BTreeSet::new();
    // let mut indexs = [const { vec![] }; 6];
    // for (i, c) in barcode.iter().enumerate() {
    //     for slot in index(c) {
    //         for past in &indexs[slot] {
    //             possible_len.insert(i - past);
    //         }
    //         indexs[slot].push(i);
    //     }
    // }
    // for len in possible_len {
    for len in 1..barcode.len() {
        if is_len_valid(&barcode, len) {
            return Some(len as u64);
        }
    }
    None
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
