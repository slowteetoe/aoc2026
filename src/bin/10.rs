use std::collections::{HashSet, VecDeque};

use itertools::Itertools;
use petgraph::{algo::astar, graphmap::UnGraphMap};
use rustc_hash::FxHashSet;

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
const BITS: u32 = 8; // bits per coordinate
const MASK: u128 = (1 << BITS) - 1;

fn pack_points(points: &[Point]) -> u128 {
    debug_assert!(
        points.len() * 2 * BITS as usize <= 128,
        "too many robots for a u128"
    );
    points.iter().fold(0u128, |acc, &(x, y)| {
        debug_assert!(x >= 0 && y >= 0 && x as u128 <= MASK && y as u128 <= MASK);
        (acc << (2 * BITS)) | ((x as u128) << BITS) | (y as u128)
    })
}

fn unpack_points(mut packed: u128, n: usize) -> Vec<Point> {
    let mut points = vec![(0, 0); n];
    for p in points.iter_mut().rev() {
        let y = (packed & MASK) as i32;
        packed >>= BITS;
        let x = (packed & MASK) as i32;
        packed >>= BITS;
        *p = (x, y);
    }
    points
}

const N: (i32, i32) = (0, -1);
const E: (i32, i32) = (1, 0);
const S: (i32, i32) = (0, 1);
const W: (i32, i32) = (-1, 0);

fn broadcast_steps(group: &[Maze]) -> Option<u64> {
    let start = pack_points(
        group
            .iter()
            .map(|m| m.robot.unwrap())
            .collect::<Vec<Point>>()
            .as_slice(),
    );
    let goal = pack_points(
        group
            .iter()
            .map(|m| m.shelter.unwrap())
            .collect::<Vec<Point>>()
            .as_slice(),
    );

    if start == goal {
        return Some(0);
    }

    let mut visited: FxHashSet<u128> = FxHashSet::default();
    let mut queue: VecDeque<(u128, u64)> = VecDeque::new(); // track depth
    visited.insert(start);
    queue.push_back((start, 0));

    while let Some((packed, depth)) = queue.pop_front() {
        let current = unpack_points(packed, group.len());
        for (dx, dy) in [N, S, E, W] {
            let candidate: Vec<Point> = group
                .iter()
                .zip(&current)
                .map(|(maze, &(x, y))| {
                    let next = (x + dx, y + dy);
                    if maze.open.contains(&next) {
                        next
                    } else {
                        (x, y)
                    }
                })
                .collect();

            let key = pack_points(&candidate);
            if key == goal {
                return Some(depth + 1); // one more instruction than the state we popped
            }
            if visited.insert(key) {
                queue.push_back((key, depth + 1));
            }
        }
    }
    None // goal unreachable
}

pub fn part_two(input: &str) -> Option<u64> {
    // ugh. broadcast mode
    let mazes = parse_input(input);
    mazes.iter().map(|group| broadcast_steps(group)).product()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[rstest]
    #[case(
        "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

        ",
        Some(21)
    )]
    #[case(
        "\
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

        ",
        Some(16)
    )]
    #[case(
        "\
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################

        ",
        Some(34)
    )]
    fn test_part_two(#[case] input: &str, #[case] expected: Option<u64>) {
        let result = part_two(input);
        assert_eq!(result, expected);
    }
}
