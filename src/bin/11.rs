advent_of_code::solution!(11);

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

// [low, high) and number of seeds
type Pieces = Vec<((i64, i64), u128)>;

const SEED_LO: i64 = -(1 << 50);
const SEED_HI: i64 = 1 << 50;

/// Sort piece boundaries, add up overlapping counts, and merge equal neighbours.
fn merge(pieces: Pieces) -> Pieces {
    let mut events: Vec<(i64, i128)> = Vec::with_capacity(pieces.len() * 2);
    for ((lo, hi), c) in pieces {
        events.push((lo, c as i128));
        events.push((hi, -(c as i128)));
    }
    events.sort_unstable_by_key(|e| e.0);

    let mut out: Pieces = Vec::new();
    let mut height = 0i128;
    let mut i = 0;
    while i < events.len() {
        let pos = events[i].0;
        while i < events.len() && events[i].0 == pos {
            height += events[i].1;
            i += 1;
        }
        if height > 0 && i < events.len() {
            let end = events[i].0;
            if let Some(last) = out.last_mut()
                && last.0.1 == pos
                && last.1 == height as u128
            {
                last.0.1 = end;
                continue;
            }
            out.push(((pos, end), height as u128));
        }
    }
    out
}

/// Number of seeds whose final accumulator is `target`.
fn count_seeds(instructions: &[Instruction], target: i64) -> u128 {
    let mut pieces: Pieces = vec![((SEED_LO, SEED_HI), 1)]; // every seed once

    for instr in instructions {
        let (x, cond, flip) = match instr {
            Instruction::AccPlusX { x, cond } => (*x, cond, false),
            Instruction::XMinusAcc { x, cond } => (*x, cond, true),
        };
        // values where the guard fires
        let (low, high) = match cond {
            None => (i64::MIN, i64::MAX),
            Some(GuardClause::AccGreaterThan(n)) => (*n + 1, i64::MAX),
            Some(GuardClause::AccLessThan(n)) => (i64::MIN, *n),
        };

        let mut next: Pieces = Vec::with_capacity(pieces.len() * 2 + 2);
        for &((lo, hi), count) in &pieces {
            // part below the guard region: unchanged
            let below_hi = hi.min(low);
            if lo < below_hi {
                next.push(((lo, below_hi), count));
            }
            // part above the guard region: unchanged
            let above_lo = lo.max(high);
            if above_lo < hi {
                next.push(((above_lo, hi), count));
            }

            // part inside the guard region: shifted or mirrored
            let (a, b) = (lo.max(low), hi.min(high));
            if a < b {
                let moved = if flip {
                    (x - b + 1, x - a + 1) // v -> x - v flips the interval
                } else {
                    (a + x, b + x)
                };
                next.push((moved, count));
            }
        }
        pieces = merge(next);

        // should always be the same number of seeds
        debug_assert_eq!(
            pieces
                .iter()
                .map(|((lo, hi), c)| (hi - lo) as u128 * *c)
                .sum::<u128>(),
            (SEED_HI - SEED_LO) as u128
        );
    }

    pieces
        .iter()
        .filter(|((lo, hi), _)| (*lo..*hi).contains(&target))
        .map(|(_, c)| *c)
        .sum()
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

pub fn part_two(input: &str) -> Option<u128> {
    let instructions = parse_input(input);
    Some(count_seeds(&instructions, 2026))
    // 1819027215676 is too low
    // 188454573667360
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
