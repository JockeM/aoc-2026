use itertools::Itertools;

advent_of_code::solution!(5);

// [9] [*9] [/2] [1->9] [oct] [bksp]

#[derive(Debug)]
enum Cmd {
    Print(u32),
    Multi(u32),
    Divid(u32),
    FromTo(u32, u32),
    Oct,
    Backspace,
}

fn parse(line: &str) -> Vec<Cmd> {
    line.split(' ')
        .map(|cmd| cmd.chars().collect_vec())
        .filter_map(|chars| {
            Some(match chars[1..chars.len() - 1] {
                [x] => Cmd::Print(x.to_digit(10)?),
                ['*', x] => Cmd::Multi(x.to_digit(10)?),
                ['/', x] => Cmd::Divid(x.to_digit(10)?),
                [a, '-', '>', b] => Cmd::FromTo(a.to_digit(10)?, b.to_digit(10)?),
                ['o', 'c', 't'] => Cmd::Oct,
                ['b', 'k', 's', 'p'] => Cmd::Backspace,
                _ => panic!("ahh"),
            })
        })
        .collect_vec()
}

pub fn part_one(input: &str) -> Option<u64> {
    let parsed = parse(input.trim());
    println!("{parsed:?}");
    // Parse
    // Permutations 3
    // Hashset
    // SUm
    None
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parsed() {
        let s = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        parse(s);
        assert_eq!(false, true);
    }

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
