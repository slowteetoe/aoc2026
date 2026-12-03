use std::collections::BTreeSet;

use itertools::Itertools;

advent_of_code::solution!(3);

#[derive(Debug, Clone)]
pub struct Grid {
    pub num_cols: usize,
    pub num_rows: usize,
    pub trees: BTreeSet<(usize, usize)>,
}

impl Grid {
    pub fn num_squares(&self) -> u64 {
        let mut squares = 0;
        for row in 0..self.num_rows {
            for col in 0..self.num_cols {
                if self.trees.contains(&(col, row)) {
                    // println!("checking for squares starting from {col},{row}");
                    for delta in 1..self.num_cols - col {
                        // println!("checking delta of {delta}");
                        if self.trees.contains(&(col + delta, row))
                            && self.trees.contains(&(col, row + delta))
                            && self.trees.contains(&(col + delta, row + delta))
                        {
                            // println!("square found (using +{delta})");
                            squares += 1;
                        }
                    }
                }
            }
        }
        squares
    }
}

pub fn parse_input(input: &str) -> Grid {
    let rows = input.trim().lines().count();
    let cols = input.trim().lines().next().unwrap().len();
    let tree_locations = input
        .trim()
        .lines()
        .enumerate()
        .flat_map(|(row_idx, row)| {
            row.chars()
                .enumerate()
                .filter_map(|(col_idx, col)| {
                    if col == '#' {
                        Some((col_idx, row_idx))
                    } else {
                        None
                    }
                })
                .collect_vec()
        })
        .collect::<BTreeSet<(usize, usize)>>();
    Grid {
        num_cols: cols,
        num_rows: rows,
        trees: tree_locations,
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = parse_input(input);
    let result = grid.num_squares();
    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        "\
#...#
.....
.....
.....
#...#",
        1
    )]
    #[case(
        "\
#..#
.##.
.##.
#..#",
        2
    )]

    pub fn test_parse(#[case] input: &str, #[case] expected: u64) {
        let grid = parse_input(input);
        let result = grid.num_squares();
        assert_eq!(expected, result);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
