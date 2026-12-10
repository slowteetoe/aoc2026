use std::collections::HashSet;

use rustc_hash::FxHashMap;

advent_of_code::solution!(10);

type Point = (i32, i32);

#[derive(Debug)]
struct Maze {
    rows: usize,
    cols: usize,
    start: Point,
    goal: Point,
    open: HashSet<(i32, i32)>,
}

impl Maze {
    fn solve(&self) -> Option<u64> {
        None
    }
}

fn parse_input(input: &str) -> Vec<Vec<Maze>> {
    vec![vec![]]
}

pub fn part_one(input: &str) -> Option<u64> {
    // looks simple, find the inner mazes (that way don't have to deal with shared walls) and start places
    // then use astar (or similar) to find path for each @ -> S (three per block of mazes)
    let mazes = parse_input(input);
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
