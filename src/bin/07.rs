use std::collections::HashMap;

use scan_fmt::scan_fmt;

advent_of_code::solution!(7);

#[derive(Debug, Clone)]
enum Hint {
    Exact(i64, i64),
    From(String, i64, i64),
    Between(String, String),
}

fn resolve(id: &str, map: &mut HashMap<String, Hint>) -> (i64, i64) {
    match map.get(id).unwrap().clone() {
        Hint::Exact(x, y) => (x, y),
        Hint::From(from, i, j) => {
            let (x, y) = resolve(&from, map);
            let ret = (x + i, y + j);
            map.insert(id.to_string(), Hint::Exact(ret.0, ret.1));
            // dbg!(id, ret);
            ret
        }
        Hint::Between(a, b) => {
            let (a_x, a_y) = resolve(&a, map);
            let (b_x, b_y) = resolve(&b, map);
            let ret = ((a_x + b_x) / 2, (a_y + b_y) / 2);
            map.insert(id.to_string(), Hint::Exact(ret.0, ret.1));
            // dbg!(id, ret);
            ret
        }
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let mut map = HashMap::new();
    for line in input.lines() {
        if let Ok((id, x, y)) = scan_fmt!(line, "{} is at {},{}", String, i64, i64) {
            map.insert(id, Hint::Exact(x, y));
        } else if let Ok((id, i, j, from)) =
            scan_fmt!(line, "{} is {},{} from {}", String, i64, i64, String)
        {
            map.insert(id, Hint::From(from, i, j));
        } else if let Ok((id, a, b)) =
            scan_fmt!(line, "{} is between {} and {}", String, String, String)
        {
            map.insert(id, Hint::Between(a, b));
        } else {
            panic!();
        }
    }

    let (x, y) = resolve("SHOVEL", &mut map);
    Some(format!("{x},{y}"))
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
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
