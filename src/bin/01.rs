use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let i = input.lines().filter_map(|l| l.parse::<u64>().ok());

    let mut m = HashMap::new();
    for n in i {
        m.entry(n).and_modify(|x| *x += 1).or_insert(1);
    }
    let mut v = m.iter().collect::<Vec<_>>();
    v.sort_unstable_by(|&(_, a), &(_, b)| b.cmp(a));

    Some(v.iter().take(3).fold(1, |acc, &(k, _)| acc * k))
}

pub fn part_two(input: &str) -> Option<u64> {
    let i = input.lines().filter_map(|l| l.parse::<u64>().ok());

    let mut m = HashMap::new();
    for n in i {
        m.entry(n).and_modify(|x| *x += 1).or_insert(1);
    }
    let mut v = m.iter().collect::<Vec<_>>();
    v.sort_unstable_by(|&(_, a), &(_, b)| a.cmp(b));

    Some(v.iter().take(3).fold(1, |acc, &(k, _)| acc * k))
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
