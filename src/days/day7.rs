use std::collections::HashMap;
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

impl Coordinates {
    fn midpoint(a: &Coordinates, b: &Coordinates) -> Coordinates {
        Coordinates((a.0 + b.0)/2, (a.1 + b.1)/2)
    }
}

impl Coordinates {
    fn apply_relative(&self, relative_coordinates: &Coordinates) -> Coordinates {
        Coordinates(self.0 + relative_coordinates.0, self.1 + relative_coordinates.1)
    }
}

impl Display for Coordinates {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

#[derive(PartialEq, Debug, Clone)]
enum LocationInstruction {
    EXACT {
        location_id: LocationId,
        coordinates: Coordinates,
    },
    RELATIVE {
        location_id: LocationId,
        relative_to_id: LocationId,
        relative_coordinates: Coordinates,
    },
    BETWEEN {
        location_id: LocationId,
        between_ids: (LocationId, LocationId),
    }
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
    LocationInstruction::EXACT{
        location_id,
        coordinates
    }
}

fn parse_relative_instruction(instruction: &str) -> LocationInstruction {
    static RELATIVE_INSTRUCTION_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([A-Z]+) is \+?(-?\d+),\+?(-?\d+) from ([A-Z]+)").unwrap());

    let captures = RELATIVE_INSTRUCTION_RE.captures(instruction).unwrap();
    let location_id = LocationId::from_str(captures.get(1).unwrap().as_str()).unwrap();
    let d_x = captures.get(2).unwrap().as_str().parse::<isize>().unwrap();
    let d_y = captures.get(3).unwrap().as_str().parse::<isize>().unwrap();
    let relative_coordinates = Coordinates(d_x, d_y);
    let relative_to_id = LocationId::from_str(captures.get(4).unwrap().as_str()).unwrap();
    LocationInstruction::RELATIVE{
        location_id,
        relative_to_id,
        relative_coordinates,
    }
}


fn parse_between_instruction(instruction: &str) -> LocationInstruction {
    static BETWEEN_INSTRUCTION_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap());

    let captures = BETWEEN_INSTRUCTION_RE.captures(instruction).unwrap();
    let location_id = LocationId::from_str(captures.get(1).unwrap().as_str()).unwrap();
    let id_a = LocationId::from_str(captures.get(2).unwrap().as_str()).unwrap();
    let id_b = LocationId::from_str(captures.get(3).unwrap().as_str()).unwrap();
    let between_ids = (id_a, id_b);

    LocationInstruction::BETWEEN{
        location_id,
        between_ids,
    }
}

fn part_one(instructions: &[LocationInstruction]) -> Coordinates {
    let instructions_index: HashMap<&LocationId, Vec<&LocationInstruction>> = build_instructions_index(instructions);

    let shovel: LocationId = "SHOVEL".to_owned();
    let mut to_compute = vec![&shovel];
    let mut known_locations: HashMap<&LocationId, Coordinates> = HashMap::new();

    while let Some(location_id) = to_compute.pop() {
        if let Some(_) = known_locations.get(location_id) {
            continue;
        }

        let instructions = instructions_index.get(location_id).unwrap();
        for instruction in instructions {
            match instruction {
                LocationInstruction::EXACT {
                    location_id,
                    coordinates,
                } => {
                    known_locations.insert(location_id, *coordinates);
                }
                LocationInstruction::RELATIVE {
                    location_id,
                    relative_to_id,
                    relative_coordinates,
                } => {
                    if let Some(relative_to_location) = known_locations.get(relative_to_id) {
                        let new_location = relative_to_location.apply_relative(relative_coordinates);
                        known_locations.insert(location_id, new_location);
                    } else {
                        to_compute.push(location_id);
                        to_compute.push(relative_to_id);
                    }
                }
                LocationInstruction::BETWEEN {
                    location_id,
                    between_ids: (between_id_0, between_id_1),
                } => {
                    if let Some(location_a) = known_locations.get(between_id_0) &&
                        let Some(location_b) = known_locations.get(between_id_1) {
                        let new_location = Coordinates::midpoint(location_a, location_b);
                        known_locations.insert(location_id, new_location);
                    } else {
                        to_compute.push(location_id);
                        to_compute.push(between_id_0);
                        to_compute.push(between_id_1);
                    }
                }
            }
        };
    }

    *known_locations.get(&shovel).unwrap()
}

fn build_instructions_index(instructions: &[LocationInstruction]) -> HashMap<&LocationId, Vec<&LocationInstruction>> {
    let mut result = HashMap::new();
    instructions.iter()
        .for_each(|instruction| result
            .entry(get_location_id_from_instruction(instruction))
            .or_insert_with(Vec::new)
            .push(instruction));
    result
}

fn get_location_id_from_instruction(instruction: &LocationInstruction) -> &LocationId {
    match instruction {
        LocationInstruction::EXACT {
            location_id,
            coordinates: _
        } => location_id,
        LocationInstruction::RELATIVE {
            location_id,
            relative_to_id: _,
            relative_coordinates: _
        } => location_id,
        LocationInstruction::BETWEEN {
            location_id,
            between_ids: _,
        } => location_id,
    }
}


#[cfg(test)]
mod tests {
    use crate::days::day7::LocationInstruction::{BETWEEN, EXACT, RELATIVE};
    use super::*;

    #[test]
    fn test_parse_exact_location() {
        let input = "ALAMO is at 10606,-13707";
        let expected = LocationInstruction::EXACT {
            location_id: "ALAMO".to_owned(),
            coordinates: Coordinates(10606, -13707),
        };
        assert_eq!(parse_exact_instruction(&input), expected);
    }

    #[test]
    fn test_parse_relative_location() {
        let input = "AMARILLO is +17,-161 from TIPPERARY";
        let expected = LocationInstruction::RELATIVE {
            location_id: "AMARILLO".to_owned(),
            relative_to_id: "TIPPERARY".to_owned(),
            relative_coordinates: Coordinates(17, -161),
        };
        assert_eq!(parse_relative_instruction(&input), expected);
    }

    #[test]
    fn test_parse_between_location() {
        let input = "HOMER is between ROCK and HARDPLACE";
        let expected = LocationInstruction::BETWEEN {
            location_id: "HOMER".to_owned(),
            between_ids: ("ROCK".to_owned(), "HARDPLACE".to_owned()),
        };
        assert_eq!(parse_between_instruction(&input), expected)
    }

    #[test]
    fn part_one_test() {
        let input = vec![
            EXACT {
                location_id: "A".to_string(),
                coordinates: Coordinates(10606, 13707),
            },
            RELATIVE {
                location_id: "B".to_string(),
                relative_to_id: "A".to_string(),
                relative_coordinates: Coordinates(17, -161),
            },
            RELATIVE {
                location_id: "C".to_string(),
                relative_to_id: "D".to_string(),
                relative_coordinates: Coordinates(-91, 60),
            },
            EXACT {
                location_id: "E".to_string(),
                coordinates: Coordinates(10379, 13888),
            },
            RELATIVE {
                location_id: "G".to_string(),
                relative_to_id: "H".to_string(),
                relative_coordinates: Coordinates(0, 0),
            },
            BETWEEN {
                location_id: "SHOVEL".to_string(),
                between_ids: ("F".to_string(), "C".to_string()),
            },
            EXACT {
                location_id: "F".to_string(),
                coordinates: Coordinates(9960, 13817),
            },
            BETWEEN {
                location_id: "D".to_string(),
                between_ids: ("E".to_string(), "B".to_string()),
            }
        ];
        assert_eq!(part_one(&input), Coordinates(10185,13797))
    }
}