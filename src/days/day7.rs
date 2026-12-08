use crate::domain::day_result::DayResult;
use regex::Regex;
use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::ops;
use std::sync::LazyLock;
use num::rational::Ratio;

pub fn run(input: &[String]) -> DayResult {
    let instructions = parse_instructions(input);
    let part_one_result = part_one(&instructions);
    DayResult {
        part1: part_one_result.to_string(),
        part2: "".to_owned(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct LocationId(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Coordinates(Ratio<isize>, Ratio<isize>);

impl Coordinates {
    fn new<Num: Into<Ratio<isize>>>(a: Num, b: Num) -> Coordinates {
        Coordinates(a.into(), b.into())
    }

    fn midpoint(a: Coordinates, b: Coordinates) -> Coordinates {
        Coordinates((a.0 + b.0) / 2, (a.1 + b.1) / 2)
    }

    fn apply_relative(&self, relative_coordinates: Coordinates) -> Coordinates {
        Coordinates(
            self.0 + relative_coordinates.0,
            self.1 + relative_coordinates.1,
        )
    }
}

impl Display for Coordinates {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

impl ops::Add<Coordinates> for Coordinates {
    type Output = Self;

    fn add (self, rhs: Coordinates) -> Self::Output {
        Coordinates(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl<Num> ops::Div<Num> for Coordinates
where
    Num: Into<Ratio<isize>>
{
    type Output = Self;

    fn div(self, rhs: Num) -> Self::Output {
        let divisor: Ratio<isize> = rhs.into();
        Coordinates(self.0 / divisor, self.1 / divisor)
    }
}

impl<Num> ops::Mul<Num> for Coordinates
where
    Num: Into<Ratio<isize>>
{
    type Output = Self;

    fn mul(self, rhs: Num) -> Self::Output {
        let multiplicand: Ratio<isize>= rhs.into();
        Coordinates(self.0 * multiplicand, self.1 * multiplicand)
    }
}

#[derive(PartialEq, Debug, Clone)]
enum LocationInstruction {
    Exact {
        location_id: LocationId,
        coordinates: Coordinates,
    },
    Relative {
        location_id: LocationId,
        relative_to_id: LocationId,
        relative_coordinates: Coordinates,
    },
    Between {
        location_id: LocationId,
        between_ids: (LocationId, LocationId),
    },
}

fn parse_instructions(input: &[String]) -> Vec<LocationInstruction> {
    input.iter().filter_map(|l| parse_instruction(l)).collect()
}

fn parse_instruction(instruction: &str) -> Option<LocationInstruction> {
    match instruction {
        l if l.contains("is at") => Some(parse_exact_instruction(l)),
        l if l.contains("from") => Some(parse_relative_instruction(l)),
        l if l.contains("is between") => Some(parse_between_instruction(l)),
        _ => None,
    }
}

fn parse_exact_instruction(instruction: &str) -> LocationInstruction {
    static EXACT_INSTRUCTION_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([A-Z]+) is at (-?\d+),(-?\d+)").unwrap());

    let captures = EXACT_INSTRUCTION_RE.captures(instruction).unwrap();
    let location_id = LocationId(captures.get(1).unwrap().as_str().to_owned());
    let x = captures.get(2).unwrap().as_str().parse::<isize>().unwrap();
    let y = captures.get(3).unwrap().as_str().parse::<isize>().unwrap();
    let coordinates = Coordinates::new(x, y);
    LocationInstruction::Exact {
        location_id,
        coordinates,
    }
}

fn parse_relative_instruction(instruction: &str) -> LocationInstruction {
    static RELATIVE_INSTRUCTION_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([A-Z]+) is \+?(-?\d+),\+?(-?\d+) from ([A-Z]+)").unwrap());

    let captures = RELATIVE_INSTRUCTION_RE.captures(instruction).unwrap();
    let location_id = LocationId(captures.get(1).unwrap().as_str().to_owned());
    let d_x = captures.get(2).unwrap().as_str().parse::<isize>().unwrap();
    let d_y = captures.get(3).unwrap().as_str().parse::<isize>().unwrap();
    let relative_coordinates = Coordinates::new(d_x, d_y);
    let relative_to_id = LocationId(captures.get(4).unwrap().as_str().to_owned());
    LocationInstruction::Relative {
        location_id,
        relative_to_id,
        relative_coordinates,
    }
}

fn parse_between_instruction(instruction: &str) -> LocationInstruction {
    static BETWEEN_INSTRUCTION_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap());

    let captures = BETWEEN_INSTRUCTION_RE.captures(instruction).unwrap();
    let location_id = LocationId(captures.get(1).unwrap().as_str().to_owned());
    let id_a = LocationId(captures.get(2).unwrap().as_str().to_owned());
    let id_b = LocationId(captures.get(3).unwrap().as_str().to_owned());
    let between_ids = (id_a, id_b);

    LocationInstruction::Between {
        location_id,
        between_ids,
    }
}

fn part_one(instructions: &[LocationInstruction]) -> Coordinates {
    let instructions_index: HashMap<&LocationId, Vec<&LocationInstruction>> =
        build_instructions_index(instructions);

    let shovel = LocationId("SHOVEL".to_owned());
    let mut to_compute = vec![&shovel];
    let mut known_locations: HashMap<&LocationId, Coordinates> = HashMap::new();

    while let Some(location_id) = to_compute.pop() {
        if known_locations.contains_key(location_id) {
            continue;
        }

        let instructions = instructions_index.get(location_id).unwrap();
        for instruction in instructions {
            match instruction {
                LocationInstruction::Exact {
                    location_id,
                    coordinates,
                } => {
                    known_locations.insert(location_id, *coordinates);
                }
                LocationInstruction::Relative {
                    location_id,
                    relative_to_id,
                    relative_coordinates,
                } => {
                    if let Some(relative_to_location) = known_locations.get(relative_to_id) {
                        let new_location =
                            relative_to_location.apply_relative(*relative_coordinates);
                        known_locations.insert(location_id, new_location);
                    } else {
                        to_compute.push(location_id);
                        to_compute.push(relative_to_id);
                    }
                }
                LocationInstruction::Between {
                    location_id,
                    between_ids: (between_id_0, between_id_1),
                } => {
                    if let Some(location_a) = known_locations.get(between_id_0)
                        && let Some(location_b) = known_locations.get(between_id_1)
                    {
                        let new_location = Coordinates::midpoint(*location_a, *location_b);
                        known_locations.insert(location_id, new_location);
                    } else {
                        to_compute.push(location_id);
                        to_compute.push(between_id_0);
                        to_compute.push(between_id_1);
                    }
                }
            }
        }
    }

    *known_locations.get(&shovel).unwrap()
}

fn build_instructions_index(
    instructions: &[LocationInstruction],
) -> HashMap<&LocationId, Vec<&LocationInstruction>> {
    let mut result = HashMap::new();
    for instruction in instructions.iter() {
        result
            .entry(get_location_id_from_instruction(instruction))
            .or_insert_with(Vec::new)
            .push(instruction)
    }
    result
}

fn get_location_id_from_instruction(instruction: &LocationInstruction) -> &LocationId {
    match instruction {
        LocationInstruction::Exact {
            location_id,
            coordinates: _,
        } => location_id,
        LocationInstruction::Relative {
            location_id,
            relative_to_id: _,
            relative_coordinates: _,
        } => location_id,
        LocationInstruction::Between {
            location_id,
            between_ids: _,
        } => location_id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::days::day7::LocationInstruction::{Between, Exact, Relative};

    #[test]
    fn test_parse_exact_location() {
        let input = "ALAMO is at 10606,-13707";
        let expected = LocationInstruction::Exact {
            location_id: LocationId("ALAMO".to_owned()),
            coordinates: Coordinates::new(10606, -13707),
        };
        assert_eq!(parse_exact_instruction(&input), expected);
    }

    #[test]
    fn test_parse_relative_location() {
        let input = "AMARILLO is +17,-161 from TIPPERARY";
        let expected = LocationInstruction::Relative {
            location_id: LocationId("AMARILLO".to_owned()),
            relative_to_id: LocationId("TIPPERARY".to_owned()),
            relative_coordinates: Coordinates::new(17, -161),
        };
        assert_eq!(parse_relative_instruction(&input), expected);
    }

    #[test]
    fn test_parse_between_location() {
        let input = "HOMER is between ROCK and HARDPLACE";
        let expected = LocationInstruction::Between {
            location_id: LocationId("HOMER".to_owned()),
            between_ids: (
                LocationId("ROCK".to_owned()),
                LocationId("HARDPLACE".to_owned()),
            ),
        };
        assert_eq!(parse_between_instruction(&input), expected)
    }

    #[test]
    fn part_one_test() {
        let input = vec![
            Exact {
                location_id: LocationId("A".to_string()),
                coordinates: Coordinates::new(10606, 13707),
            },
            Relative {
                location_id: LocationId("B".to_string()),
                relative_to_id: LocationId("A".to_string()),
                relative_coordinates: Coordinates::new(17, -161),
            },
            Relative {
                location_id: LocationId("C".to_string()),
                relative_to_id: LocationId("D".to_string()),
                relative_coordinates: Coordinates::new(-91, 60),
            },
            Exact {
                location_id: LocationId("E".to_string()),
                coordinates: Coordinates::new(10379, 13888),
            },
            Relative {
                location_id: LocationId("G".to_string()),
                relative_to_id: LocationId("H".to_string()),
                relative_coordinates: Coordinates::new(0, 0),
            },
            Between {
                location_id: LocationId("SHOVEL".to_string()),
                between_ids: (LocationId("F".to_string()), LocationId("C".to_string())),
            },
            Exact {
                location_id: LocationId("F".to_string()),
                coordinates: Coordinates::new(9960, 13817),
            },
            Between {
                location_id: LocationId("D".to_string()),
                between_ids: (LocationId("E".to_string()), LocationId("B".to_string())),
            },
        ];
        assert_eq!(part_one(&input), Coordinates::new(10185, 13797))
    }
}
