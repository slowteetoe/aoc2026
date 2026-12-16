use std::fmt::{Display, Write};

use rustc_hash::FxHashMap;

use std::sync::LazyLock;

advent_of_code::solution!(9);

// Bitmask of the directions a tile connects to.
const L: u8 = 1;
const U: u8 = 2;
const R: u8 = 4;
const D: u8 = 8;
const ALL: u8 = L | U | R | D;

static TILE_TO_MASK: LazyLock<FxHashMap<char, u8>> = LazyLock::new(|| {
    [
        ('F', R | D),
        ('7', L | D),
        ('L', U | R),
        ('J', L | U),
        ('|', U | D),
        ('-', L | R),
    ]
    .into_iter()
    .collect()
});

static MASK_TO_TILE: LazyLock<FxHashMap<u8, char>> = LazyLock::new(|| {
    TILE_TO_MASK
        .iter()
        .map(|(&tile, &mask)| (mask, tile))
        .collect()
});
/// (direction bit, dx, dy, opposite direction bit)
const DIRS: [(u8, i32, i32, u8); 4] = [(L, -1, 0, R), (U, 0, -1, D), (R, 1, 0, L), (D, 0, 1, U)];

/// ORs `flag` into `bits`, returning whether anything changed.
fn add(bits: &mut u8, flag: u8) -> bool {
    let old = *bits;
    *bits |= flag;
    *bits != old
}

#[derive(Debug, Clone)]
struct Edges {
    width: i32,
    height: i32,
    blocked: Vec<bool>,
    open: Vec<u8>,   // directions known to be connected
    closed: Vec<u8>, // directions known to NOT be connected
}

impl Edges {
    fn from_grid(grid: &Grid) -> Self {
        let width = grid.cols as i32;
        let height = grid.rows as i32;
        let cell_count = (width * height) as usize;

        let mut edges = Edges {
            width,
            height,
            blocked: vec![false; cell_count],
            open: vec![0; cell_count],
            closed: vec![0; cell_count],
        };

        for (&(x, y), &cell) in &grid.cells {
            let idx = edges.idx(x, y);
            match cell {
                '#' => edges.blocked[idx] = true,
                '.' => {} // unknown: no edges decided yet
                tile => {
                    let mask = TILE_TO_MASK
                        .get(&tile)
                        .unwrap_or_else(|| panic!("should have had a key for '{tile}'"));
                    edges.open[idx] = *mask;
                    edges.closed[idx] = !mask & ALL;
                }
            }
        }
        edges
    }

    fn idx(&self, x: i32, y: i32) -> usize {
        (y * self.width + x) as usize
    }

    /// Index of the cell at (x, y), or None if it is off the board.
    fn neighbor(&self, x: i32, y: i32) -> Option<usize> {
        let in_bounds = (0..self.width).contains(&x) && (0..self.height).contains(&y);
        in_bounds.then(|| self.idx(x, y))
    }

    /// Repeatedly applies the deduction rules until nothing new is learned:
    ///   1. A connection (or lack of one) is mirrored on the neighbor's opposite side.
    ///      The board edge and blocked cells never connect.
    ///   2. Once a cell has 2 known connections, all its other sides are closed.
    ///   3. Once a cell has 2 known non-connections, all its other sides are open.
    ///
    /// Returns false if the board contradicts itself.
    fn propagate(&mut self) -> bool {
        let mut changed = true;
        while changed {
            changed = false;
            for y in 0..self.height {
                for x in 0..self.width {
                    let i = self.idx(x, y);
                    if self.blocked[i] {
                        continue;
                    }

                    for (dir, dx, dy, opposite) in DIRS {
                        match self.neighbor(x + dx, y + dy) {
                            Some(j) if !self.blocked[j] => {
                                if self.open[i] & dir != 0 {
                                    changed |= add(&mut self.open[j], opposite);
                                }
                                if self.closed[i] & dir != 0 {
                                    changed |= add(&mut self.closed[j], opposite);
                                }
                            }
                            _ => changed |= add(&mut self.closed[i], dir),
                        }
                    }

                    let (open, closed) = (self.open[i], self.closed[i]);
                    if open & closed != 0 || open.count_ones() > 2 || closed.count_ones() > 2 {
                        return false;
                    }
                    if open.count_ones() == 2 {
                        changed |= add(&mut self.closed[i], !open & ALL);
                    }
                    if closed.count_ones() == 2 {
                        changed |= add(&mut self.open[i], !closed & ALL);
                    }
                }
            }
        }
        true
    }

    fn solve(mut self) -> Option<Edges> {
        if !self.propagate() || self.has_subloop() {
            return None;
        }
        // find the first cell with an undecided side
        let Some(i) = (0..self.open.len())
            .find(|&i| !self.blocked[i] && self.open[i] | self.closed[i] != ALL)
        else {
            return Some(self); // everytihng decided
        };

        let undecided = ALL & !(self.open[i] | self.closed[i]);
        let dir = undecided.isolate_lowest_one(); // lowest undecided side

        // guess that it's connected, on a copy
        let mut guess = self.clone();
        guess.open[i] |= dir;
        if let Some(solved) = guess.solve() {
            return Some(solved);
        }
        // if that failed it must be "not connected"
        self.closed[i] |= dir;
        self.solve()
    }

    // there must be one continuous loop, no subloops
    fn has_subloop(&self) -> bool {
        fn find(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }

        let n = self.open.len();
        let total = self.blocked.iter().filter(|&&b| !b).count();
        let mut parent: Vec<usize> = (0..n).collect();

        // group cells into components by their known connections (right and down cover every edge)
        for y in 0..self.height {
            for x in 0..self.width {
                let i = self.idx(x, y);
                for (dir, dx, dy, _) in [DIRS[2], DIRS[3]] {
                    if self.open[i] & dir == 0 {
                        continue;
                    }
                    if let Some(j) = self.neighbor(x + dx, y + dy) {
                        let (a, b) = (find(&mut parent, i), find(&mut parent, j));
                        parent[a] = b;
                    }
                }
            }
        }

        // a component where every cell has 2 connections is a closed loop
        let mut size = vec![0usize; n];
        let mut closed = vec![true; n];
        for i in (0..n).filter(|&i| !self.blocked[i]) {
            let root = find(&mut parent, i);
            size[root] += 1;
            closed[root] &= self.open[i].count_ones() == 2;
        }
        (0..n).any(|r| closed[r] && size[r] > 0 && size[r] < total)
    }
}

#[derive(Debug, Clone)]
pub struct Grid {
    pub rows: usize,
    pub cols: usize,
    pub cells: FxHashMap<(i32, i32), char>,
}

impl Grid {
    /// Replaces every damaged trace whose shape is forced; the rest stay '.'.
    fn resolve_all(&mut self) {
        let mut edges = Edges::from_grid(self);
        edges.propagate();
        self.fill_in(&edges);
    }

    fn fill_in(&mut self, edges: &Edges) {
        for (&(x, y), cell) in self.cells.iter_mut() {
            let open = edges.open[edges.idx(x, y)];
            if *cell == '.' && open.count_ones() == 2 {
                *cell = MASK_TO_TILE[&open];
            }
        }
    }

    fn resolve_with_backtracking(&mut self) {
        // start filling in possibilities, backtracking when we find something that doesn't work
        let solution = Edges::from_grid(self)
            .solve()
            .expect("should have been a solution for the grid");
        self.fill_in(&solution);

        // dbg!("{:?}", self);
    }

    fn calculate_print_time(&self) -> u64 {
        self.cells
            .iter()
            .filter(|(_, c)| **c != '.' && **c != '#')
            .map(|(&(x, y), c)| {
                let cost: u64 = match c {
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => unreachable!(),
                };
                let position_factor = 1 + y as u64 + 1000 * x as u64;
                position_factor * cost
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
    let mut cells = FxHashMap::default();
    for (row, line) in input.lines().enumerate() {
        for (col, cell) in line.chars().enumerate() {
            cells.insert((col as i32, row as i32), cell);
        }
    }
    Grid {
        rows: input.lines().count(),
        cols: input.lines().next().unwrap().len(),
        cells,
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid = parse_input(input);
    grid.resolve_all();
    Some(grid.calculate_print_time())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid = parse_input(input);
    grid.resolve_with_backtracking();

    Some(grid.calculate_print_time())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        "\
...#..
......
F...F.
L..7..
......
...#..",
        "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
"
    )]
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
        grid.resolve_all();
        assert_eq!(expected, format!("{grid}"));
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
        assert_eq!(grid.calculate_print_time(), expected);
    }

    #[rstest]
    #[case(
        "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
",
        "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ
"
    )]
    fn test_resolving_with_backtracking(#[case] input: &str, #[case] expected: &str) {
        let mut grid = parse_input(input);
        grid.resolve_with_backtracking();
        let answer = format!("{}", grid);
        assert_eq!(expected, answer);
    }
}
