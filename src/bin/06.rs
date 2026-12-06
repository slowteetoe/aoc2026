use std::collections::{HashMap, HashSet};

use itertools::Itertools;
use petgraph::{algo::astar, dot::Dot, graphmap::UnGraphMap};

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid = HashMap::<&str, HashSet<&str>>::new();
    input.trim().lines().for_each(|line| {
        let (num, rhs) = line.split_once("-").unwrap();
        rhs.split(",").for_each(|connection| {
            grid.entry(num).or_default().insert(connection);
            grid.entry(connection).or_default().insert(num);
        });
    });
    // dbg!(&grid);
    // any cell with less than 4 connections is dead (it's an outside cell) - remove the outer cells one layer at a time
    // until there's just one left
    let mut alive: HashSet<&str> = grid.keys().copied().collect();
    while alive.len() > 1 {
        let remove = alive
            .iter()
            .copied()
            .filter(|num| grid[num].iter().filter(|&m| alive.contains(m)).count() < 4)
            .collect_vec();
        for n in &remove {
            alive.remove(*n);
        }
        // dbg!(&remove, &alive);
    }
    Some(alive.iter().next().unwrap().parse().unwrap())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid = HashMap::<&str, HashSet<&str>>::new();
    input.trim().lines().for_each(|line| {
        let (num, rhs) = line.split_once("-").unwrap();
        rhs.split(",").for_each(|connection| {
            grid.entry(num).or_default().insert(connection);
            grid.entry(connection).or_default().insert(num);
        });
    });
    let corners = grid
        .iter()
        .filter(|&(_, adjacent)| adjacent.len() == 2)
        .collect_vec();
    dbg!(&corners);
    let sides = grid
        .iter()
        .filter(|&(_, adjacent)| adjacent.len() == 3)
        .collect_vec();
    dbg!(&sides);
    // can we figure out which are directly connected, building up from the corners?
    // (still won't know which are which though - does that matter? we just need a dx dy for all cells)

    // maybe build a graph, traverse to the known point(s) and determine delta from that?
    let mut adjacent: Vec<(&str, &str, i32)> = vec![];
    input.trim().lines().for_each(|line| {
        let (num, rhs) = line.split_once("-").unwrap();
        rhs.split(",").for_each(|connection| {
            adjacent.push((num, connection, 1i32));
        });
    });

    let grid = UnGraphMap::<&str, i32>::from_edges(&adjacent);
    println!(
        "Neighbors of 6: {:?}",
        grid.neighbors("6").collect::<Vec<_>>()
    );

    let start = *corners[0].0;
    let goal = "1";
    let path = astar::astar(&grid, start, |finish| finish == goal, |_| 1, |_| 0);
    dbg!(&path);

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
