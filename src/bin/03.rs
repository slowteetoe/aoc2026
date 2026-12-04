use bitvec::vec::BitVec;
use rayon::prelude::*;

advent_of_code::solution!(3);
#[derive(Debug, Clone)]
pub struct Grid {
    pub num_cols: isize,
    pub num_rows: isize,
    pub trees: BitVec,
}

impl Grid {
    fn contains(&self, x: isize, y: isize) -> bool {
        // check x and y separately, before computing the index
        (0..self.num_cols).contains(&x)
            && (0..self.num_rows).contains(&y)
            && self.trees[(y * self.num_cols + x) as usize]
    }

    /// (x, y) of every tree
    fn positions(&self) -> impl Iterator<Item = (isize, isize)> + '_ {
        self.trees.iter_ones().map(move |i| {
            let i = i as isize;
            (i % self.num_cols, i / self.num_cols)
        })
    }

    pub fn num_squares(&self) -> u64 {
        let mut squares = 0;
        for (x, y) in self.positions() {
            for delta in 1..self.num_cols - x {
                if self.contains(x + delta, y)
                    && self.contains(x, y + delta)
                    && self.contains(x + delta, y + delta)
                {
                    squares += 1;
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
        self.positions()
            .collect::<Vec<_>>()
            .into_par_iter()
            .map(|(x, y)| {
                let below = self.num_rows - 1 - y;
                let right = self.num_cols - 1 - x;
                let mut squares = 0;
                for dy in 0..=x.min(below) {
                    for dx in 1..=right.min(below - dy) {
                        if self.contains(x + dx, y + dy)
                            && self.contains(x + dx - dy, y + dy + dx)
                            && self.contains(x - dy, y + dx)
                        {
                            squares += 1;
                        }
                    }
                }
                squares
            })
            .sum()
    }
}

pub fn parse_input(input: &str) -> Grid {
    let input = input.trim();
    let num_rows = input.lines().count() as isize;
    let num_cols = input.lines().next().unwrap().len() as isize;
    let trees = input
        .lines()
        .flat_map(|row| row.chars().map(|c| c == '#'))
        .collect::<BitVec>();
    Grid {
        num_cols,
        num_rows,
        trees,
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
        assert_eq!(result, Some(5));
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
