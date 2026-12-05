use std::{collections::HashSet, str::FromStr};

use anyhow::{Result, anyhow};
use itertools::Itertools;

use crate::Op::Enter;

advent_of_code::solution!(5);

#[derive(Debug)]
enum Op {
    Enter(u64),
    Mul(u64),
    Div(u64),
    Replace(u64, u64),
    Oct,
    Bksp,
}

impl FromStr for Op {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if !s.starts_with('[') && s.ends_with(']') {
            return Err(anyhow!("Missing bracket"));
        }
        let value = &s[1..s.len() - 1];
        if value == "oct" {
            return Ok(Op::Oct);
        }
        if value == "bksp" {
            return Ok(Op::Bksp);
        }
        if value.starts_with('*') {
            return Ok(Op::Mul(value[1..].parse::<u64>()?));
        }
        if value.starts_with('/') {
            return Ok(Op::Div(value[1..].parse::<u64>()?));
        }
        if value.contains("->") {
            let t: [_; 2] = value.splitn(2, "->").collect_array().unwrap();
            return Ok(Op::Replace(t[0].parse()?, t[1].parse()?));
        }
        if let Ok(val) = value.parse::<u64>() {
            return Ok(Enter(val));
        }
        Err(anyhow!("No matching branch"))
    }
}

impl Op {
    fn apply(&self, mut input: u64) -> u64 {
        match self {
            Enter(v) => input * 10 + v,
            Op::Mul(v) => input * v,
            Op::Div(v) => input / v,
            Op::Replace(a, b) => {
                if a == &0 && input == 0 {
                    return *b;
                }
                let mut t = 0;
                let mut pow = 1;
                while input != 0 {
                    let v = input % 10;
                    t += if &v == a { *b } else { v } * pow;
                    input /= 10;
                    pow *= 10;
                }
                t
            }
            Op::Oct => {
                let mut t = 0;
                let mut pow = 1;
                while input != 0 {
                    let v = input % 8;
                    t += v * pow;
                    input /= 8;
                    pow *= 10;
                }
                t
            }
            Op::Bksp => input / 10,
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let tokens = input.split_whitespace().collect_vec();
    // dbg!(tokens);
    let ops = tokens
        .into_iter()
        .map(|v| v.parse::<Op>())
        .collect::<Result<Vec<_>>>()
        .ok()?;

    let mut stack = vec![0];
    let mut set = HashSet::new();
    set.insert(0);
    for _ in 0..3 {
        let mut next = vec![];
        for input in stack {
            for op in &ops {
                let output = op.apply(input);
                if set.insert(output) {
                    next.push(output);
                }
            }
        }
        stack = next;
    }
    Some(set.into_iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let tokens = input.split_whitespace().collect_vec();
    // dbg!(tokens);
    let ops = tokens
        .into_iter()
        .map(|v| v.parse::<Op>())
        .collect::<Result<Vec<_>>>()
        .ok()?;

    let mut stack = vec![0];
    let mut set = HashSet::new();
    set.insert(0);
    while let Some(input) = stack.pop() {
        for op in &ops {
            let output = op.apply(input);
            if output > 9999 {
                continue;
            }
            if set.insert(output) {
                stack.push(output);
            }
        }
    }
    Some(set.into_iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
