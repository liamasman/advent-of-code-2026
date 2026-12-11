use std::ops::Neg;
use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {

    let instructions = parse_instructions(input);
    let part_one_result = part_one(&instructions);

    DayResult {
        part1: part_one_result.to_string(),
        part2: "".to_string()
    }
}

fn parse_instructions(input: &[String]) -> Vec<Box<Instruction>> {
    let mut instructions = Vec::new();
    for line in input {
        let instruction = parse_instruction(line);
        instructions.push(instruction);
    }
    instructions
}

fn parse_instruction(input: &str) -> Box<Instruction> {

    match input.split_once(" if ") {
        None => {
            let action = input
                .get(6..)
                .expect("Input too short")
                .trim();
            build_instruction(action, Box::new(|_| true))
        }
        Some((action, predicate)) => {
            let predicate = parse_predicate(predicate);
            build_instruction(&action[6..], predicate)
        }
    }

}

fn parse_predicate(input: &str) -> Box<dyn Fn(i64) -> bool> {
    let value: i64 = input
        .get(6..)
        .expect("Input too short for value")
        .trim()
        .parse()
        .expect("Could not parse value");

    match input.as_bytes().get(4) {
        Some(b'<') => Box::new(move |acc| acc < value),
        Some(b'>') => Box::new(move |acc| acc > value),
        _ => panic!("Could not parse comparator for input {input}"),
    }
}

fn build_instruction(action: &str, predicate: Box<dyn Fn(i64) -> bool>) -> Box<Instruction> {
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

    Box::new(Instruction{
        value,
        negate_acc,
        predicate
    })
}

fn part_one(instructions: &Vec<Box<Instruction>>) -> i64 {
    let mut acc = 2026;
    for instruction in instructions {
        acc = instruction.apply(acc);
    }
    acc
}

struct Instruction {
    value: i64,
    negate_acc: bool,
    predicate: Box<dyn Fn(i64) -> bool>,
}

impl Instruction {
    fn apply(&self, val: i64) -> i64 {
        if (self.predicate)(val) {
            let acc = if self.negate_acc { val.neg() } else { val };
            acc + self.value
        } else {
            val
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_instruction_test() {
        let instruction = parse_instruction("acc = acc + 123");
        assert_eq!(instruction.value, 123);
        assert_eq!(false, instruction.negate_acc);
        assert_eq!(true, (instruction.predicate)(23));

        let instruction = parse_instruction("acc = acc + -123");
        assert_eq!(instruction.value, -123);
        assert_eq!(false, instruction.negate_acc);
        assert_eq!(true, (instruction.predicate)(23));

        let instruction = parse_instruction(&"acc = 1538 - acc");
        assert_eq!(instruction.value, 1538);
        assert_eq!(true, instruction.negate_acc);
        assert_eq!(true, (instruction.predicate)(23));

        let instruction = parse_instruction(&"acc = -1538 - acc");
        assert_eq!(instruction.value, -1538);
        assert_eq!(true, instruction.negate_acc);
        assert_eq!(true, (instruction.predicate)(23));


        let instruction = parse_instruction("acc = acc + 123 if acc < 460");
        assert_eq!(instruction.value, 123);
        assert_eq!(false, instruction.negate_acc);
        assert_eq!(true, (instruction.predicate)(23));
        assert_eq!(false, (instruction.predicate)(500));
        assert_eq!(false, (instruction.predicate)(461));

        let instruction = parse_instruction("acc = acc + -123 if acc > 342");
        assert_eq!(instruction.value, -123);
        assert_eq!(false, instruction.negate_acc);
        assert_eq!(true, (instruction.predicate)(500));
        assert_eq!(false, (instruction.predicate)(2));

        let instruction = parse_instruction(&"acc = 1538 - acc");
        assert_eq!(instruction.value, 1538);
        assert_eq!(true, instruction.negate_acc);
        assert_eq!(true, (instruction.predicate)(23));

        let instruction = parse_instruction(&"acc = -1538 - acc");
        assert_eq!(instruction.value, -1538);
        assert_eq!(true, instruction.negate_acc);
        assert_eq!(true, (instruction.predicate)(23));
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
}