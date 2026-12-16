use std::collections::{BTreeMap, HashMap, HashSet};

use itertools::Itertools;
use petgraph::{algo::astar, graphmap::UnGraphMap};

advent_of_code::solution!(12, 1);

#[derive(Debug)]
pub struct Maze {
    pub num_rows: usize,
    pub num_cols: usize,
    pub recursive: Vec<((usize, usize), char)>,
    pub mundane: Vec<((usize, usize), char)>,
    pub route_costs: HashMap<((usize, usize), (usize, usize)), i32>,
}

impl Maze {
    fn determine_internal_paths(&mut self) {
        // have to calculate the exits because the mazes vary in size

        let open: HashSet<(usize, usize)> = self
            .mundane
            .iter()
            .filter(|&(_, c)| *c == '.')
            .map(|&(p, _)| p)
            .collect();

        let mut graph: UnGraphMap<(usize, usize), ()> = UnGraphMap::new();
        for &(x, y) in &open {
            graph.add_node((x, y));
            if open.contains(&(x + 1, y)) {
                graph.add_edge((x, y), (x + 1, y), ());
            }
            if open.contains(&(x, y + 1)) {
                graph.add_edge((x, y), (x, y + 1), ());
            }
        }

        let exits: Vec<(usize, usize)> = graph
            .nodes()
            .filter(|&(x, y)| x == 0 || y == 0 || x == self.num_cols - 1 || y == self.num_rows - 1)
            .collect();
        dbg!(&exits);
        // for a in exits {
        //     let paths = dijkstra(&graph, a, None, |_| 1);
        //     println!("paths from {a:?} are: {:?}", paths);
        // }

        for [a, b] in exits.iter().array_combinations() {
            let paths = astar(&graph, *a, |n| n == *b, |_| 1, |_| 0);
            println!("path from {:?} to {:?} is: {:?}", a, b, paths);
            if let Some(path) = paths {
                self.route_costs.insert((*a, *b), path.0);
            }
        }
        dbg!(&self.route_costs);
    }
}

type Grid = Vec<((usize, usize), char)>;

/// Returns (cells, num_rows, num_cols)
fn parse_grid(block: &str) -> (Grid, usize, usize) {
    let cells = block
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars()
                .enumerate()
                .map(move |(col, c)| ((col, row), c))
        })
        .collect_vec();

    let &((last_col, last_row), _) = cells.last().expect("empty grid");

    (cells, last_row + 1, last_col + 1)
}

fn parse_input(input: &str) -> BTreeMap<char, Maze> {
    let groups = input.trim().split("\n\n\n");
    groups
        .map(|group| {
            let mut it = group.splitn(3, "\n\n");
            let room = it
                .next()
                .unwrap()
                .split_once("Room \"")
                .and_then(|(_, rest)| rest.chars().next())
                .unwrap();
            dbg!(&room);

            let (recursive, num_rows, num_cols) = parse_grid(it.next().unwrap());
            let (mundane, _mundane_rows, _mundane_cols) = parse_grid(it.next().unwrap());

            let mut maze = Maze {
                num_rows,
                num_cols,
                recursive,
                mundane,
                route_costs: HashMap::new(),
            };
            maze.determine_internal_paths();

            (room, maze)
        })
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut maze = parse_input(input);

    dbg!(&maze);

    // it looks like we could model each room as the directions we can enter/exit from that room
    // somehow and the cost to travel internally in that cell
    // e.g.
    // "T" lets us go from L<->D for 5, L<->R for 7, D<->U for 7, L<->U for 9, R<->U for 5
    // "t" only has L<->D for 5 and R<->U for 5
    //
    // if we try to go ->T->t we only have L<->D for 12

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }
}
