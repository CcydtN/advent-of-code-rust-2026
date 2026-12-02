use itertools::Itertools;

advent_of_code::solution!(2);

fn lookup(c: char) -> u8 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let program = input.trim().chars().map(lookup).collect_vec();
    // dbg!(program);
    let mut current = 0u8;
    let mut sum = 0u64;
    for dest in program {
        if dest <= current {
            sum += (dest + 6u8 - current) as u64;
        } else {
            sum += (dest - current) as u64;
        }
        current = dest;
    }
    Some(sum)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = &advent_of_code::template::read_file("examples", DAY);
        let mut lines = input.lines();
        assert_eq!(part_one(lines.next().unwrap()), Some(16));
        assert_eq!(part_one(lines.next().unwrap()), Some(11));
        assert_eq!(part_one(lines.next().unwrap()), Some(30));
        assert_eq!(part_one(lines.next().unwrap()), Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
