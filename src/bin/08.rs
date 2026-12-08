use itertools::Itertools;

advent_of_code::solution!(8);

fn parse(input: &str) -> Option<(&str, usize, usize)> {
    let mut lines = input.lines();

    let seed = lines.next()?.strip_prefix("Seed: ")?;
    let start = lines
        .next()?
        .strip_prefix("Password start: ")?
        .parse()
        .ok()?;
    let length = lines
        .next()?
        .strip_prefix("Password length: ")?
        .parse()
        .ok()?;

    Some((seed, start, length))
}

pub fn part_one(input: &str) -> Option<String> {
    let (seed, start, length) = parse(input)?;
    let mut password = seed.chars().collect_vec();
    let mut i = 0;
    while password.len() < start + length {
        let lines = &password.clone()[i..=i + i];
        password.extend(lines.iter().rev());
        i += 1;
    }

    let start = start - 1;
    Some(password[start..start + length].iter().collect())
}

pub fn part_two(input: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        let result = part_one(input);
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
