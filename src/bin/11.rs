advent_of_code::solution!(11);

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
    // you just know brute force is going to be too slow... but let's try it anyhow...
    // this seems problematic and we're probably supposed to collapse this down to a math equation somehow...
    // min = 6221700
    // max = > 100_000_000 (so far)
    let instructions = parse_input(input);
    let (count, min, max) = (6221500i64..100_000_000_000)
        .into_par_iter()
        .filter(|&seed| {
            let mut p = Program::new(seed);
            for i in &instructions {
                p.apply(i);
            }
            p.accumulator == 2026
        })
        .fold(
            || (0u64, i64::MAX, i64::MIN),
            |(c, lo, hi), s| (c + 1, lo.min(s), hi.max(s)),
        )
        .reduce(
            || (0u64, i64::MAX, i64::MIN),
            |a, b| (a.0 + b.0, a.1.min(b.1), a.2.max(b.2)),
        );
    dbg!(&count, &min, &max);
    Some(count)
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
