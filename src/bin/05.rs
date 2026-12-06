use std::collections::HashSet;

use itertools::Itertools;

advent_of_code::solution!(5);

// [9] [*9] [/2] [1->9] [oct] [bksp]

#[derive(Debug, Clone, Copy)]
enum Cmd {
    Print(u64),
    Multi(u64),
    Divid(u64),
    FromTo(char, char),
    Oct,
    Backspace,
}

fn parse(line: &str) -> Vec<Cmd> {
    line.split(' ')
        .map(|cmd| cmd.chars().collect_vec())
        .filter_map(|chars| {
            Some(match chars[1..chars.len() - 1] {
                [x] => Cmd::Print(x.to_digit(10)? as u64),
                ['*', x] => Cmd::Multi(x.to_digit(10)? as u64),
                ['/', x] => Cmd::Divid(x.to_digit(10)? as u64),
                [a, '-', '>', b] => Cmd::FromTo(a, b),
                ['o', 'c', 't'] => Cmd::Oct,
                ['b', 'k', 's', 'p'] => Cmd::Backspace,
                _ => panic!("ahh"),
            })
        })
        .collect_vec()
}

fn apply_cmd(value: u64, cmd: &Cmd) -> Option<u64> {
    match cmd {
        Cmd::Print(x) => format!("{value}{x}").parse::<u64>().ok(),
        Cmd::Multi(x) => Some(value * x),
        Cmd::Divid(x) => Some(value / x),
        Cmd::FromTo(a, b) => value
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse()
            .ok(),
        Cmd::Oct => format!("{value:o}").parse().ok(),
        Cmd::Backspace => {
            let mut s = value.to_string();
            _ = s.pop();
            s.parse().ok()
        }
    }
}

fn sum_cmds(cmds: &[Cmd]) -> Option<u64> {
    let mut value = 0;
    for cmd in cmds {
        if let Some(new_value) = apply_cmd(value, cmd) {
            value = new_value;
        }
    }

    Some(value)
}

pub fn part_one(input: &str) -> Option<u64> {
    let parsed = parse(input.trim());

    let variants = (1..=3)
        .flat_map(|len| {
            (0..len)
                .map(|_| parsed.iter().copied())
                .multi_cartesian_product()
        })
        .filter_map(|cmds| sum_cmds(&cmds))
        .unique()
        .sum();

    Some(variants)
}

fn step(value: u64, cmds: &[Cmd], seen: &mut HashSet<u64>) {
    for cmd in cmds {
        if let Some(new_value) = apply_cmd(value, cmd) {
            if new_value > 9999 || seen.contains(&new_value) {
                continue;
            }
            seen.insert(new_value);

            step(new_value, cmds, seen);
        }
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let cmds = parse(input.trim());
    let mut seen = HashSet::new();
    step(0, &cmds, &mut seen);
    Some(seen.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
