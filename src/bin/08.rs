use anyhow::anyhow;
use itertools::Itertools;
use std::str::FromStr;

advent_of_code::solution!(8);

#[derive(Debug)]
struct Input {
    seed: String,
    start: usize,
    len: usize,
}

impl FromStr for Input {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lines: [_; 3] = s.lines().collect_array().ok_or(anyhow!("Not 3 line"))?;
        Ok(Self {
            seed: lines[0].split_whitespace().last().unwrap().parse()?,
            start: lines[1].split_whitespace().last().unwrap().parse()?,
            len: lines[2].split_whitespace().last().unwrap().parse()?,
        })
    }
}

fn resolve(seed: &[u8], position: usize) -> u8 {
    if position <= seed.len() {
        return seed[position - 1];
    }
    let mut start = 0;
    let mut end = seed.len();
    let mut count = 0;
    while end < position {
        count += 1;
        start = end;
        end = start + count;
    }
    // dbg!(position, start, end, count);
    resolve(seed, count + end - position)
}

pub fn part_one(input: &str) -> Option<String> {
    let input = input.parse::<Input>().ok()?;
    // dbg!(&input);
    let bytes = input.seed.as_bytes();
    Some(
        (input.start..input.start + input.len)
            .map(|v| resolve(bytes, v) as char)
            .collect::<String>(),
    )
}

pub fn part_two(input: &str) -> Option<String> {
    let input = {
        let mut tmp = input.parse::<Input>().ok()?;
        tmp.start += 100000000000000;
        tmp
    };
    let bytes = input.seed.as_bytes();
    Some(
        (input.start..input.start + input.len)
            .map(|v| resolve(bytes, v) as char)
            .collect::<String>(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve() {
        for (pos, &expect) in (6..=8).zip("acb".as_bytes()) {
            assert_eq!(resolve("abcde".as_bytes(), pos), expect)
        }
        for (pos, &expect) in (60..68).zip("dceacbed".as_bytes()) {
            assert_eq!(resolve("abcde".as_bytes(), pos), expect)
        }
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
