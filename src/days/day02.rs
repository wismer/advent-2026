const LETTERS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run(input: &str) {
    println!("Day 02 Part 1: {}", part1(input));
    println!("Day 02 Part 2: {}", part2(input));
}

fn get_next_waypoint(origin: &char, dest: &char) -> usize {
    if origin == dest {
        6
    } else {
        0
    }
}

pub fn part1(_input: &str) -> i64 {
    let program: Vec<char> = _input.chars().collect();
    let mut order: Vec<char> = "roygbv".to_string().chars().collect();
    let mut dist = 0;
    for c in program {
        if c == order[0] {
            dist += 6;
        } else {
            while c != order[0] {
                order.rotate_left(1);
                dist += 1;
            }
        }
    }

    dist
}

pub fn part2(input: &str) -> i64 {
    let mut counts = [0i64; 6];
    for c in input.chars() {
        if let Some(i) = LETTERS.iter().position(|&l| l == c) {
            counts[i] += 1;
        }
    }

    let mut cur = 0;
    let mut dist = 0;
    while counts.iter().any(|&n| n > 0) {
        for off in [0, 5, 4, 3, 2, 1] {
            let t = (cur + off) % 6;
            if counts[t] > 0 {
                dist += if off == 0 {
                    6
                } else {
                    off as i64
                } + 6 * (counts[t] - 1);
                counts[t] = 0;
                cur = t;
                break;
            }
        }
    }
    dist
}

#[cfg(test)]
mod tests {

use crate::input;

use super::*;

    #[test]
    fn test_part1() {
        let res = input::read_example(2);
        let ans = part1(&res);
        assert_eq!(ans, 16);
    }

    #[test]
    fn test_part2() {
        let d = input::read_example(2);
        assert_eq!(part2(&d), 33);
    }
}
