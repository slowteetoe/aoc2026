use std::collections::HashSet;

use crate::Button::{Append, Backspace, Divide, Multiply, Octal};

advent_of_code::solution!(5);

#[derive(Debug, Clone)]
pub enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace { from: usize, to: usize },
    Octal,
    Backspace,
}

pub fn push_buttons(buttons: &Vec<&Button>) -> usize {
    buttons
        .iter()
        .fold(0, |acc, &button| push_next_button(acc, button))
}

// this will allow values > 9999
pub fn push_next_button(val: usize, button: &Button) -> usize {
    match button {
        Append(v) => val * 10usize.pow(v.checked_ilog10().map_or(1, |d| d + 1)) + v,
        Multiply(v) => {
            if val == 0 {
                0
            } else {
                val * *v
            }
        }
        Divide(v) => val / v,
        Button::Replace { from, to } => replace(val, *from, *to),
        Octal => to_octal_and_back(val),
        Backspace => val / 10,
    }
}

// num digits (0 = a digit)
fn digits(n: usize) -> u32 {
    n.checked_ilog10().map_or(1, |d| d + 1)
}

#[inline]
fn replace(val: usize, from: usize, to: usize) -> usize {
    let (from_len, to_len) = (digits(from), digits(to));
    let mut rest = val;
    let mut len = digits(val);
    let mut out = 0;

    while len > 0 {
        if len >= from_len && rest / 10usize.pow(len - from_len) == from {
            out = out * 10usize.pow(to_len) + to;
            len -= from_len;
        } else {
            len -= 1;
            out = out * 10 + rest / 10usize.pow(len);
        }
        rest %= 10usize.pow(len);
    }
    out
}

#[inline]
fn to_octal_and_back(mut n: usize) -> usize {
    let mut result = 0;
    let mut place = 1;
    while n > 0 {
        result += (n % 8) * place;
        place *= 10;
        n /= 8;
    }
    result
}

pub fn parse_input(input: &str) -> Vec<Button> {
    input
        .trim()
        .split_ascii_whitespace()
        .map(|b| {
            let b = b.replace("]", "");
            let b = b.replace("[", "");
            match b.as_bytes()[0] {
                b'*' => Multiply(b.replace("*", "").parse::<usize>().unwrap()),
                b'/' => Divide(b.replace("/", "").parse::<usize>().unwrap()),
                b'o' => Octal,
                b'b' => Backspace,
                _ => {
                    if b.contains("->") {
                        let (lhs, rhs) = b.split_once("->").unwrap();
                        Button::Replace {
                            from: lhs.parse().unwrap(),
                            to: rhs.parse().unwrap(),
                        }
                    } else {
                        Append(b.parse().unwrap())
                    }
                }
            }
        })
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse_input(input);
    let mut seen = HashSet::from([0usize]);
    let mut candidates = vec![0usize];

    for _ in 0..3 {
        let mut next_candidates = Vec::new();
        for &candidate in &candidates {
            // dbg!(&candidate);
            for b in &buttons {
                let next = push_next_button(candidate, b);
                if seen.insert(next) {
                    next_candidates.push(next);
                }
            }
        }
        candidates = next_candidates;
    }
    // dbg!(&seen);
    Some(seen.iter().map(|v| *v as u64).sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = parse_input(input);
    let mut seen = [false; 10_000]; // we'll only ever see 0-9999 on the display
    seen[0] = true;
    let mut stack = vec![0usize];
    let mut answer = 0u64;
    while let Some(val) = stack.pop() {
        answer += val as u64;

        for b in &buttons {
            let next = push_next_button(val, b);
            if next <= 9999 && !seen[next] {
                seen[next] = true;
                stack.push(next);
            }
        }
    }
    Some(answer)
}

#[cfg(test)]
mod tests {

    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(vec![&Append(3)], 3)]
    #[case(vec![&Append(3),&Append(3)], 33)]
    fn test_pressing_buttons(#[case] buttons: Vec<&Button>, #[case] expected: usize) {
        let result = push_buttons(&buttons);
        assert_eq!(result, expected)
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
