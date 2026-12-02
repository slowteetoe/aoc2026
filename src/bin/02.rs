use std::{
    collections::{BTreeMap, HashMap},
    iter::repeat_n,
};

use itertools::Itertools;

advent_of_code::solution!(2);

pub fn process(input: &str) -> u64 {
    let map = BTreeMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut pos = 0;
    for c in input.trim().chars() {
        let next = map[&c];

        let stage = pos / 6;
        let same_stage_candidate = stage * 6 + next;
        let next_stage_candidate = (stage + 1) * 6 + next;
        pos = if pos < same_stage_candidate {
            same_stage_candidate
        } else {
            next_stage_candidate
        };

        // interestingly, this branching approach is actually faster than the modular arithmetic attempt of
        // pos += (next + 5 - pos % 6) % 6 + 1;
    }
    pos
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(process(input))
}

fn reorder_program(mut distribution: HashMap<char, usize>) -> String {
    let d = &['r', 'o', 'y', 'g', 'b', 'v'];
    let total_chars = distribution.values().sum();
    // start is always the 'r'
    let mut curr = 'r';
    let mut out = "r".repeat(distribution[&'r']);
    distribution.remove_entry(&'r');
    while out.len() < total_chars {
        // grab the next "furthest" char that has a value
        let mut it = d.iter().cycle().skip_while(|&c| *c != curr);
        let mut skip = 5;
        loop {
            let next = it.nth(skip).unwrap();
            skip -= 1;
            if distribution.contains_key(next) {
                out.extend(repeat_n(next, distribution[next]));
                distribution.remove_entry(next);
                curr = *next;
                break;
            }
        }
    }
    out
}

pub fn part_two(input: &str) -> Option<u64> {
    let distribution = input.trim().chars().counts();
    let new_program = reorder_program(distribution);
    Some(process(&new_program))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_part_one(#[case] input: &str, #[case] expected: u64) {
        let result = part_one(input);
        assert_eq!(result, Some(expected));
    }

    #[rstest]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_part_two(#[case] input: &str, #[case] expected: u64) {
        let result = part_two(input);
        assert_eq!(result, Some(expected));
    }

    #[rstest]
    #[case("vrvbvg", "rvvvbg")]
    fn test_reordering(#[case] input: &str, #[case] expected: &str) {
        let result = reorder_program(input.chars().counts());
        assert_eq!(result, expected);
    }
}
