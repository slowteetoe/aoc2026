use std::{cmp::Reverse, collections::HashMap};

use itertools::Itertools;

advent_of_code::solution!(1);

fn grab_3<K: Ord>(
    counts: HashMap<u64, usize>,
    selection_fn: impl Fn(u64, usize) -> K,
) -> Option<u64> {
    let answer = counts
        .into_iter()
        .k_smallest_by_key(3, |&(val, count)| selection_fn(val, count))
        .map(|(k, _)| k)
        .product::<u64>();
    Some(answer)
}

pub fn part_one(input: &str) -> Option<u64> {
    let counts = input
        .trim()
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .counts();

    let selection_fn = |val, count| (Reverse(count), val);
    grab_3(counts, selection_fn)
}

pub fn part_two(input: &str) -> Option<u64> {
    // lame, part 1 but reversed
    let counts = input
        .trim()
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .counts();

    let selection_fn = |key, count| (count, key);
    grab_3(counts, selection_fn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
