use itertools::Itertools;

advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let v = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut cursor = 0;
    for c in input.trim().chars() {
        let off = cursor % v.len();
        let mut vv = v.clone();
        vv.rotate_left(off);

        let next = vv.iter().skip(1).position(|&cc| c == cc).unwrap_or(5) + 1;
        cursor += next;
    }

    Some(cursor as u64)
}

fn order(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 5,
        'y' => 4,
        'g' => 3,
        'b' => 2,
        'v' => 1,
        _ => 0,
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let s = String::from_iter(
        input
            .trim()
            .chars()
            .sorted_by(|&a, &b| order(a).cmp(&order(b))),
    );
    part_one(&s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let e1 = part_one("obbvb");
        assert_eq!(e1, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two("vrvbvg");
        assert_eq!(result, Some(33));

        let result = part_two("vrvbvg");
        assert_eq!(result, Some(33));
    }
}
