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

pub fn part_two(input: &str) -> Option<String> {
    let mut symbols = vec![];
    for line in input.lines() {
        if let Ok((id, x, y)) = scan_fmt!(line, "{} is at {},{}", String, i64, i64) {
            symbols.push(id.to_string());
        } else if let Ok((id, i, j, from)) =
            scan_fmt!(line, "{} is {},{} from {}", String, i64, i64, String)
        {
            symbols.push(id.to_string());
            symbols.push(from.to_string());
        } else if let Ok((id, a, b)) =
            scan_fmt!(line, "{} is between {} and {}", String, String, String)
        {
            symbols.push(id.to_string());
            symbols.push(a.to_string());
            symbols.push(b.to_string());
        } else {
            panic!();
        }
    }
    symbols.sort();
    symbols.dedup();

    let mut matrix = vec![];
    let line_count = input.lines().count();
    matrix.reserve(line_count);
    let symbol_count = symbols.len();
    for line in input.lines() {
        let mut row = vec![0i128; symbol_count + 2];
        if let Ok((id, x, y)) = scan_fmt!(line, "{} is at {},{}", String, i64, i64) {
            let pos = symbols.binary_search(&id).unwrap();
            row[pos] = 1;
            row[symbol_count] = i128::from(x);
            row[symbol_count + 1] = i128::from(y);
        } else if let Ok((to, i, j, from)) =
            scan_fmt!(line, "{} is {},{} from {}", String, i64, i64, String)
        {
            let pos = symbols.binary_search(&from).unwrap();
            row[pos] = -1;
            let pos = symbols.binary_search(&to).unwrap();
            row[pos] = 1;
            row[symbol_count] = i128::from(i);
            row[symbol_count + 1] = i128::from(j);
        } else if let Ok((id, a, b)) =
            scan_fmt!(line, "{} is between {} and {}", String, String, String)
        {
            let pos = symbols.binary_search(&id).unwrap();
            row[pos] = -2;
            let pos = symbols.binary_search(&a).unwrap();
            row[pos] = 1;
            let pos = symbols.binary_search(&b).unwrap();
            row[pos] = 1;
        } else {
            panic!();
        }
        matrix.push(row);
    }

    let pivot_rows = eliminate(&mut matrix, symbol_count);
    let target = symbols.binary_search(&"X".to_string()).ok()?;
    let row = &matrix[pivot_rows[target]?];
    // A non-zero entry in another symbol column means X depends on a free symbol.
    if (0..symbol_count).any(|column| column != target && row[column] != 0) {
        return None;
    }
    let pivot = row[target];
    Some(format!(
        "{},{}",
        row[symbol_count] / pivot,
        row[symbol_count + 1] / pivot
    ))
}

/// Integer Gauss-Jordan elimination on an augmented matrix. Each updated row is divided
/// by its gcd, because the entries of plain fraction-free elimination overflow `i128` on
/// the real input (800+ symbols).
/// Returns, for each symbol column, the row that holds its pivot, or None for a free symbol.
fn eliminate(matrix: &mut [Vec<i128>], symbol_count: usize) -> Vec<Option<usize>> {
    let mut pivot_rows = vec![None; symbol_count];
    let mut next_row = 0;
    for column in 0..symbol_count {
        let Some(found) = (next_row..matrix.len()).find(|&row| matrix[row][column] != 0) else {
            continue;
        };
        matrix.swap(next_row, found);
        let pivot = matrix[next_row][column];
        for row in 0..matrix.len() {
            let factor = matrix[row][column]; // saved: this cell is overwritten below
            if row == next_row || factor == 0 {
                continue;
            }
            let mut divisor = 0;
            for cell in 0..matrix[row].len() {
                let value = pivot * matrix[row][cell] - factor * matrix[next_row][cell];
                matrix[row][cell] = value;
                divisor = gcd(divisor, value.abs());
            }
            if divisor > 1 {
                matrix[row].iter_mut().for_each(|value| *value /= divisor);
            }
        }
        pivot_rows[column] = Some(next_row);
        next_row += 1;
    }
    pivot_rows
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a } else { gcd(b, a % b) }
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
