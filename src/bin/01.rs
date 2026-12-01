use std::collections::HashMap;

use advent_of_code::input_to_int_list;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let inputs = input_to_int_list(input);
    let mut counts: HashMap<i64, i32> = HashMap::new();

    for input in inputs {
        *counts.entry(input).or_insert(0) += 1;
    }

    let mut entires: Vec<_> = counts.iter().collect();
    entires.select_nth_unstable_by(3, |(_, a), (_, b)| b.cmp(a));

    Some((entires[0].0 * entires[1].0 * entires[2].0) as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let inputs = input_to_int_list(input);
    let mut counts: HashMap<i64, i32> = HashMap::new();

    for input in inputs {
        *counts.entry(input).or_insert(0) += 1;
    }

    let mut entires: Vec<_> = counts.iter().collect();
    entires.select_nth_unstable_by(3, |(_, a), (_, b)| a.cmp(b));

    Some((entires[0].0 * entires[1].0 * entires[2].0) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
