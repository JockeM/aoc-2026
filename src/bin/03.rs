use std::{collections::HashSet, ops::Add};

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let map = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(x, c)| if c == '#' { Some((y, x)) } else { None })
        })
        .collect::<HashSet<_>>();

    let max_x = map.iter().map(|a| a.1).max()?;

    let mut count = 0;
    for &(y, x) in &map {
        for i in 1..=max_x {
            if map.contains(&(y, x + i))
                && map.contains(&(y + i, x))
                && map.contains(&(y + i, x + i))
            {
                count += 1
            }
        }
    }

    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let map = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(x, c)| if c == '#' { Some((y, x)) } else { None })
        })
        .collect::<HashSet<_>>();

    let max = map.iter().map(|a| a.1).max()?;

    let mut count = 0;
    for &(y, x) in &map {
        for size in 1..=max {
            for rotation in 1..=size {
                if map.contains(&(y.add(rotation), (x + size).wrapping_sub(rotation)))
                    && map.contains(&(y + size, (x + size).wrapping_sub(rotation * 2)))
                    && map.contains(&((y + size).wrapping_sub(rotation), x.wrapping_sub(rotation)))
                {
                    count += 1;
                }
            }
        }
    }

    Some(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

        let result = part_two(input);
        assert_eq!(result, Some(6));
        let input = "#######
#######
#######
#######
#######
#######
#######";

        let result = part_two(input);
        assert_eq!(result, Some(196));
    }
}
