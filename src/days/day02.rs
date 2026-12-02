use std::collections::HashMap;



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

fn create_map() -> HashMap<char, (u8, [(u8, char); 5])> {
    let mut hm: HashMap<char, (u8, [(u8, char); 5])> = HashMap::new();

    hm
}

pub fn part2(_input: &str) -> i64 {
    let program: Vec<char> = _input.chars().collect();
    let mut hm: HashMap<char, (u8, [u8; 6])> = HashMap::new();
    let ltrs: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut scores: [u8; 6] = [6, 1, 2, 3, 4, 5]; 
    for (i, ltr) in ltrs.iter().enumerate() {
        let score = scores[i];
        let scs = scores.clone();

        hm.insert(*ltr, (0, scs));
        
    }
    // 
    
    0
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
        // assert_eq!(part2(&data), 193050);
    }
}
