use std::collections::HashSet;
use crate::days::day5::Operation::{VALUE, REPLACE, BACKSPACE, DIVIDE, MULTIPLY, OCTAL};
use crate::domain::day_result::DayResult;

pub fn run(input: &str) -> DayResult {
    DayResult{
        part1: part_one(input).to_string(),
        part2: part_two(input).to_string(),
    }
}

fn part_one(input: &str) -> i64 {
    let actions = build_operations_from_input(input);
    let mut achieved_values: HashSet<i64> = HashSet::new();

    for i in 0..actions.len() {
        let action_1 = actions[i];
        for j in 0..actions.len() {
            let action_2 = actions[j];
            for k in 0..actions.len() {
                let action_3 = actions[k];
                achieved_values.insert(calculate_result(action_1, action_2, action_3));
            }
        }
    }

    achieved_values.into_iter().sum()
}

fn calculate_result(a1: Operation, a2: Operation, a3: Operation) -> i64 {
    let mut result = 0;
    result = apply_operation(a1, result);
    result = apply_operation(a2, result);
    result = apply_operation(a3, result);
    result
}

fn part_two(input: &str) -> i64 {
    let actions = build_operations_from_input(input);
    let mut achieved_values: HashSet<i64> = HashSet::new();

    find_all_values(&mut achieved_values, &actions, 0);

    achieved_values.into_iter().sum()
}

fn find_all_values(achieved_values: &mut HashSet<i64>, operations: &Vec<Operation>, start_value: i64) {
    for operation in operations.iter() {
        let next_value = apply_operation(*operation, start_value);
        if next_value > 9999 || start_value == next_value || achieved_values.contains(&next_value) {
            continue;
        }

        achieved_values.insert(next_value);
        find_all_values(achieved_values, &operations, next_value);
    }
}

fn apply_operation(operation: Operation, input: i64) -> i64 {
    match operation {
        VALUE(v) => append(input, v),
        MULTIPLY(v) => input * v,
        DIVIDE(v) => input / v,
        REPLACE(a, b) => replace(input, a, b),
        OCTAL => octal(input),
        BACKSPACE => backspace(input),
    }
}

fn append(prefix: i64, value: i64) -> i64 {
    if prefix == 0 {
        return value;
    }
    let mut result = prefix.to_string();
    result.push_str(value.to_string().as_str());
    result.parse().unwrap()
}

fn replace(input: i64, find: i64, replacement: i64) -> i64 {
    input.to_string()
        .replace(find.to_string().as_str(), replacement.to_string().as_str())
        .parse()
        .unwrap()
}

fn octal(input: i64) -> i64 {
    format!("{input:o}")
        .parse()
        .unwrap()
}

fn backspace(input: i64) -> i64 {
    input / 10
}

fn build_operations_from_input(input: &str) -> Vec<Operation> {
    input.split(' ')
        .map(convert_to_operation)
        .collect()
}

fn convert_to_operation(input: &str) -> Operation {
    let input_bytes = input.as_bytes();
    if input_bytes[0] as char != '[' || input_bytes[input_bytes.len() - 1] as char != ']' {
        panic!("Failed to decode operation string {input}")
    }

    match input_bytes[1] as char {
        '*' => MULTIPLY(input[2..input.len()-1].parse().unwrap()),
        '/' => DIVIDE(input[2..input.len()-1].parse().unwrap()),
        'o' => OCTAL,
        'b' => BACKSPACE,
        _ => {
            match input.find("->") {
                None => VALUE(input[1..input.len()-1].parse().unwrap()),
                Some(index) => {
                    let a = input[1..index].parse().unwrap();
                    let b = input[index+2..input.len()-1].parse().unwrap();
                    REPLACE(a, b)
                }
            }
        }
    }
}

#[derive(PartialEq, Debug, Clone, Copy)]
enum Operation {
    VALUE(i64),
    MULTIPLY(i64),
    DIVIDE(i64),
    REPLACE(i64, i64),
    OCTAL,
    BACKSPACE,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convert_to_operation_test() {
        assert_eq!(convert_to_operation("[321]"), VALUE(321));
        assert_eq!(convert_to_operation("[*91]"), MULTIPLY(91));
        assert_eq!(convert_to_operation("[/7]"), DIVIDE(7));
        assert_eq!(convert_to_operation("[oct]"), OCTAL);
        assert_eq!(convert_to_operation("[bksp]"), BACKSPACE);
        assert_eq!(convert_to_operation("[420->21]"), REPLACE(420, 21));
    }

    #[test]
    fn convert_to_operations_test() {
        assert_eq!(build_operations_from_input("[9] [*9] [/2] [1->9] [oct] [bksp]"),
                   vec!(VALUE(9), MULTIPLY(9), DIVIDE(2), REPLACE(1, 9), OCTAL, BACKSPACE));
    }

    #[test]
    fn apply_operation_test() {
        assert_eq!(apply_operation(VALUE(32), 0), 32);
        assert_eq!(apply_operation(VALUE(782), 21), 21782);
        assert_eq!(apply_operation(VALUE(0), 0), 0);
        assert_eq!(apply_operation(VALUE(0), 2), 20);

        assert_eq!(apply_operation(MULTIPLY(2), 14), 28);

        assert_eq!(apply_operation(DIVIDE(3), 321), 107);

        assert_eq!(apply_operation(OCTAL, 123), 173);

        assert_eq!(apply_operation(BACKSPACE, 26), 2);
        assert_eq!(apply_operation(BACKSPACE, 2), 0);
        assert_eq!(apply_operation(BACKSPACE, 0), 0);

        assert_eq!(apply_operation(REPLACE(1, 8), 101), 808);
        assert_eq!(apply_operation(REPLACE(0, 8), 0), 8);
    }

    #[test]
    fn part_one_given_case() {
        assert_eq!(part_one("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn part_two_given_case() {
        assert_eq!(part_two("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }
}