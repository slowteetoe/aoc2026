use std::collections::BTreeMap;

use itertools::Itertools;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let answer = input
        .trim()
        .lines()
        .fold(BTreeMap::<String, u32>::new(), |mut acc, line| {
            acc.entry(line.to_owned())
                .and_modify(|v| *v += 1)
                .or_insert(0);
            acc
        })
        .into_iter()
        .sorted_by(|(_k1, v1), (_k2, v2)| v2.cmp(v1))
        .take(3)
        .map(|(k, _)| k.parse::<u64>().unwrap())
        .reduce(|acc, val| acc * val)
        .unwrap();

    Some(answer)
}

pub fn part_two(input: &str) -> Option<u64> {
    // lame, part 1 but reversed
    let answer = input
        .trim()
        .lines()
        .fold(BTreeMap::<String, u32>::new(), |mut acc, line| {
            acc.entry(line.to_owned())
                .and_modify(|v| *v += 1)
                .or_insert(0);
            acc
        })
        .into_iter()
        .sorted_by(|(_k1, v1), (_k2, v2)| v1.cmp(v2))
        .take(3)
        .map(|(k, _)| k.parse::<u64>().unwrap())
        .reduce(|acc, val| acc * val)
        .unwrap();

    Some(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
