use std::collections::BTreeMap;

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

pub fn part_two(input: &str) -> Option<u64> {
    // credit to guthrie https://github.com/johnhurt/Advent-2026/blob/main/src/bin/02.rs for this
    //
    // we don't actually need to re-order the program
    //
    // intuitively, given "roygbv" (6 letters)
    // If we had all 6 chars in the input, we would just need to know how large the input is
    // the letters on a reordered program will be sorted in order to maximize the distance
    // - every repetition of a letter is 6 (e.g. 'r' -> 'r')
    // - every transition from the current letter to the next letter is 5 (e.g. 'y' -> 'o')
    // we'll transition letter groups 5 times (number of total letters minus the current one) so 5x5=25
    //
    // Since we don't, we have to find the loss

    let lowest = input
        .trim()
        .chars()
        .filter_map(|c| "roygbv".find(c))
        .filter(|&idx| idx > 0) // filter out reds
        .min();

    let loss = lowest.map_or(0, |i| 6 - i);

    Some((input.len() * 6 - loss) as u64)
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
}
