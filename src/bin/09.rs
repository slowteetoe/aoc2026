use std::fmt::{Display, Write};

use rustc_hash::FxHashMap;

advent_of_code::solution!(9);

#[derive(Debug, Clone)]
pub struct Grid {
    pub rows: usize,
    pub cols: usize,
    pub cells: FxHashMap<(i32, i32), char>,
}

impl Grid {
    // traces must always connect in EXACTLY two directions
    pub fn resolve(&mut self, pt: (i32, i32)) -> bool {
        if !self.cells.contains_key(&pt) || self.cells[&pt] != '.' {
            return false;
        }
        let (x, y) = pt;
        let neighbors = (
            self.cells.get(&(x - 1, y)),
            self.cells.get(&(x, y - 1)),
            self.cells.get(&(x + 1, y)),
            self.cells.get(&(x, y + 1)),
        );
        dbg!(&neighbors);
        let resolved = match neighbors {
            // corners (could probably do this outside this loop)
            (None, None, Some(r), Some(d)) => Some('F'), // upper left corner
            (None, Some(u), Some(r), None) => Some('L'), // bottom left corner
            (Some(l), None, None, Some(d)) => Some('7'), // upper right corner
            (Some(l), Some(u), None, None) => Some('J'), // bottom right corner

            (None, Some(u), Some(r), Some(d)) => match (u, r, d) {
                ('F', _, 'F') => Some('L'),
                ('F', _, 'L') => Some('|'),
                ('L', '.', '.') => Some('F'),
                ('|', '.', '.') => None, // L or |
                ('F', '|', '.') | ('F', '.', '|') => Some('|'),
                ('.', '.', 'L') => None, // | or F

                _ => unreachable!(),
            }, // left edge
            (Some(l), None, Some(r), Some(d)) => match (l, r, d) {
                ('F', '-', _) | ('F', '7', _) => Some('-'),
                (_, '#', _) | ('F', '.', '|') | ('F', '.', 'F') => Some('7'),
                ('F', '.', '.') => None,
                ('#', _, _) | ('7', '.', '.') => Some('F'),
                ('.', '.', '|') => None, // 7 or F
                ('.', '.', '.') => None,
                _ => unreachable!(),
            }, // top edge
            (Some(l), Some(u), None, Some(d)) => match (l, u, d) {
                ('-', '.', '.') => None, // J or 7
                ('F', '.', '.') => None, // - or 7
                ('.', '7', '.') => None, // | or J
                ('.', '|', '.') => None, // 7 or |
                ('.', '.', '.') => None, // ???
                ('.', '.', 'J') => None, // | or 7
                ('-', 'J', '|') => Some('7'),
                _ => unreachable!(),
            }, // right edge
            (Some(l), Some(u), Some(r), None) => match (l, u, r) {
                ('.', '|', '.') | ('.', '.', '.') => None, // J or L or ???
                ('L', '.', '.') => None,                   // J or -
                ('.', '.', '#') => Some('J'),
                ('#', '.', '.') => Some('L'),
                ('L', '.', 'J') => Some('-'),
                _ => unreachable!(),
            }, // bottom edge

            (Some(l), Some(u), Some(r), Some(d)) => match (l, u, r, d) {
                (_, _, 'F', '7') => Some('J'),
                _ => None,
            }, // inside cell
            // invalid states, every grid cell has 2 neighbors (corners), 3 neighbors (outside edge) or 4 for an inside cell

            // (None, None, None, None) => {}
            // (Some(_), None, None, None) => todo!(),
            // (None, Some(_), None, None) => todo!(),
            // (None, None, Some(_), None) => todo!(),
            // (None, None, None, Some(_)) => todo!(),
            // (None, Some(u), None, Some(d)) => todo!(),
            // (Some(l), None, Some(r), None) => todo!(),
            _ => unreachable!(),
        };
        if let Some(c) = resolved {
            // println!("resolved {:?} to {c}", pt);
            self.cells.insert(pt, c);
            return true;
        }
        false
    }

    pub fn calculate_print_time(self) -> u64 {
        self.cells
            .iter()
            .filter(|(_, c)| **c != '.' && **c != '#')
            .map(|(&(x, y), c)| {
                let cost = match c {
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => unreachable!(),
                };
                let pos = 1 + y + 1000 * x;
                pos as u64 * cost as u64
            })
            .sum()
    }
}

impl Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.rows {
            for x in 0..self.cols {
                f.write_char(self.cells[&(x as i32, y as i32)])?;
            }
            f.write_str("\n")?;
        }
        Ok(())
    }
}

fn parse_input(input: &str) -> Grid {
    let input = input.trim();
    let mut m = FxHashMap::default();
    let row_count = input.lines().count();
    let col_count = input.lines().next().unwrap().len();
    for (row, line) in input.lines().enumerate() {
        for (col, cell) in line.chars().enumerate() {
            m.insert((col as i32, row as i32), cell);
        }
    }
    Grid {
        rows: row_count,
        cols: col_count,
        cells: m,
    }
}

fn resolve_all(grid: &mut Grid) {
    let mut resolved = 1;
    while resolved > 0 {
        resolved = 0;
        for y in 0..grid.rows {
            for x in 0..grid.cols {
                // dbg!(x, y);
                let this_resolved = grid.resolve((x as i32, y as i32));
                if this_resolved {
                    resolved += 1;
                }
            }
        }
        println!("resolved {resolved} in this pass...");
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid = parse_input(input);
    resolve_all(&mut grid);
    println!("resolved everything we could");
    println!("{}", &grid);
    Some(grid.calculate_print_time())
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
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
        "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
"
    )]
    fn test_resolution(#[case] input: &str, #[case] expected: &str) {
        let mut grid = parse_input(input);
        resolve_all(&mut grid);
        let actual = format!("{}", grid);
        assert_eq!(expected, &actual);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(290521));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[rstest]
    #[case(
        "\
F-7
|#|
L-J",
        50104
    )]
    #[case(
        "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ",
        290521
    )]
    #[case(
        "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
",
        1853455
    )]
    fn test_print_times(#[case] input: &str, #[case] expected: u64) {
        let grid = parse_input(input);
        let result = grid.calculate_print_time();
        assert_eq!(result, expected);
    }
}
