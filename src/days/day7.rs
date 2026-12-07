use std::fmt::{Display, Formatter};
use std::str::FromStr;
use std::sync::LazyLock;
use regex::Regex;
use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    let instructions = parse_instructions(input);
    let part_one_result = part_one(&instructions);
    DayResult{
        part1: part_one_result.to_string(),
        part2: "".to_owned(),
    }
}

type LocationId = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Coordinates(isize, isize);

impl Display for Coordinates {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

#[derive(PartialEq, Debug, Clone)]
enum LocationInstruction {
    EXACT(ExactInstruction),
    RELATIVE(RelativeInstruction),
    BETWEEN(BetweenInstruction)
}

#[derive(PartialEq, Debug, Clone)]
struct ExactInstruction {
    location_id: LocationId,
    coordinates: Coordinates,
}

#[derive(PartialEq, Debug, Clone)]
struct RelativeInstruction {
    location_id: LocationId,
    relative_to_id: LocationId,
    relative_coordinates: Coordinates,
}

#[derive(PartialEq, Debug, Clone)]
struct BetweenInstruction {
    location_id: LocationId,
    between_ids: (LocationId, LocationId),
}

fn parse_instructions(input: &[String]) -> Vec<LocationInstruction> {
    input.iter()
        .map(|l| parse_instruction(l))
        .filter(Option::is_some)
        .map(Option::unwrap)
        .collect()
}

fn parse_instruction(instruction: &str) -> Option<LocationInstruction> {
    match instruction {
        l if l.contains("is at") => Some(parse_exact_instruction(l)),
        l if l.contains("from") => Some(parse_relative_instruction(l)),
        l if l.contains("is between") => Some(parse_between_instruction(l)),
        _ => None
    }
}

fn parse_exact_instruction(instruction: &str) -> LocationInstruction {
    static EXACT_INSTRUCTION_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([A-Z]+) is at (-?\d+),(-?\d+)").unwrap());

    let captures = EXACT_INSTRUCTION_RE.captures(instruction).unwrap();
    let location_id = LocationId::from_str(captures.get(1).unwrap().as_str()).unwrap();
    let x = captures.get(2).unwrap().as_str().parse::<isize>().unwrap();
    let y = captures.get(3).unwrap().as_str().parse::<isize>().unwrap();
    let coordinates = Coordinates(x, y);
    LocationInstruction::EXACT(ExactInstruction {
        location_id,
        coordinates
    })
}

fn parse_relative_instruction(instruction: &str) -> LocationInstruction {
    static RELATIVE_INSTRUCTION_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([A-Z]+) is \+?(-?\d+),(-?\d+) from ([A-Z]+)").unwrap());

    let captures = RELATIVE_INSTRUCTION_RE.captures(instruction).unwrap();
    let location_id = LocationId::from_str(captures.get(1).unwrap().as_str()).unwrap();
    let d_x = captures.get(2).unwrap().as_str().parse::<isize>().unwrap();
    let d_y = captures.get(3).unwrap().as_str().parse::<isize>().unwrap();
    let relative_coordinates = Coordinates(d_x, d_y);
    let relative_to_id = LocationId::from_str(captures.get(4).unwrap().as_str()).unwrap();
    LocationInstruction::RELATIVE(RelativeInstruction{
        location_id,
        relative_to_id,
        relative_coordinates,
    })
}


fn parse_between_instruction(instruction: &str) -> LocationInstruction {
    static BETWEEN_INSTRUCTION_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap());

    let captures = BETWEEN_INSTRUCTION_RE.captures(instruction).unwrap();
    let location_id = LocationId::from_str(captures.get(1).unwrap().as_str()).unwrap();
    let id_a = LocationId::from_str(captures.get(2).unwrap().as_str()).unwrap();
    let id_b = LocationId::from_str(captures.get(3).unwrap().as_str()).unwrap();
    let between_ids = (id_a, id_b);

    LocationInstruction::BETWEEN(BetweenInstruction{
        location_id,
        between_ids,
    })
}

fn part_one(instructions: &[LocationInstruction]) -> Coordinates {
    Coordinates(0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_exact_location() {
        let input = "ALAMO is at 10606,-13707";
        let expected = LocationInstruction::EXACT(ExactInstruction{
            location_id: "ALAMO".to_owned(),
            coordinates: Coordinates(10606, -13707),
        });
        assert_eq!(parse_exact_instruction(&input), expected);
    }

    #[test]
    fn test_parse_relative_location() {
        let input = "AMARILLO is +17,-161 from TIPPERARY";
        let expected = LocationInstruction::RELATIVE(RelativeInstruction{
            location_id: "AMARILLO".to_owned(),
            relative_to_id: "TIPPERARY".to_owned(),
            relative_coordinates: Coordinates(17, -161),
        });
        assert_eq!(parse_relative_instruction(&input), expected);
    }

    #[test]
    fn test_parse_between_location() {
        let input = "HOMER is between ROCK and HARDPLACE";
        let expected = LocationInstruction::BETWEEN(BetweenInstruction{
            location_id: "HOMER".to_owned(),
            between_ids: ("ROCK".to_owned(), "HARDPLACE".to_owned()),
        });
        assert_eq!(parse_between_instruction(&input), expected)
    }
}