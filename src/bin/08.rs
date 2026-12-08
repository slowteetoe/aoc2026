use itertools::Itertools;

advent_of_code::solution!(8);

pub fn part_one(input: &str) -> Option<String> {
    let mut it = input.lines();
    let seed = it.next().unwrap().replace("Seed: ", "");
    let start = it
        .next()
        .unwrap()
        .replace("Password start: ", "")
        .parse::<usize>()
        .unwrap();
    let len = it
        .next()
        .unwrap()
        .replace("Password length: ", "")
        .parse::<usize>()
        .unwrap();

    let mut password = seed.chars().collect_vec();

    for n in 1.. {
        let from = n - 1..2 * n - 1;
        let old_len = password.len();

        password.extend_from_within(from); // nifty!
        password[old_len..].reverse();
        if password.len() >= start + len {
            return Some(password[start - 1..start - 1 + len].iter().collect());
        }
    }
    None
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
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
        assert_eq!(result, None);
    }
}
