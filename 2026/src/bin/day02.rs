use std::{collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("inputs/day02.txt")
        .unwrap()
        .trim()
        .to_string();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

const RED: usize = 1;
const ORANGE: usize = 2;
const YELLOW: usize = 3;
const GREEN: usize = 4;
const BLUE: usize = 5;
const VIOLET: usize = 6;

fn waypoint_value(c: char) -> Option<usize> {
    match c {
        'r' => Some(RED),
        'o' => Some(ORANGE),
        'y' => Some(YELLOW),
        'g' => Some(GREEN),
        'b' => Some(BLUE),
        'v' => Some(VIOLET),
        _ => None,
    }
}

fn part1(input: &str) -> usize {
    let mut prev = RED;
    let mut total = 0;

    for value in input.chars().map(|c| waypoint_value(c).unwrap()) {
        total += if value > prev {
            value - prev
        } else {
            value + VIOLET - prev
        };
        prev = value;
    }

    total
}

const WAYPOINT_COUNT: usize = 6;

fn part2(input: &str) -> usize {
    let mut counts = [0u32; WAYPOINT_COUNT];

    for c in input.chars() {
        counts[waypoint_value(c).unwrap() - 1] += 1;
    }

    let steps = input.len();
    let mut total = 0;
    let mut pos = 0;

    for _ in 0..steps {
        if counts[pos] > 0 {
            total += WAYPOINT_COUNT;
            counts[pos] -= 1;
            continue;
        }
        let next = (1..WAYPOINT_COUNT)
            .map(|d| (pos + WAYPOINT_COUNT - d) % WAYPOINT_COUNT)
            .find(|&p| counts[p] > 0)
            .unwrap();
        total += ((next + WAYPOINT_COUNT - pos) % WAYPOINT_COUNT) as usize;
        pos = next;
        counts[pos] -= 1;
    }

    total
}

// fn part2(input: &str) -> usize {
//     let mut m = HashMap::new();
//     // m.insert(RED, 1);
//     for value in input.chars().map(|c| waypoint_value(c).unwrap()) {
//         *m.entry(value).or_default() += 1;
//     }

//     let mut total_waypoints = input.len();
//     let mut total = 0;
//     let mut cur_pos = RED;
//     let mut next_pos;
//     while total_waypoints > 0 {
//         let cur_count = m.get(&cur_pos).unwrap_or(&0);
//         if *cur_count >= 1 {
//             total += 6;
//         } else {
//             next_pos = cur_pos - 1;
//             if next_pos < RED {
//                 next_pos = VIOLET;
//             }
//             while *m.get(&next_pos).unwrap_or(&0) < 1 {
//                 next_pos -= 1;
//                 if next_pos < RED {
//                     next_pos = VIOLET
//                 }
//             }

//             if next_pos > cur_pos {
//                 total += next_pos - cur_pos;
//             } else {
//                 total += (VIOLET - cur_pos) + next_pos;
//             }
//             cur_pos = next_pos;
//         }

//         *m.entry(cur_pos).or_default() -= 1;
//         total_waypoints -= 1;
//     }

//     total
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example1() {
        let input = "roygbv".to_string();
        assert_eq!(part1(&input), 11);
    }

    #[test]
    fn test_part1_example2() {
        let input = "vbgyor".to_string();
        assert_eq!(part1(&input), 30);
    }

    #[test]
    fn test_part1_example3() {
        let input = "vvvvvv".to_string();
        assert_eq!(part1(&input), 35);
    }

    #[test]
    fn test_part1_real() {
        let input = fs::read_to_string("inputs/day02.txt")
            .unwrap()
            .trim()
            .to_string();
        assert_eq!(3400, part1(&input));
    }

    #[test]
    fn test_part2_example1() {
        let input = "rybryb";
        assert_eq!(32, part2(input));
    }

    #[test]
    fn test_part2_example2() {
        let input = "vrvbvg";
        assert_eq!(33, part2(input));
    }

    #[test]
    fn test_part2_example3() {
        let input = "groovyyoyo";
        assert_eq!(55, part2(input));
    }

    #[test]
    fn test_part2_example4() {
        let input = "roygbvroygbvroygbv";
        assert_eq!(103, part2(input));
    }

    #[test]
    fn test_part2_real() {
        let input = fs::read_to_string("inputs/day02.txt")
            .unwrap()
            .trim()
            .to_string();
        assert_eq!(5599, part2(&input));
    }
}
