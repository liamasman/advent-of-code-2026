use crate::domain::day_result::DayResult;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::fmt::{Display, Formatter};
use std::ops;
use std::sync::LazyLock;
use num::rational::Ratio;
use num::{One, Signed, Zero};

pub fn run(input: &[String]) -> DayResult {
    let instructions = parse_instructions(input);
    let (mut matrix, location_to_column) = build_location_matrix(&instructions);
    reduce_matrix(&mut matrix, &location_to_column);

    let part_one_result = part_one(&mut matrix, &location_to_column);
    let part_two_result = part_two(&mut matrix, &location_to_column);
    DayResult {
        part1: part_one_result.to_string(),
        part2: part_two_result.to_string(),
    }
}

fn build_location_matrix(instructions: &Vec<LocationInstruction>) -> (Vec<Vec<Ratio<isize>>>, HashMap<&LocationId, usize>) {
    let mut locations: HashSet<&LocationId> = HashSet::new();

    for instruction in instructions {
        match instruction {
            LocationInstruction::Exact { location_id, .. } => {
                locations.insert(location_id);
            }
            LocationInstruction::Relative { location_id, relative_to_id, .. } => {
                locations.insert(location_id);
                locations.insert(relative_to_id);
            }
            LocationInstruction::Between { location_id, between_ids } => {
                locations.insert(location_id);
                locations.insert(&(*between_ids).0);
                locations.insert(&(*between_ids).1);
            }
        }
    }

    let mut location_to_column: HashMap<&LocationId, usize> = HashMap::new();
    locations.iter().enumerate()
        .for_each(|(i, &location_id)| {
            location_to_column.insert(location_id, i);
        });

    let num_cols = locations.len() + 2;
    let x_col = num_cols - 2;
    let y_col = num_cols - 1;
    let zero = Ratio::zero();
    let one = Ratio::one();
    let negative_one = Ratio::from_integer(-1);
    let two = Ratio::from_integer(2);
    let mut matrix = Vec::with_capacity(instructions.len());
    for instruction in instructions {
        let row = match instruction {
            LocationInstruction::Exact { location_id, coordinates } => {
                let mut row = vec![zero; num_cols];
                row[location_to_column[location_id]] = one;
                row[x_col] = coordinates.0;
                row[y_col] = coordinates.1;
                row
            }
            LocationInstruction::Relative { location_id, relative_to_id, relative_coordinates } => {
                let mut row = vec![zero; num_cols];
                row[location_to_column[location_id]] = one;
                row[location_to_column[relative_to_id]] = negative_one;
                row[x_col] = relative_coordinates.0;
                row[y_col] = relative_coordinates.1;
                row
            }
            LocationInstruction::Between { location_id, between_ids } => {
                let mut row = vec![zero; num_cols];
                row[location_to_column[location_id]] = two;
                row[location_to_column[&(*between_ids).0]] = negative_one;
                row[location_to_column[&(*between_ids).1]] = negative_one;
                row
            }
        };
        matrix.push(row);
    }

    (matrix, location_to_column)
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct LocationId(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Coordinates(Ratio<isize>, Ratio<isize>);

impl Coordinates {
    fn new<Num: Into<Ratio<isize>>>(a: Num, b: Num) -> Coordinates {
        Coordinates(a.into(), b.into())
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

fn part_one(matrix: &mut [Vec<Ratio<isize>>], location_to_column: &HashMap<&LocationId, usize>) -> Coordinates {
    solve(matrix, location_to_column, &LocationId("SHOVEL".to_string())).unwrap()
}

fn part_two(matrix: &mut [Vec<Ratio<isize>>], location_to_column: &HashMap<&LocationId, usize>) -> Coordinates {
    solve(matrix, location_to_column, &LocationId("X".to_string())).unwrap()
}

fn reduce_matrix(matrix: &mut [Vec<Ratio<isize>>], location_to_column: &HashMap<&LocationId, usize>) {
    let num_vars = location_to_column.len();
    let rows = matrix.len();
    let mut pivot_row = 0;
    let mut pivot_col_to_row: Vec<Option<usize>> = vec![None; num_vars];

    for col in 0..num_vars {
        if pivot_row >= rows {
            break;
        }
        // Find best non-zero pivo in col
        let Some(best_r) = (pivot_row..rows)
            .max_by(|&r1, &r2| matrix[r1][col].abs().cmp(&matrix[r2][col].abs()))
        else {
            continue;
        };

        if matrix[best_r][col].is_zero() {
            continue;
        }

        matrix.swap(pivot_row, best_r);
        let pivot_val = matrix[pivot_row][col];
        for entry in &mut matrix[pivot_row][col..=(num_vars + 1)] {
            *entry /= pivot_val;
        }

        for r in 0..rows {
            if r != pivot_row {
                let factor = matrix[r][col];
                if !factor.is_zero() {
                    for c in col..=(num_vars + 1) {
                        let sub = factor * matrix[pivot_row][c];
                        matrix[r][c] -= sub;
                    }
                }
            }
        }

        pivot_col_to_row[col] = Some(pivot_row);
        pivot_row += 1;
    }

    // Check for inconsistent rows: [0, 0, ..., 0 | non_zero]
    for row in matrix.iter() {
        let all_zero = row[..num_vars].iter().all(|&v| v.is_zero());
        let non_zero = row[num_vars..row.len()].iter().any(|&v| !v.is_zero());
        if all_zero && non_zero {
            panic!("Inconsistent Rows");
        }
    }
}

fn solve(matrix: &[Vec<Ratio<isize>>], location_to_column: &HashMap<&LocationId, usize>, target_location: &LocationId) -> Option<Coordinates> {
    let target_col = *location_to_column.get(target_location).unwrap();
    let Some(target_pivot_row) = (0..matrix.len())
        .max_by(|&r1, &r2| matrix[r1][target_col].abs().cmp(&matrix[r2][target_col].abs())) else {
        return None;
    };

    let num_vars = location_to_column.len();
    // Check if target_col has a pivot and no non-zero entries in other columns of that row
    let has_free_vars = (0..num_vars)
        .filter(|&c| c != target_col)
        .any(|c| !matrix[target_pivot_row][c].is_zero());

    if has_free_vars {
        None
    } else {
        let x = matrix[target_pivot_row][num_vars];
        let y = matrix[target_pivot_row][num_vars + 1];
        Some(Coordinates(x, y))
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
        let (mut matrix, directory) = build_location_matrix(&input);
        assert_eq!(part_one(&mut matrix, &directory), Coordinates::new(10185, 13797))
    }
}
