use itertools::Itertools;

advent_of_code::solution!(8);

fn parse_input(input: &str, increment: Option<u64>) -> (String, u64, u64) {
    let increment = increment.unwrap_or(0);
    let mut it = input.lines();
    let seed = it.next().unwrap().replace("Seed: ", "");
    let start = it
        .next()
        .unwrap()
        .replace("Password start: ", "")
        .parse::<u64>()
        .unwrap();
    let len = it
        .next()
        .unwrap()
        .replace("Password length: ", "")
        .parse::<u64>()
        .unwrap();
    (seed, start + increment, len)
}

pub fn part_one(input: &str) -> Option<String> {
    let (seed, start, len) = parse_input(input, None);
    let mut password = seed.chars().collect_vec();

    for n in 1.. {
        let from = n - 1..2 * n - 1;
        let old_len = password.len();

        password.extend_from_within(from); // nifty!
        password[old_len..].reverse();
        if password.len() as u64 >= start + len {
            return Some(
                // usize casts are ok since part 1 is small
                password[(start as usize - 1)..(start as usize - 1 + len as usize)]
                    .iter()
                    .collect(),
            );
        }
    }
    None
}

fn char_at(seed: &[u8], mut pos: u64) -> char {
    let l = seed.len() as u64;
    while pos >= l {
        let q = pos - l;
        // we want the largest n with n(n-1)/2 <= q so n <= (1 + √(1 + 8q)) / 2
        let n = (1 + (8 * q + 1)).isqrt().div_ceil(2);
        let k = q - n * (n - 1) / 2;
        pos = 2 * n - 2 - k;
    }
    seed[pos as usize] as char
}

pub fn part_two(input: &str) -> Option<String> {
    // same as part 1, but the password start is 100000000000060
    // there's no regularly repeating cycle so have to try something else... maths!
    let (seed, start, len) = parse_input(input, Some(100_000_000_000_000));

    let answer = (start - 1..start - 1 + len)
        .map(|p| char_at(seed.as_bytes(), p))
        .collect();

    Some(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(String::from("dceacbed")));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(String::from("edebcaac")));
    }
}
