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

pub fn part_one(input: &str) -> Option<String> {
    let input = input.parse::<Input>().ok()?;
    // dbg!(&input);
    let mut tmp = (0..input.seed.len()).collect_vec();

    // (n * (n+1)) / 2 = len
    let magic_num = (input.start + input.len) * 2;
    let n = match (1..magic_num.isqrt())
        .collect_vec()
        .binary_search(&magic_num)
    {
        Ok(val) => val + 1,
        Err(val) => val + 1,
    };

    for i in 0..n {
        for j in (0..i + 1).rev() {
            tmp.push(tmp[i + j]);
        }
    }
    // dbg!(&tmp);
    let bytes = input.seed.as_bytes();
    Some(
        tmp[input.start - 1..input.start + input.len - 1]
            .into_iter()
            .map(|&i| bytes[i] as char)
            .collect::<String>(),
    )
}

pub fn part_two(input: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
