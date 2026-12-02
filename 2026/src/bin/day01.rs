use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let ls = read_file();
    println!("{}", part1(&ls));
    println!("{}", part2(&ls));
}

fn read_file() -> Vec<i32> {
    let file = File::open("inputs/day01.txt").unwrap();
    let reader = BufReader::new(file);

    reader
        .lines()
        .map(|l| l.unwrap().trim().parse().unwrap())
        .collect()
}

fn part1(input: &[i32]) -> i32 {
    let mut m = HashMap::new();
    for i in input {
        let count = m.entry(i).or_insert(0);
        *count += 1;
    }

    let first = *m.iter().max_by_key(|p| p.1).unwrap().0;
    m.remove_entry(first);

    let second = *m.iter().max_by_key(|p| p.1).unwrap().0;
    m.remove_entry(second);

    let third = *m.iter().max_by_key(|p| p.1).unwrap().0;

    return first * second * third;
}

fn part2(input: &[i32]) -> i32 {
    let mut m = HashMap::new();
    for i in input {
        let count = m.entry(i).or_insert(0);
        *count += 1;
    }

    let first = *m.iter().min_by_key(|p| p.1).unwrap().0;
    m.remove_entry(first);

    let second = *m.iter().min_by_key(|p| p.1).unwrap().0;
    m.remove_entry(second);

    let third = *m.iter().min_by_key(|p| p.1).unwrap().0;

    return first * second * third;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example() {
        let input = [
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        assert_eq!(part1(&input), 186276);
    }

    #[test]
    fn test_part1_real() {
        let ls = read_file();
        assert_eq!(part1(&ls), 76923790)
    }

    #[test]
    fn test_part2_example() {
        let input = [
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        assert_eq!(part2(&input), 193050);
    }

    #[test]
    fn test_part2_real() {
        let ls = read_file();
        assert_eq!(part2(&ls), 117046800);
    }
}
