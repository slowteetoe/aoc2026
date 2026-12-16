use std::collections::{HashSet, VecDeque};

use itertools::Itertools;
use petgraph::{algo::astar, graphmap::UnGraphMap};

advent_of_code::solution!(10);

type Point = (i32, i32);

#[derive(Debug, Clone)]
struct Maze {
    robot: Option<Point>,
    shelter: Option<Point>,
    open: HashSet<(i32, i32)>,
}

impl Maze {
    fn new() -> Self {
        Self {
            robot: None,
            shelter: None,
            open: HashSet::new(),
        }
    }
    fn solve(&self) -> Option<u64> {
        let mut graph = UnGraphMap::<Point, i32>::new();

        // 1. Add edges between adjacent open points
        let dirs = [(0, 1), (1, 0), (0, -1), (-1, 0)];
        for &p in self.open.iter() {
            graph.add_node(p);
            for (dx, dy) in dirs {
                let neighbor = (p.0 + dx, p.1 + dy);
                if self.open.contains(&neighbor) {
                    graph.add_edge(p, neighbor, 1); // Edge weight = 1
                }
            }
        }

        let goal = self.shelter.unwrap();
        // 2. Run A* with Manhattan distance as the heuristic
        let result = &astar(
            &graph,
            self.robot.unwrap(),
            |node| node == goal,
            |edge| *edge.2, // Edge weight
            |node| (node.0 - goal.0).abs() + (node.1 - goal.1).abs(),
        );
        // dbg!(result);
        if let Some((cost, _path)) = result {
            Some(*cost as u64)
        } else {
            // dbg!(&graph);
            None
        }
    }
}

fn parse_input(input: &str) -> Vec<Vec<Maze>> {
    let maze_groups = input.trim().split("\n\n").collect_vec();
    maze_groups
        .iter()
        .map(|&input| {
            // hmm... apparently there are 3+ robots in each, NOT exactly 3
            // this is inefficient, but meh
            let num_robots = input
                .trim()
                .lines()
                .flat_map(|line| line.chars().filter(|c| *c == '@').collect_vec())
                .collect_vec()
                .len();

            let mut it = input.trim().lines();
            let cols = it.next().unwrap().len();
            let stride = (cols - 1) / num_robots;

            // I don't have to correct to a (0,0), just know which maze I'm building...
            // tbh, probably don't even need to do that...
            let mut mazes = vec![Maze::new(); num_robots];
            for (y, row) in input.trim().lines().enumerate() {
                for (x, c) in row.chars().enumerate() {
                    if c == '#' {
                        continue;
                    }
                    // which maze am I in?
                    let maze_idx = x / stride;
                    let m = &mut mazes[maze_idx];
                    let p = (x as i32, y as i32);
                    match c {
                        '@' => {
                            assert!(m.robot.is_none());
                            m.robot = Some(p);
                        }
                        'S' => {
                            assert!(m.shelter.is_none());
                            m.shelter = Some(p);
                        }
                        '.' => {}
                        _ => unreachable!("unknown char"),
                    }
                    m.open.insert(p); // robot and shelter are on open spaces too
                }
            }
            mazes
        })
        .collect_vec()
}

pub fn part_one(input: &str) -> Option<u64> {
    // looks simple, find the inner mazes (that way don't have to deal with shared walls) and start places
    // then use astar (or similar) to find path for each @ -> S (three per block of mazes)
    let mazes = parse_input(input);
    // for (idx, maze_group) in mazes.iter().enumerate() {
    //     println!("group {} has {} mazes", idx, maze_group.len());
    // }
    // dbg!(&mazes);
    let answer = mazes
        .iter()
        .map(|group| {
            group
                .iter()
                .map(|maze| maze.solve().expect("should have been a path"))
                .sum::<u64>()
        })
        .product();
    Some(answer)
}

// since all our positions are positive and tiny, we can pack directly into an integer
fn pack_points(pts: &[(i32, i32)]) -> u64 {
    debug_assert!((2..=5).contains(&pts.len()));

    // Store the tuple length (2..=5) in the top 4 bits (bits 60..63)
    let mut packed: u64 = (pts.len() as u64) << 60;

    for (i, &(x, y)) in pts.iter().enumerate() {
        debug_assert!((0..=50).contains(&x) && (0..=50).contains(&y));

        let shift = i * 12; // 6 bits for x + 6 bits for y = 12 bits per point
        packed |= (x as u64) << shift;
        packed |= (y as u64) << (shift + 6);
    }

    packed
}

fn unpack_points(packed: u64) -> Vec<(i32, i32)> {
    let len = (packed >> 60) as usize;
    debug_assert!((2..=5).contains(&len));

    (0..len)
        .map(|i| {
            let shift = i * 12;
            let x = ((packed >> shift) & 0x3F) as i32;
            let y = ((packed >> (shift + 6)) & 0x3F) as i32;
            (x, y)
        })
        .collect()
}

const N: (i32, i32) = (0, -1);
const E: (i32, i32) = (1, 0);
const S: (i32, i32) = (0, 1);
const W: (i32, i32) = (-1, 0);

pub fn part_two(input: &str) -> Option<u64> {
    // ugh. broadcast mode
    let mazes = parse_input(input);
    for mut maze_group in mazes {
        // think we're going to have to find the state across all N- mazes
        // so starting is hash?(m1.robot, m2.robot, ... mn.robot), goal is hash?(m1.shelter, m2.shelter, ... mn.shelter)
        // and then figure out where each N S E W transition will go for each state
        // bfs?

        let start = pack_points(
            maze_group
                .iter()
                .map(|m| m.robot.unwrap())
                .collect_vec()
                .as_slice(),
        );
        let goal = pack_points(
            maze_group
                .iter()
                .map(|m| m.shelter.unwrap())
                .collect_vec()
                .as_slice(),
        );
        let mut visited: HashSet<u64> = HashSet::new();
        let mut queue = VecDeque::new();
        queue.push_back(start);
        visited.insert(start);

        while !queue.is_empty() {
            let u = queue.pop_front().unwrap();
            let unpacked = unpack_points(u);
            let mut new_points = vec![];
            for (dx, dy) in &[N, S, E, W] {
                for (idx, maze) in maze_group.iter_mut().enumerate() {
                    // figure out what state would result from taking that direction across each maze
                    let new_pos = (unpacked[idx].0 + dx, unpacked[idx].1 + dy);
                    if maze.open.contains(&new_pos) {
                        new_points.push(new_pos); // move was valid on this maze
                    } else {
                        new_points.push(unpacked[idx]); // there wasn't an open space in this maze, it stayed put
                    }
                }

                let candidate = pack_points(&new_points); // todo
                dbg!(&candidate);
                if candidate == goal {
                    println!("solution found! {:?}", visited);
                }
                if !visited.contains(&candidate) {
                    queue.push_back(candidate);
                    visited.insert(candidate);
                }
            }
        }
        dbg!(&start, &goal);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_packing() {
        let result = pack_points(&[(0, 1), (2, 1), (3, 3)]);
        assert_eq!(result, 3458764517092368448);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(21 * 16 * 34));
    }
}
