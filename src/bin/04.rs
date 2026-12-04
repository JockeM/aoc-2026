use std::collections::HashSet;

use itertools::Itertools;

advent_of_code::solution!(4);

pub fn get_best(line: &Vec<char>) -> u64 {
    let possibe_chars = line.iter().filter(|&&c| c != '?').collect::<HashSet<_>>();
    if possibe_chars.is_empty() {
        return 1;
    }
    for length in 1..line.len() {
        let chunks = line.chunks(length).into_iter().collect_vec();
        if (0..length).all(|i| {
            possibe_chars.iter().any(|c| {
                chunks
                    .iter()
                    .all(|chunk| chunk.get(i).is_none_or(|&f| f == **c || f == '?'))
            })
        }) {
            return length as u64;
        }
    }

    line.len() as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    let data = input
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec();

    Some(data.iter().map(get_best).sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(get_best(&input.chars().filter(|&c| c != '\n').collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        //                     vrv
        let result = part_one("?rv");
        assert_eq!(result, Some(2));
        //                     ovyvo
        let result = part_one("o??v???y");
        assert_eq!(result, Some(5));
        //                     bvbg
        let result = part_one("??bg?v??");
        assert_eq!(result, Some(4));
        let result = part_one("??b?????");
        assert_eq!(result, Some(1));
        let result = part_one("???");
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
