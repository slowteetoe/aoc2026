use std::collections::{HashMap, VecDeque};

use anyhow::Result;
use itertools::Itertools;
use strum::IntoStaticStr;

use crate::Instruction::At;

advent_of_code::solution!(7);

#[derive(Debug, Clone)]
pub struct Point(i32, i32);

#[derive(Debug, Clone, IntoStaticStr)]
pub enum Instruction {
    At {
        name: String,
        pos: Point,
    },
    DistanceFrom {
        name: String,
        reference: String,
        dx: i32,
        dy: i32,
    },
    Between {
        name: String,
        ref_a: String,
        ref_b: String,
    },
}

// is it close enough to 0?
const EPSILON: f64 = 1e-9;

fn parse_input(input: &str) -> VecDeque<Instruction> {
    input
        .trim()
        .lines()
        .map(|line| {
            let (name, rhs) = line.split_once(" is ").unwrap();
            let words = rhs.split_ascii_whitespace().collect_vec();
            match words[0] {
                "at" => {
                    let (x, y) = words[1].split_once(",").expect("should have had a point");
                    Instruction::At {
                        name: name.to_owned(),
                        pos: Point(x.parse().unwrap(), y.parse().unwrap()),
                    }
                }
                "between" => Instruction::Between {
                    // between E and B
                    name: name.to_owned(),
                    ref_a: words[1].to_owned(),
                    ref_b: words[3].to_owned(),
                },
                dxdy => {
                    // -91,+60 from D
                    let (dx, dy) = dxdy.split_once(",").expect("should have been a dx,dy");
                    Instruction::DistanceFrom {
                        name: name.to_owned(),
                        reference: words[2].to_owned(),
                        dx: dx.parse().unwrap(),
                        dy: dy.parse().unwrap(),
                    }
                }
            }
        })
        .collect()
}

pub fn part_one(input: &str) -> Option<String> {
    let mut instructions = parse_input(input);
    // dbg!(&instructions);
    let mut resolved = HashMap::new();

    while let Some(i) = instructions.pop_front() {
        match &i {
            At { name, pos } => {
                resolved.insert(name.clone(), pos.clone());
            }
            Instruction::DistanceFrom {
                name,
                reference,
                dx,
                dy,
            } => {
                if let Some(ref_pt) = resolved.get(reference) {
                    resolved.insert(name.clone(), Point(ref_pt.0 + dx, ref_pt.1 + dy));
                } else {
                    instructions.push_back(i.clone());
                }
            }
            Instruction::Between { name, ref_a, ref_b } => {
                match (resolved.get(ref_a), resolved.get(ref_b)) {
                    (Some(a), Some(b)) => {
                        let mid = between(a, b);
                        resolved.insert(name.clone(), mid);
                    }
                    _ => {
                        instructions.push_back(i.clone());
                    }
                }
            }
        }
        if let Some(point) = resolved.get("SHOVEL") {
            return Some(format!("{},{}", point.0, point.1));
        }
    }
    None
}

fn between(a: &Point, b: &Point) -> Point {
    Point((a.0 + b.0) / 2, (a.1 + b.1) / 2)
}

type Equation = (Vec<(usize, f64)>, [f64; 2]);

fn to_equations<'a>(
    instructions: &'a VecDeque<Instruction>,
    ids: &mut HashMap<&'a str, usize>,
) -> Vec<Equation> {
    let mut id_fn = |name: &'a str| {
        let next = ids.len();
        *ids.entry(name).or_insert(next)
    };

    instructions
        .iter()
        .map(|i| match i {
            At { name, pos } => (
                vec![(id_fn(name), 1.0)],
                [f64::from(pos.0), f64::from(pos.1)],
            ),
            Instruction::DistanceFrom {
                name,
                reference,
                dx,
                dy,
            } => (
                vec![(id_fn(name), 1.0), (id_fn(reference), -1.0)],
                [f64::from(*dx), f64::from(*dy)],
            ),
            Instruction::Between { name, ref_a, ref_b } => (
                vec![
                    (id_fn(name), 2.0),
                    (id_fn(ref_a), -1.0),
                    (id_fn(ref_b), -1.0),
                ],
                [0.0, 0.0],
            ),
        })
        .collect()
}

pub fn part_two(input: &str) -> Option<String> {
    let instructions = parse_input(input);
    let mut id_map = HashMap::new();
    let equations = to_equations(&instructions, &mut id_map);
    // dbg!(&equations);
    let target = *id_map.get("X")?;
    let Point(x, y) = solve(&equations, id_map.len(), target)?;
    Some(format!("{x},{y}"))
}

fn solve(equations: &[Equation], n: usize, target: usize) -> Option<Point> {
    // one row per clue, one column per place, then x and y
    let mut m: Vec<Vec<f64>> = equations
        .iter()
        .map(|(terms, rhs)| {
            let mut row = vec![0.0; n + 2];
            for &(col, coefficient) in terms {
                row[col] += coefficient;
            }
            row[n..].copy_from_slice(rhs);
            row
        })
        .collect();

    let mut done = 0; // rows already used as a pivot
    // dbg!(&m);

    for col in 0..n {
        // pick the remaining row with the biggest value in this column
        if let Some(best) =
            (done..m.len()).max_by(|&a, &b| m[a][col].abs().total_cmp(&m[b][col].abs()))
        {
            if m[best][col].abs() < EPSILON {
                continue; // no clue left for this place
            }
            m.swap(done, best);

            // scale it so this column is exactly 1
            let scale = m[done][col];
            m[done].iter_mut().for_each(|v| *v /= scale);

            // erase this place from every other row
            let pivot = m[done].clone();
            for (r, row) in m.iter_mut().enumerate() {
                let factor = row[col];
                if r != done && factor.abs() > EPSILON {
                    row.iter_mut()
                        .zip(&pivot)
                        .for_each(|(v, p)| *v -= factor * p);
                }
            }
            done += 1;
        }
    }

    // find the row that mentions only the target
    let row = m.iter().find(|row| {
        (row[target] - 1.0).abs() < EPSILON && (0..n).all(|c| c == target || row[c].abs() < EPSILON)
    })?;
    Some(Point(row[n].round() as i32, row[n + 1].round() as i32))
}

// was worth a shot, plus interesting svg writing, but nothing hidden in the points (that I can tell)
pub fn visualize(points: &HashMap<String, Point>) -> Result<()> {
    let min_x = points.values().map(|p| p.0).min().unwrap();
    let max_x = points.values().map(|p| p.0).max().unwrap();
    let min_y = points.values().map(|p| p.1).min().unwrap();
    let max_y = points.values().map(|p| p.1).max().unwrap();

    let size = (max_x - min_x).max(max_y - min_y).max(1);
    let r = (size / 500).max(1);
    let pad = size / 50 + r;

    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {} {}">"#,
        min_x - pad,
        min_y - pad,
        max_x - min_x + 2 * pad,
        max_y - min_y + 2 * pad,
    );

    for (name, Point(x, y)) in points {
        svg.push_str(&format!(
            r#"<circle cx="{x}" cy="{y}" r="{r}"><title>{name}: {x},{y}</title></circle>"#
        ));
    }
    svg.push_str("</svg>");

    std::fs::write("day7.svg", svg)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_owned()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
