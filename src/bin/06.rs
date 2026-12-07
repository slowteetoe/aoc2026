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

fn layout_grid<'a>(adj: &HashMap<&'a str, HashSet<&'a str>>) -> HashMap<&'a str, (i32, i32)> {
    let corners = adj
        .iter()
        .filter(|&(_, adjacent)| adjacent.len() == 2)
        .collect_vec();
    // dbg!(&corners);
    let corner = *corners[0].0;
    let mut row = vec![corner];
    let (mut prev, mut cur) = (corner, *adj[corner].iter().next().unwrap());
    loop {
        row.push(cur);
        if adj[cur].len() == 2 {
            break;
        }
        let next = adj[cur]
            .iter()
            .copied()
            .find(|&node| node != prev && adj[node].len() <= 3)
            .unwrap();
        prev = cur;
        cur = next;
    }
    // fill downward, every node has exactly one neighbor that hasn't been placed
    // L/R are in this row, and we're filling downward, so row above is already covered
    // - only the cell below is empty

    let mut placed: HashSet<&str> = row.iter().copied().collect();
    let mut rows = vec![row];
    loop {
        let next = rows
            .last()
            .unwrap()
            .iter()
            .filter_map(|&node| adj[node].iter().copied().find(|m| !placed.contains(m)))
            .collect_vec();

        if next.is_empty() {
            break;
        }
        placed.extend(next.iter().copied());
        rows.push(next);
    }

    let mut grid = HashMap::new();
    for (idy, row) in rows.iter().enumerate() {
        for (idx, id) in row.iter().enumerate() {
            grid.insert(*id, (idx as i32, idy as i32));
            // print!("[{:^4}]", id); // nifty, center-aligned padding
        }
        // println!();
    }
    grid
}

pub fn part_two(input: &str) -> Option<String> {
    let mut adj = HashMap::<&str, HashSet<&str>>::new();
    input.trim().lines().for_each(|line| {
        let (num, rhs) = line.split_once("-").unwrap();
        rhs.split(",").for_each(|connection| {
            adj.entry(num).or_default().insert(connection);
            adj.entry(connection).or_default().insert(num);
        });
    });

    let grid = layout_grid(&adj);

    // I guess rotate through the transforms until we find one where light(x,y) + (dx,dy) == goal(x,y)
    // since it's not the current setup, we can just rotate 90 three times, then flip and rotate 90 three times
    let rotate = |(x, y): (i32, i32)| (y, -x);
    let flip = |(x, y): (i32, i32)| (-x, y);

    // only care about 4 points ->
    let light1 = grid["1"];
    let light2 = grid["2"];
    let light3 = grid["3"];
    let light2026 = grid["2026"];

    // now try to see if the transforms fit any of the grids
    let goals = &[(47, 30), (29, 59), (56, 35)];

    let mut transformed = [light1, light2, light3, light2026];

    for t in [rotate, rotate, rotate, flip, rotate, rotate, rotate, rotate] {
        transformed = transformed
            .iter()
            .map(|&p| t(p))
            .collect_vec()
            .try_into()
            .expect("should have been 4 elements");

        let shift = (goals[0].0 - transformed[0].0, goals[0].1 - transformed[0].1);

        if goals[0] == (transformed[0].0 + shift.0, transformed[0].1 + shift.1)
            && goals[1] == (transformed[1].0 + shift.0, transformed[1].1 + shift.1)
            && goals[2] == (transformed[2].0 + shift.0, transformed[2].1 + shift.1)
        {
            let answer = format!(
                "{},{}",
                transformed[3].0 + shift.0,
                transformed[3].1 + shift.1
            );
            return Some(answer);
        }
    }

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
