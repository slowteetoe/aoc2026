use std::collections::HashSet;

use itertools::Itertools;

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
        None
    }
}

fn parse_input(input: &str) -> Vec<Vec<Maze>> {
    let maze_groups = input.trim().splitn(3, "\n\n").collect_vec();
    maze_groups
        .iter()
        .map(|&input| {
            let mut it = input.trim().lines();
            let cols = it.next().unwrap().len();
            let maze_width = (cols - 4) / 3;
            // I don't have to correct to a (0,0), just know which maze I'm building...
            // tbh, probably don't even need to do that...
            let mut mazes = vec![Maze::new(); 3];
            for (y, row) in input.trim().lines().enumerate() {
                for (x, c) in row.chars().enumerate() {
                    // which maze am I in?
                    let maze_idx = x / (maze_width + 2);

                    if c == '#' {
                        continue;
                    }
                    let m = &mut mazes[maze_idx];
                    let p = (x as i32, y as i32);
                    match c {
                        '@' => {
                            m.robot = Some(p);
                        }
                        'S' => {
                            m.shelter = Some(p);
                        }
                        '.' => {
                            m.open.insert(p);
                        }
                        _ => unreachable!("unknown char"),
                    }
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
    dbg!(&mazes);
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

pub fn part_two(input: &str) -> Option<u64> {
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
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
