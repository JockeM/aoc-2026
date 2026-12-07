use std::{collections::HashMap, ops::Div};

advent_of_code::solution!(7);

type Pos = (i32, i32);
type Offfset = (i32, i32);

#[derive(Debug)]
enum StepType {
    Exakt(Pos),
    Relative(Offfset, String),
    Between(String, String),
}

// A is at 10606,13707
// B is +17,-161 from A
// C is -91,+60 from D
// E is at 10379,13888
// G is +0,-0 from H
// SHOVEL is between F and C
// F is at 9960,13817
// D is between E and B

fn parse(input: &str) -> HashMap<String, StepType> {
    input
        .lines()
        .map(|line| {
            let words: Vec<_> = line.split_whitespace().collect();
            let [letter, "is", rest @ ..] = words.as_slice() else {
                panic!("invalid step: {line}");
            };

            let step = match rest {
                ["between", a, "and", b] => StepType::Between(a.to_string(), b.to_string()),
                ["at", coords] => StepType::Exakt(parse_pos(coords)),
                [offset, "from", from] => StepType::Relative(parse_pos(offset), from.to_string()),
                _ => panic!("invalid step: {line}"),
            };

            (letter.to_string(), step)
        })
        .collect()
}

fn parse_pos(text: &str) -> Pos {
    let (x, y) = text.split_once(',').expect("expected x,y");
    (x.parse().unwrap(), y.parse().unwrap())
}

fn get_position(key: &str, map: &HashMap<String, StepType>) -> Pos {
    match map.get(key).unwrap() {
        StepType::Exakt(pos) => *pos,
        StepType::Relative(offset, to) => {
            let pos = get_position(&to, map);

            (pos.0 + offset.0, pos.1 + offset.1)
        }
        StepType::Between(a, b) => {
            let a_pos = get_position(&a, map);
            let b_pos = get_position(&b, map);

            ((a_pos.0 + b_pos.0).div(2), (a_pos.1 + b_pos.1).div(2))
        }
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let map = parse(input);
    let r = get_position("SHOVEL", &map);

    Some(format!("{},{}", r.0, r.1))
}

pub fn part_two(_input: &str) -> Option<String> {
    None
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
