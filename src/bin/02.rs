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
    let counts = {
        let mut tmp = [0; 6];
        for c in input.trim().chars() {
            tmp[lookup(c) as usize] += 1;
        }
        tmp
    };

    let magic_dests = [0u8, 5u8, 4u8, 3u8, 2u8, 1u8];
    let mut current = 0u8;
    let mut sum = 0u64;
    for dest in magic_dests {
        // dbg!(dest);
        if counts[dest as usize] == 0 {
            continue;
        }
        if dest <= current {
            sum += (dest + 6u8 - current) as u64;
        } else {
            sum += (dest - current) as u64;
        }
        current = dest;
        sum += 6 * (counts[dest as usize] - 1);
    }
    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = &advent_of_code::template::read_file_part("examples", DAY, 1);
        let mut lines = input.lines();
        assert_eq!(part_one(lines.next().unwrap()), Some(16));
        assert_eq!(part_one(lines.next().unwrap()), Some(11));
        assert_eq!(part_one(lines.next().unwrap()), Some(30));
        assert_eq!(part_one(lines.next().unwrap()), Some(35));
    }

    #[test]
    fn test_part_two() {
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        let mut lines = input.lines();
        assert_eq!(part_two(lines.next().unwrap()), Some(32));
        assert_eq!(part_two(lines.next().unwrap()), Some(33));
        assert_eq!(part_two(lines.next().unwrap()), Some(55));
        assert_eq!(part_two(lines.next().unwrap()), Some(103));
    }
}
