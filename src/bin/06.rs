use std::collections::{HashMap, HashSet};

use itertools::Itertools;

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
