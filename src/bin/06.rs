use std::collections::HashSet;

use itertools::Itertools;

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    // maybe we can just track what has the most connections?
    let mut m = HashSet::new();
    input.trim().lines().for_each(|line| {
        let (num, rhs) = line.split_once("-").unwrap();
        rhs.split(",").for_each(|connection| {
            m.insert((num, connection));
            m.insert((connection, num));
        });
    });
    let most_connected = m
        .iter()
        .map(|&(a, _)| a)
        .counts()
        .into_iter()
        .max_by_key(|&(_, n)| n);

    // 1061
    // nope, gonna have to try something different
    Some(most_connected.unwrap().0.parse().unwrap())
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
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
