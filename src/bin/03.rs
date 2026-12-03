use std::collections::HashSet;

use itertools::Itertools;

advent_of_code::solution!(3);

#[derive(Debug, Clone)]
pub struct Grid {
    pub num_cols: isize,
    pub num_rows: isize,
    pub trees: HashSet<(isize, isize)>,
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

    pub fn count_rotated_squares(&self) -> u64 {
        // a square by any other name would smell as sweet
        // with p as [top|left]most point
        // p
        // p + (dx, dy)
        // p + (dx - dy, dx + dy)
        // p + (-dy, dx)
        let mut squares = 0;
        for &(x, y) in &self.trees {
            for dx in 1..self.num_cols - x {
                for dy in 0..self.num_rows - y {
                    if self.trees.contains(&(x + dx, y + dy))
                        && self.trees.contains(&(x + dx - dy, y + dy + dx))
                        && self.trees.contains(&(x - dy, y + dx))
                    {
                        squares += 1;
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
                        Some((col_idx as isize, row_idx as isize))
                    } else {
                        None
                    }
                })
                .collect_vec()
        })
        .collect::<HashSet<(_, _)>>();
    Grid {
        num_cols: cols as isize,
        num_rows: rows as isize,
        trees: tree_locations,
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = parse_input(input);
    let result = grid.num_squares();
    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = parse_input(input);
    let result = grid.count_rotated_squares();
    // 8038 is too high
    Some(result)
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
.#...
....#
.....
#....
...#.",
        1
    )]
    #[case(
        "\
..#..
.....
#...#
.....
..#..",
        1
    )]
    #[case(
        "\
....#..
.......
#......
.......
......#
.......
..#....",
        1
    )]
    fn test_part_two(#[case] input: &str, #[case] expected: u64) {
        let result = parse_input(input).count_rotated_squares();
        assert_eq!(result, expected);
    }
}
