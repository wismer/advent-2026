use std::collections::HashMap;

pub fn run(input: &str) {
    println!("Day 01 Part 1: {}", part1(input));
    println!("Day 01 Part 2: {}", part2(input));
}

pub fn part1(_input: &str) -> i64 {
    let data: Vec<i64> = _input.lines().map(|n| n.parse().unwrap_or(0)).collect();
    let mut hm: HashMap<i64, u8> = HashMap::new();

    for supp in data {
        match hm.get_mut(&supp) {
            Some(n) => *n += 1,
            None => {
                hm.insert(supp, 1);
            }
        }
    }

    let mut sorted: Vec<(i64, u8)> = hm.into_iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(&b.1));
    sorted.reverse();

    sorted.iter().take(3).into_iter().map(|(k, _)| k).product()
}

pub fn part2(_input: &str) -> i64 {
    let data: Vec<i64> = _input.lines().map(|n| n.parse().unwrap_or(0)).collect();
    let mut hm: HashMap<i64, u8> = HashMap::new();

    for supp in data {
        match hm.get_mut(&supp) {
            Some(n) => *n += 1,
            None => {
                hm.insert(supp, 1);
            }
        }
    }

    let mut sorted: Vec<(i64, u8)> = hm.into_iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(&b.1));
    // sorted.reverse();
    sorted.iter().take(3).into_iter().map(|(k, _)| k).product()
}

#[cfg(test)]
mod tests {

use super::*;
    use crate::input;

    #[test]
    fn test_part1() {
        let data = input::read_example(1);
        let product = part1(&data);
        assert_eq!(product, 186276);
    }

    #[test]
    fn test_part2() {
        let data = input::read_example(1);
        assert_eq!(part2(&data), 193050);
    }
}
