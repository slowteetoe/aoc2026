use std::collections::BTreeMap;

use itertools::Itertools;

advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let colors = BTreeMap::from([
        (('r', 'r'), 6),
        (('r', 'o'), 1),
        (('r', 'y'), 2),
        (('r', 'g'), 3),
        (('r', 'b'), 4),
        (('r', 'v'), 5),
        (('o', 'o'), 6),
        (('o', 'y'), 1),
        (('o', 'g'), 2),
        (('o', 'b'), 3),
        (('o', 'v'), 4),
        (('o', 'r'), 5),
        (('y', 'y'), 6),
        (('y', 'g'), 1),
        (('y', 'b'), 2),
        (('y', 'v'), 3),
        (('y', 'r'), 4),
        (('y', 'o'), 5),
        (('g', 'g'), 6),
        (('g', 'b'), 1),
        (('g', 'v'), 2),
        (('g', 'r'), 3),
        (('g', 'o'), 4),
        (('g', 'y'), 5),
        (('b', 'b'), 6),
        (('b', 'v'), 1),
        (('b', 'r'), 2),
        (('b', 'o'), 3),
        (('b', 'y'), 4),
        (('b', 'g'), 5),
        (('v', 'v'), 6),
        (('v', 'r'), 1),
        (('v', 'o'), 2),
        (('v', 'y'), 3),
        (('v', 'g'), 4),
        (('v', 'b'), 5),
    ]);

    let program = input.trim().chars().collect_vec();
    let mut dist = 0u64;
    let mut curr = 'r';
    for next_color in program {
        dist += colors.get(&(curr, next_color)).unwrap();
        curr = next_color;
    }
    Some(dist)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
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

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
