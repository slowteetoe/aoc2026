advent_of_code::solution!(11);

use std::collections::BTreeSet;

use rayon::prelude::*;

#[derive(Debug)]
enum Instruction {
    AccPlusX { x: i64, cond: Option<GuardClause> },
    XMinusAcc { x: i64, cond: Option<GuardClause> },
}

#[derive(Debug)]
enum GuardClause {
    AccGreaterThan(i64),
    AccLessThan(i64),
}

impl GuardClause {
    fn fires(&self, acc: i64) -> bool {
        match self {
            GuardClause::AccGreaterThan(val) => acc > *val,
            GuardClause::AccLessThan(val) => acc < *val,
        }
    }
}

#[derive(Debug)]
struct Program {
    accumulator: i64,
}

impl Program {
    fn new(item: i64) -> Self {
        Self { accumulator: item }
    }

    fn apply(&mut self, instr: &Instruction) {
        match instr {
            Instruction::AccPlusX { x, cond: None } => {
                self.accumulator += x;
            }
            Instruction::AccPlusX {
                x,
                cond: Some(guard),
            } => match guard {
                GuardClause::AccGreaterThan(val) => {
                    if self.accumulator > *val {
                        self.accumulator += x;
                    }
                }
                GuardClause::AccLessThan(val) => {
                    if self.accumulator < *val {
                        self.accumulator += x;
                    }
                }
            },
            Instruction::XMinusAcc { x, cond: None } => {
                self.accumulator = x - self.accumulator;
            }
            Instruction::XMinusAcc {
                x,
                cond: Some(guard),
            } => match guard {
                GuardClause::AccGreaterThan(val) => {
                    if self.accumulator > *val {
                        self.accumulator = x - self.accumulator;
                    }
                }
                GuardClause::AccLessThan(val) => {
                    if self.accumulator < *val {
                        self.accumulator = x - self.accumulator;
                    }
                }
            },
        }
    }
}

fn parse_input(input: &str) -> Vec<Instruction> {
    input
        .trim()
        .lines()
        .map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts[2] {
                "acc" => {
                    // acc = acc + 48 if acc < 460
                    // acc = acc + -8 if acc > 1554
                    let x = parts[4].parse::<i64>().unwrap();
                    Instruction::AccPlusX {
                        x,
                        cond: parse_condition(&parts[5..]),
                    }
                }
                x => {
                    // acc = 4773 - acc if acc > 2385
                    // acc = 4769 - acc if acc < 2385
                    let x = x.parse::<i64>().unwrap();

                    Instruction::XMinusAcc {
                        x,
                        cond: parse_condition(&parts[5..]),
                    }
                }
            }
        })
        .collect()
}

fn parse_condition(parts: &[&str]) -> Option<GuardClause> {
    if parts.len() < 4 {
        None
    } else {
        let amount = parts[3].parse().unwrap();
        match parts[2] {
            "<" => Some(GuardClause::AccLessThan(amount)),
            ">" => Some(GuardClause::AccGreaterThan(amount)),
            _ => unreachable!(),
        }
    }
}

// try running it backwards?
fn run_in_reverse(instructions: &[Instruction], target: i64) -> BTreeSet<i64> {
    let mut cur = BTreeSet::from([target]);
    for (idx, instr) in instructions.iter().rev().enumerate() {
        let mut next = BTreeSet::new();
        for &y in &cur {
            match instr {
                // reverse to figure out how we got here...
                Instruction::AccPlusX { x, cond: None } => {
                    next.insert(y - x);
                }
                Instruction::XMinusAcc { x, cond: None } => {
                    next.insert(x - y);
                }
                Instruction::AccPlusX {
                    x,
                    cond: Some(guard),
                } => {
                    let prev = y - x;
                    if guard.fires(prev) {
                        next.insert(prev);
                    }
                    if !guard.fires(y) {
                        // guard didn't fire
                        next.insert(y);
                    }
                }
                Instruction::XMinusAcc {
                    x,
                    cond: Some(guard),
                } => {
                    //
                    let a = x - y;
                    if guard.fires(a) {
                        next.insert(a);
                    }
                    if !guard.fires(y) {
                        // didnt' fire
                        next.insert(y);
                    }
                }
            }
        }
        cur = next;
        dbg!(idx, &cur.len());
    }
    cur
}

pub fn part_one(input: &str) -> Option<i64> {
    let instructions = parse_input(input);
    // dbg!(&instructions);
    let mut program = Program::new(2026);
    for i in instructions {
        program.apply(&i);
    }
    Some(program.accumulator)
}

pub fn part_two(input: &str) -> Option<u64> {
    let instructions = parse_input(input);
    // let answer = run_in_reverse(&instructions, 2026);
    // nope, running in reverse takes way too long also
    // [src/bin/11.rs:168:9] &cur.len() = 1_935_731_303 after about 6 mins...
    // Some(answer.len() as u64)
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
