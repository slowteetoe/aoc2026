use itertools::{Itertools, repeat_n};

use crate::Button::{Append, Backspace, Divide, Multiply, Octal};

advent_of_code::solution!(5);

#[derive(Debug, Clone)]
pub enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace { from: String, to: String },
    Octal,
    Backspace,
}

pub fn push_buttons(buttons: &Vec<&Button>) -> usize {
    let mut val = 0usize;

    for &b in buttons {
        val = match b {
            Append(v) => {
                if val == 0 {
                    *v
                } else {
                    format!("{val}{v}").parse().unwrap()
                }
            }
            Multiply(v) => {
                if val == 0 {
                    0
                } else {
                    val * *v
                }
            }
            Divide(v) => val / v,
            Button::Replace { from, to } => format!("{val}").replace(from, to).parse().unwrap(),
            Octal => format!("{val:o}").parse().unwrap(),
            Backspace => val / 10,
        };
    }
    val
}

pub fn push_button_display_limited(buttons: &Vec<&Button>) -> usize {
    let mut val = 0usize;

    for &b in buttons {
        val = match b {
            Append(v) => {
                if val == 0 {
                    *v
                } else {
                    let n = format!("{val}{v}").parse().unwrap();
                    if n < 9999 { n } else { val }
                }
            }
            Multiply(v) => {
                if val == 0 {
                    0
                } else {
                    let n = val * *v;
                    if n < 9999 { n } else { val }
                }
            }
            Divide(v) => val / v,
            Button::Replace { from, to } => {
                let n = format!("{val}").replace(from, to).parse().unwrap();
                if n < 9999 { n } else { val }
            }
            Octal => {
                let n = format!("{val:o}").parse().unwrap();
                if n < 9999 { n } else { val }
            }
            Backspace => val / 10,
        };
    }
    val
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
    let buttons = &parse_input(input);
    let result = (1..=3)
        .flat_map(|k| {
            repeat_n(buttons.iter(), k)
                .multi_cartesian_product()
                .map(|buttons| push_buttons(&buttons))
        })
        .unique()
        .sum::<usize>() as u64;
    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    // this doesn't work - runs for a really long time....
    // probably going to have to be recursion of some sort - something like number
    // of unique values you can get by pressing 3 buttons is equal to number of
    // unique values you can get by pressing 2 plus all the buttons
    let buttons = &parse_input(input);
    let result = (1..=12)
        .flat_map(|k| {
            repeat_n(buttons.iter(), k)
                .multi_cartesian_product()
                .map(|buttons| push_button_display_limited(&buttons))
        })
        .unique()
        .sum::<usize>() as u64;
    Some(result)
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
