use rayon::prelude::*;

advent_of_code::solution!(4);

pub fn find_instruction_length(barcode: &[u8]) -> usize {
    // try increasing patterns until one works, we don't actually have to figure out '?' replacements
    (1..=barcode.len())
        .find(|&instr_count| fits(barcode, instr_count))
        .unwrap()
}

fn fits(barcode: &[u8], instr_count: usize) -> bool {
    (0..instr_count).all(|slot| {
        let mut resolved = barcode[slot..]
            .iter()
            .step_by(instr_count)
            .filter(|&&color| color != b'?');
        match resolved.next() {
            // make sure all match the resolved color
            Some(orig) => resolved.all(|color| color == orig),
            None => true, // filtered out, so these are only '?'
        }
    })
}

pub fn part_one(input: &str) -> Option<u64> {
    let answer = input
        .trim()
        .par_lines()
        .map(|line| find_instruction_length(line.as_bytes()) as u64)
        .sum();
    Some(answer)
}

pub fn part_two(input: &str) -> Option<u64> {
    let big_barcode = input.replace("\n", "");
    // dbg!(&big_barcode);
    let answer = find_instruction_length(big_barcode.as_bytes()) as u64;
    Some(answer)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("??????", 1)]
    #[case("???v???", 1)]
    #[case("?rv", 2)]
    #[case("rgb", 3)]
    fn test_single_instructions(#[case] input: &str, #[case] expected: usize) {
        let result = find_instruction_length(input.as_bytes());
        assert_eq!(result, expected);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(29));
    }
}
