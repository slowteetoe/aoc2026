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

// find longest cycle, returning (start, length)
fn z_longest_search(s: &str) -> Option<(usize, usize, &str)> {
    let bytes = s.as_bytes();
    let n = bytes.len();
    // (total_length, start_index, period)
    let mut best = (0, 0, 0);

    for start in 0..n {
        // Early exit if remaining substring can't beat current best
        if n - start <= best.0 {
            break;
        }

        let sub = &bytes[start..];
        let m = sub.len();
        let mut z = vec![0; m];
        let (mut l, mut r) = (0, 0);

        for k in 1..m {
            if k <= r {
                z[k] = (r - k + 1).min(z[k - l]);
            }
            while k + z[k] < m && sub[z[k]] == sub[k + z[k]] {
                z[k] += 1;
            }
            if k + z[k] - 1 > r {
                l = k;
                r = k + z[k] - 1;
            }

            // Require at least two full occurrences (z[k] >= k) to form a valid cycle
            if z[k] >= k {
                let total_len = k + z[k];
                if total_len > best.0 {
                    best = (total_len, start, k);
                }
            }
        }
    }

    if best.0 > 0 {
        Some((best.1, best.0, &s[best.1..best.1 + best.2]))
    } else {
        None
    }
}

pub fn part_two(input: &str) -> Option<String> {
    // same as part 1, but the password start is 100000000000060
    // which means it's likely we can't _actually_ allocate that and need to either
    // do something like a ring buffer or there's a repeating pattern
    // given that we're going to have to index 100_000_000_000_060 otherwise, it's probably the latter...
    let (seed, start, len) = parse_input(input, Some(100000000000000));
    let mut password = seed.chars().collect_vec();

    // sure looks like there's a pattern...
    for n in 1..350 {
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
    let password = password.iter().join("");

    if let Some((start, len, cycle)) = z_longest_search(&password) {
        println!("found {cycle} at {start} consisting of {len} chars");
    } else {
        println!("bummer, something is wrong");
    }
    // hmm... z is slow, and getting different results based on how long the input string is
    // found dmqjtwm at 745 (100)
    // found wmdjrptwq at 8514 (200)
    // found wqmdjrpttjq at 24528 (250)
    // found mdjrptwqmdjrpttjqmdjrpmw at 31348 (300)
    // found rptwqmdjrpttjqmdjrpmwtjqmdj at 49102 (350)
    // dbg!(&password);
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
