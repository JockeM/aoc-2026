use itertools::Itertools;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        input
            .lines()
            .filter_map(|l| l.parse::<u64>().ok())
            .counts()
            .iter()
            .k_largest_relaxed_by(3, |&a, &b| a.1.cmp(b.1))
            .fold(1, |acc, v| acc * v.0) as u64,
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(
        input
            .lines()
            .filter_map(|l| l.parse::<u64>().ok())
            .counts()
            .iter()
            .k_smallest_relaxed_by(3, |&a, &b| a.1.cmp(b.1))
            .fold(1, |acc, v| acc * v.0) as u64,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
