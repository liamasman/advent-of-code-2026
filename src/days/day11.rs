use std::cmp::{max, min};
use std::ops::Neg;
use crate::days::day11::Comparator::{GreaterThan, LessThan};
use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    let instructions = parse_instructions(input);
    DayResult {
        part1: part_one(&instructions).to_string(),
        part2: part_two(&instructions).to_string()
    }
}

fn parse_instructions(input: &[String]) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    for line in input {
        let instruction = parse_instruction(line);
        instructions.push(instruction);
    }
    instructions
}

fn parse_instruction(input: &str) -> Instruction {

    match input.split_once(" if acc ") {
        None => {
            let action = input
                .get(6..)
                .expect("Input too short")
                .trim();
            build_instruction(action, None)
        }
        Some((action, predicate)) => {
            build_instruction(
                &action[6..],
                Some(Comparator::from(predicate))
            )
        }
    }

}

fn build_instruction(action: &str, comparator: Option<Comparator>) -> Instruction {
    let (value, negate_acc) : (i64, bool) = if action.starts_with("acc") {
        let value = action.split_once(" + ")
            .expect("No '+'")
            .1
            .parse()
            .expect("Could not parse value");
        (value, false)
    } else {
        let value = action.split_once(" - ")
            .expect("No '-'")
            .0
            .parse()
            .expect("Could not parse value");
        (value, true)
    };

   Instruction{
       delta: value,
        negate_acc,
        comparator,
    }
}

fn part_one(instructions: &Vec<Instruction>) -> i64 {
    let mut acc = 2026;
    for instruction in instructions {
        acc = instruction.apply(acc);
    }
    acc
}

fn part_two(instructions: &Vec<Instruction>) -> i64 {
    let mut acc = vec![(2026, 2026)];

    for instruction in instructions.iter().rev() {
        acc = acc.iter()
            .map(|&range| instruction.apply_rev(range))
            .flat_map(Vec::into_iter)
            .collect();

        acc = merge_boundaries(&acc);
    }

    count_values_in_ranges(acc)
}

fn count_values_in_ranges(ranges: Vec<(i64, i64)>) -> i64 {
    ranges.iter()
        .map(|(a, b)| { b - a + 1 })
        .sum()
}

#[derive(PartialEq, Debug)]
struct Instruction {
    delta: i64,
    negate_acc: bool,
    comparator: Option<Comparator>,
}

impl Instruction {
    fn apply(&self, val: i64) -> i64 {
        if self.matches_predicate(val) {
            let acc = if self.negate_acc { val.neg() } else { val };
            acc + self.delta
        } else {
            val
        }
    }

    fn matches_predicate(&self, val: i64) -> bool {
        match self.comparator {
            None => true,
            Some(GreaterThan(boundary)) => val > boundary,
            Some(LessThan(boundary)) => val < boundary,
        }
    }

    fn apply_rev(&self, post_range: (i64, i64)) -> Vec<(i64, i64)> {
        match (self.comparator, self.negate_acc) {
            (None, false) => vec![(post_range.0 - self.delta, post_range.1 - self.delta)],
            (None, true) => vec![(self.delta - post_range.1, self.delta - post_range.0)],
            (Some(GreaterThan(boundary)), false) => self.reverse_greater_than_with_boundary_positive_acc(post_range, boundary),
            (Some(LessThan(boundary)), false) => self.reverse_less_than_with_boundary_positive_acc(post_range, boundary),
            (Some(GreaterThan(boundary)), true) => self.reverse_greater_than_with_boundary_negative_acc(post_range, boundary),
            (Some(LessThan(boundary)), true) => self.reverse_less_than_with_boundary_negative_acc(post_range, boundary),
        }
    }

    fn reverse_greater_than_with_boundary_positive_acc(&self, post_range: (i64, i64), boundary: i64) -> Vec<(i64, i64)>{
        assert_range(post_range);
        let no_condition = Self::restrict_range_to_less_than_or_equal_to(post_range, boundary);
        let shifted = Self::restrict_range_to_greater_than((post_range.0 - self.delta, post_range.1 - self.delta), boundary);

        Self::sort_and_filter_ranges(no_condition, shifted)
    }

    fn reverse_greater_than_with_boundary_negative_acc(&self, post_range: (i64, i64), boundary: i64) -> Vec<(i64, i64)> {
        assert_range(post_range);
        let no_condition = Self::restrict_range_to_less_than_or_equal_to(post_range, boundary);
        let shifted = Self::restrict_range_to_greater_than((self.delta - post_range.1, self.delta - post_range.0), boundary);

        Self::sort_and_filter_ranges(no_condition, shifted)
    }

    fn reverse_less_than_with_boundary_positive_acc(&self, post_range: (i64, i64), boundary: i64) -> Vec<(i64, i64)> {
        assert_range(post_range);
        let no_condition = Self::restrict_range_to_greater_than_or_equal_to(post_range, boundary);
        let shifted = Self::restrict_range_to_less_than((post_range.0 - self.delta, post_range.1 - self.delta), boundary);

        Self::sort_and_filter_ranges(no_condition, shifted)
    }

    fn reverse_less_than_with_boundary_negative_acc(&self, post_range: (i64, i64), boundary: i64) -> Vec<(i64, i64)> {
        assert_range(post_range);
        let no_condition = Self::restrict_range_to_greater_than_or_equal_to(post_range, boundary);
        let shifted = Self::restrict_range_to_less_than((self.delta - post_range.1, self.delta - post_range.0), boundary);

        Self::sort_and_filter_ranges(no_condition, shifted)
    }

    fn restrict_range_to_less_than(range: (i64, i64), boundary: i64) -> Option<(i64, i64)> {
        assert_range(range);
        if range.0 >= boundary {
            None
        } else {
            Some((range.0, min(range.1, boundary - 1)))
        }
    }

    fn restrict_range_to_less_than_or_equal_to(range: (i64, i64), boundary: i64) -> Option<(i64, i64)> {
        assert_range(range);
        if range.0 > boundary {
            None
        } else {
            Some((range.0, min(range.1, boundary)))
        }
    }

    fn restrict_range_to_greater_than(range: (i64, i64), boundary: i64) -> Option<(i64, i64)> {
        assert_range(range);
        if range.1 <= boundary {
            None
        } else {
            Some((max(boundary + 1, range.0), range.1))
        }
    }

    fn restrict_range_to_greater_than_or_equal_to(range: (i64, i64), boundary: i64) -> Option<(i64, i64)> {
        assert_range(range);
        if range.1 < boundary {
            None
        } else {
            Some((max(boundary, range.0), range.1))
        }
    }

    fn sort_and_filter_ranges(no_condition: Option<(i64, i64)>, shifted: Option<(i64, i64)>) -> Vec<(i64, i64)> {
        match (no_condition, shifted) {
            (Some(a), Some(b)) if a.0 < b.0 => vec![a, b],
            (Some(a), Some(b)) => vec![b, a],
            (Some(a), None) => vec![a],
            (None, Some(b)) => vec![b],
            (None, None) => Vec::new(),
        }
    }
}

fn assert_range(range: (i64, i64)) {
    assert!(range.0 <= range.1);
}

fn merge_boundaries(boundaries: &[(i64, i64)]) -> Vec<(i64, i64)> {
    let mut sorted: Vec<(i64, i64)> = boundaries.into();
    sorted.sort_by(|first, second| first.0.cmp(&second.0));

    let mut index = 0;
    while index + 1 < sorted.len() {
        let first = sorted[index];
        let second = sorted[index + 1];

        if first.1 >= second.0 - 1 {
            sorted.remove(index + 1);
            sorted[index] = (first.0, max(first.1, second.1));
        } else {
            index += 1;
        }
    }
    sorted
}


#[derive(PartialEq, Debug, Copy, Clone)]
enum Comparator {
    GreaterThan(i64),
    LessThan(i64),
}

impl Comparator {
    fn from(val: &str) -> Comparator {
        match val.get(0..1) {
            Some(">") => GreaterThan(val[2..].parse().expect("Could not parse value")),
            Some("<") => LessThan(val[2..].parse().expect("Could not parse value")),
            _ => panic!("Could not parse val {}", val)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_instruction_test() {
        let instruction = parse_instruction("acc = acc + 123");
        let expected = Instruction {
            delta: 123,
            negate_acc: false,
            comparator: None,
        };
        assert_eq!(instruction, expected);

        let instruction = parse_instruction("acc = acc + -123");
        let expected = Instruction {
            delta: -123,
            negate_acc: false,
            comparator: None,
        };
        assert_eq!(instruction, expected);

        let instruction = parse_instruction(&"acc = 1538 - acc");
        let expected = Instruction {
            delta: 1538,
            negate_acc: true,
            comparator: None,
        };
        assert_eq!(instruction, expected);

        let instruction = parse_instruction(&"acc = -1538 - acc");
        let expected = Instruction {
            delta: -1538,
            negate_acc: true,
            comparator: None,
        };
        assert_eq!(instruction, expected);


        let instruction = parse_instruction("acc = acc + 123 if acc < 460");
        let expected = Instruction {
            delta: 123,
            negate_acc: false,
            comparator: Some(LessThan(460)),
        };
        assert_eq!(instruction, expected);

        let instruction = parse_instruction("acc = acc + -123 if acc > 342");
        let expected = Instruction {
            delta: -123,
            negate_acc: false,
            comparator: Some(GreaterThan(342)),
        };
        assert_eq!(instruction, expected);

        let instruction = parse_instruction(&"acc = 1538 - acc");
        let expected = Instruction {
            delta: 1538,
            negate_acc: true,
            comparator: None,
        };
        assert_eq!(instruction, expected);

        let instruction = parse_instruction(&"acc = -1538 - acc");
        let expected = Instruction {
            delta: -1538,
            negate_acc: true,
            comparator: None,
        };
        assert_eq!(instruction, expected);

        let instruction = parse_instruction(&"acc = -1538 - acc if acc > 230");
        let expected = Instruction {
            delta: -1538,
            negate_acc: true,
            comparator: Some(GreaterThan(230)),
        };
        assert_eq!(instruction, expected);
    }

    #[test]
    fn part_one_test() {
        let input = vec![
            "acc = acc + 48 if acc < 460".to_owned(),
            "acc = 1538 - acc".to_owned(),
            "acc = 2109 - acc if acc > 1055".to_owned(),
            "acc = acc + 513".to_owned(),
            "acc = acc + -8 if acc > 1554".to_owned(),
            "acc = 3937 - acc".to_owned(),
            "acc = 4773 - acc if acc > 2385".to_owned(),
            "acc = acc + 1 if acc > 2380".to_owned(),
            "acc = 4765 - acc if acc < 2382".to_owned(),
            "acc = acc + -1 if acc < 2384".to_owned(),
            "acc = 4769 - acc if acc < 2385".to_owned(),
            "acc = acc + -359".to_owned(),
        ];
        let parsed = parse_instructions(&input);
        assert_eq!(part_one(&parsed), 3545);
    }

    #[test]
    fn apply_instruction_reverse_on_non_condition_positive_acc_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: false,
            comparator: None,
        };
        let result = instruction.apply_rev((14, 53));
        let expected = vec![(-21, 18)];
        assert_eq!(result, expected);
    }

    #[test]
    fn apply_instruction_reverse_on_non_condition_negative_acc_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: true,
            comparator: None,
        };
        let result = instruction.apply_rev((21, 53));
        let expected = vec![(-18, 14)];
        assert_eq!(result, expected);
    }

    #[test]
    fn apply_greater_than_conditional_instruction_reverse_positive_acc_below_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: false,
            comparator: Some(GreaterThan(18)),
        };
        let result = instruction.apply_rev((-5, 17));
        let expected = vec![(-5, 17)];
        assert_eq!(result, expected)
    }

    #[test]
    fn apply_greater_than_condition_instruction_reverse_positive_acc_above_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: false,
            comparator: Some(GreaterThan(-41)),
        };
        let result = instruction.apply_rev((38, 49));
        let expected = vec![(3, 14)];
        assert_eq!(result, expected)
    }

    #[test]
    fn apply_greater_than_condition_instruction_reverse_positive_acc_input_around_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: false,
            comparator: Some(GreaterThan(3)),
        };
        let result = instruction.apply_rev((-5, 17));
        let expected = vec![(-5, 3)];
        assert_eq!(result, expected)
    }

    #[test]
    fn apply_greater_than_condition_instruction_reverse_positive_acc_condition_output_around_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: false,
            comparator: Some(GreaterThan(-22)),
        };
        let result = instruction.apply_rev((-5, 17));
        let expected = vec![(-21, -18)];
        assert_eq!(result, expected)
    }

    #[test]
    fn apply_less_than_conditional_instruction_reverse_positive_acc_below_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: false,
            comparator: Some(LessThan(30)),
        };
        let result = instruction.apply_rev((-10, 20));
        let expected = vec![(-45, -15)];
        assert_eq!(result, expected)
    }

    #[test]
    fn apply_less_than_conditional_instruction_reverse_positive_acc_above_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: false,
            comparator: Some(LessThan(-80)),
        };
        let result = instruction.apply_rev((-10, 20));
        let expected = vec![(-10, 20)];
        assert_eq!(result, expected)
    }

    #[test]
    fn apply_less_than_conditional_instruction_reverse_positive_acc_next_around_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: false,
            comparator: Some(LessThan(0)),
        };
        let result = instruction.apply_rev((-10, 20));
        let expected = vec![(-45, -15), (0, 20)];
        assert_eq!(result, expected)
    }

    #[test]
    fn apply_less_than_conditional_instruction_reverse_positive_acc_conditional_next_around_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: false,
            comparator: Some(LessThan(-32)),
        };
        let result = instruction.apply_rev((-10, 20));
        let expected = vec![(-45, -33), (-10, 20)];
        assert_eq!(result, expected)
    }

    #[test]
    fn apply_greater_than_conditional_instruction_reverse_negative_acc_below_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: true,
            comparator: Some(GreaterThan(45)),
        };
        let result = instruction.apply_rev((-5, 17));
        let expected = vec![(-5, 17)];
        assert_eq!(result, expected)
    }

    #[test]
    fn apply_greater_than_condition_instruction_reverse_negative_acc_above_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: true,
            comparator: Some(GreaterThan(-41)),
        };
        let result = instruction.apply_rev((-5, 17));
        let expected = vec![(18, 40)];
        assert_eq!(result, expected)
    }

    #[test]
    fn apply_greater_than_condition_instruction_reverse_negative_acc_input_around_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: true,
            comparator: Some(GreaterThan(3)),
        };
        let result = instruction.apply_rev((-5, 17));
        let expected = vec![(-5, 3), (18, 40)];
        assert_eq!(result, expected)
    }

    #[test]
    fn apply_greater_than_condition_instruction_reverse_negative_acc_condition_output_around_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: true,
            comparator: Some(GreaterThan(22)),
        };
        let result = instruction.apply_rev((-5, 17));
        let expected = vec![(-5, 17), (23, 40)];
        assert_eq!(result, expected)
    }

    #[test]
    fn apply_less_than_conditional_instruction_reverse_negative_acc_below_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: true,
            comparator: Some(LessThan(50)),
        };
        let result = instruction.apply_rev((-5, 17));
        let expected = vec![(18, 40)];
        assert_eq!(result, expected)
    }

    #[test]
    fn apply_less_than_conditional_instruction_reverse_negative_acc_above_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: true,
            comparator: Some(LessThan(-80)),
        };
        let result = instruction.apply_rev((-5, 17));
        let expected = vec![(-5, 17)];
        assert_eq!(result, expected)
    }

    #[test]
    fn apply_less_than_conditional_instruction_reverse_negative_acc_next_around_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: true,
            comparator: Some(LessThan(0)),
        };
        let result = instruction.apply_rev((-5, 17));
        let expected = vec![(0, 17)];
        assert_eq!(result, expected)
    }

    #[test]
    fn apply_less_than_conditional_instruction_reverse_negative_acc_conditional_next_around_boundary_test() {
        let instruction = Instruction {
            delta: 35,
            negate_acc: true,
            comparator: Some(LessThan(32)),
        };
        let result = instruction.apply_rev((-5, 17));
        let expected = vec![(18, 31)];
        assert_eq!(result, expected)
    }

    #[test]
    fn found_test_case_one() {
        let instruction = Instruction {
            delta: -1,
            negate_acc: false,
            comparator: Some(LessThan(2384)),
        };
        let result = instruction.apply_rev((2384, 2385));
        let expected = vec![(2384, 2385)];
    }

    #[test]
    fn part_two_test() {
        let input = vec![
            "acc = acc + 48 if acc < 460".to_owned(),
            "acc = 1538 - acc".to_owned(),
            "acc = 2109 - acc if acc > 1055".to_owned(),
            "acc = acc + 513".to_owned(),
            "acc = acc + -8 if acc > 1554".to_owned(),
            "acc = 3937 - acc".to_owned(),
            "acc = 4773 - acc if acc > 2385".to_owned(),
            "acc = acc + 1 if acc > 2380".to_owned(),
            "acc = 4765 - acc if acc < 2382".to_owned(),
            "acc = acc + -1 if acc < 2384".to_owned(),
            "acc = 4769 - acc if acc < 2385".to_owned(),
            "acc = acc + -359".to_owned(),
        ];
        let parsed = parse_instructions(&input);
        assert_eq!(part_two(&parsed), 40);
    }
}