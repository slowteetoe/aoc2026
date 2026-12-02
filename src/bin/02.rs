use std::collections::BTreeMap;

advent_of_code::solution!(2);

pub fn process(input: &str) -> u64 {
    let map = BTreeMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut pos = 0;
    for c in input.trim().chars() {
        let stage = pos / 6;
        let next = map[&c];
        let same_stage_candidate = stage * 6 + next;
        let next_stage_candidate = (stage + 1) * 6 + next;
        pos = if pos < same_stage_candidate {
            same_stage_candidate
        } else {
            next_stage_candidate
        };
    }
    pos
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(process(input))
}

pub fn part_two(input: &str) -> Option<u64> {
    //     let colors = BTreeMap::from([
    //         (('r', 'r'), 6),
    //         (('r', 'o'), 1),
    //         (('r', 'y'), 2),
    //         (('r', 'g'), 3),
    //         (('r', 'b'), 4),
    //         (('r', 'v'), 5),
    //         (('o', 'o'), 6),
    //         (('o', 'y'), 1),
    //         (('o', 'g'), 2),
    //         (('o', 'b'), 3),
    //         (('o', 'v'), 4),
    //         (('o', 'r'), 5),
    //         (('y', 'y'), 6),
    //         (('y', 'g'), 1),
    //         (('y', 'b'), 2),
    //         (('y', 'v'), 3),
    //         (('y', 'r'), 4),
    //         (('y', 'o'), 5),
    //         (('g', 'g'), 6),
    //         (('g', 'b'), 1),
    //         (('g', 'v'), 2),
    //         (('g', 'r'), 3),
    //         (('g', 'o'), 4),
    //         (('g', 'y'), 5),
    //         (('b', 'b'), 6),
    //         (('b', 'v'), 1),
    //         (('b', 'r'), 2),
    //         (('b', 'o'), 3),
    //         (('b', 'y'), 4),
    //         (('b', 'g'), 5),
    //         (('v', 'v'), 6),
    //         (('v', 'r'), 1),
    //         (('v', 'o'), 2),
    //         (('v', 'y'), 3),
    //         (('v', 'g'), 4),
    //         (('v', 'b'), 5),
    //     ]);
    //
    //     let mut program = input.trim().chars();
    //     dbg!(&program);
    //     let mut dist = 0u64;
    //     let mut curr = 'r';
    //     let mut char_count = program.clone().counts();
    //     let mut new_program = vec![];
    //     // reorder the program
    //     let ord = &['r', 'o', 'y', 'g', 'b', 'v'];
    //     loop {
    //         if let Some(c) = program.next() {
    //             // always prefer same char
    //             let mut ord = ord.iter().cycle().skip_while(|&&c| c != curr);
    //             println!("iterator moved to correct position (I think?)");
    //             loop {
    //                 let candidate = ord.next().unwrap();
    //                 dbg!(&candidate, &char_count[candidate]);
    //                 if char_count.contains_key(candidate) && char_count[candidate] > 0 {
    //                     new_program.push(candidate);
    //                     char_count.entry(*candidate).and_modify(|v| *v -= 1);
    //                     break;
    //                 }
    //             }
    //         } else {
    //             println!("nothing left in the program");
    //             break;
    //         }
    //     }
    //     dbg!(new_program);
    //
    //     Some(dist)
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

    #[rstest]
    #[case("vrvbvg", "rvvvbg", 33)]
    fn test_part_two(#[case] input: &str, #[case] expected_program: &str, #[case] expected: u64) {
        let result = part_two(input);
        assert_eq!(result, Some(expected));
    }
}
