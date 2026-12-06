use std::collections::{HashMap};
use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    let grid = build_grid(input);

    DayResult {
        part1: part_one(&grid),
        part2: String::new(),
    }
}

fn part_one(grid: &Grid) -> String {
    let middle = grid.get_edge_length() / 2;
    grid.get_light_at_index(&middle, &middle).unwrap().to_string()
}

fn build_grid(input: &[String]) -> Grid {
    let mut lights: HashMap<u32, Light> = HashMap::new();
    for line in input {
        let (id, connections) = parse_connection(line);

        lights.entry(id).or_insert_with(|| Light::new(id))
            .add_connections(&connections);

        for connection in connections {
            lights.entry(connection).or_insert_with(|| Light::new(connection))
                .add_connection(id);
        }
    }

    let edge_length = usize::isqrt(lights.len());
    let mut grid = Grid::new(edge_length);

    let (start_corner_id, start_corner_light) = lights.iter()
        .find(|(_candidate_id, candidate_light)| candidate_light.connections.len() == 2)
        .unwrap();

    grid.set_light(0, 0, *start_corner_id);

    // Build first row
    let mut previous_node = start_corner_light;
    let mut current_node = start_corner_light;
    for i in 1..edge_length {
        let next_node = current_node.connections.iter()
            .find(|&candidate_id| {
                let Some(candidate_node) = lights.get(candidate_id) else {
                    panic!("Could not find Light description for {candidate_id}");
                };
                candidate_node.num_connections() < 4 && *candidate_id != current_node.id && *candidate_id != previous_node.id
            })
            .and_then(|candidate_id| lights.get(candidate_id))
            .unwrap();
        grid.set_light(0, i, next_node.id);
        previous_node = current_node;
        current_node = next_node;
    }

    // Build first column, starting with finding Light not in first row
    let mut current_node = start_corner_light.connections.iter()
        .find(|&candidate_id| {
            let Some(candidate_node) = lights.get(candidate_id) else {
                panic!("Could not find Light description for {candidate_id}");
            };
            candidate_node.id != *grid.get_light_at_index(&0, &1).unwrap()
        })
        .and_then(|candidate_id| lights.get(candidate_id))
        .unwrap();
    grid.set_light(1, 0, current_node.id);

    let mut previous_node = start_corner_light;
    for i in 2..edge_length {
        let next_node = current_node.connections.iter()
            .find(|&candidate_id| {
                let Some(candidate_node) = lights.get(candidate_id) else {
                    panic!("Could not find Light description for {candidate_id}");
                };
                candidate_node.num_connections() < 4 && *candidate_id != current_node.id && *candidate_id != previous_node.id
            })
            .and_then(|candidate_id| lights.get(candidate_id))
            .unwrap();
        grid.set_light(i, 0, next_node.id);
        previous_node = current_node;
        current_node = next_node;
    }

    // Fill in remaining grid
    for row_index in 1..edge_length {
        for column_index in 1..edge_length {
            let above_light = grid.get_light_at_index(&(row_index - 1), &column_index)
                .and_then(|light_id| lights.get(light_id))
                .unwrap();
            let left_light = grid.get_light_at_index(&row_index, &(column_index - 1))
                .and_then(|light_id| lights.get(light_id))
                .unwrap();
            let diagonal_light = grid.get_light_at_index(&(row_index - 1), &(column_index - 1))
                .and_then(|light_id| lights.get(light_id))
                .unwrap();

            let common_light = above_light.connections.iter()
                .filter(|&candidate_id| *candidate_id != diagonal_light.id)
                .find(|&candidate_id| left_light.connections.contains(candidate_id))
                .unwrap();
            grid.set_light(row_index, column_index, *common_light);
        }
    }

    grid
}

fn parse_connection(input: &str) -> (u32, Vec<u32>) {
    let (left, right) = input
        .split_once('-')
        .unwrap_or_else(|| panic!("Invalid connection format: '{input}'"));

    let connections = right
        .split(',')
        .map(str::parse)
        .map(Result::unwrap)
        .collect();

    (left.parse().unwrap(), connections)
}

struct Light {
    id: u32,
    connections: Vec<u32>
}

impl Light {
    fn new(id: u32) -> Self {
        Self {
            id,
            connections: Vec::new()
        }
    }

    fn num_connections(&self) -> usize {
        self.connections.len()
    }

    fn add_connections(&mut self, connections: &[u32]) {
        self.connections.extend_from_slice(connections);
    }

    fn add_connection(&mut self, connection: u32) {
        self.connections.push(connection)
    }
}

#[derive(Debug, PartialEq)]
struct Grid {
    lights: Vec<Vec<u32>>,
    light_index: HashMap<u32, (usize, usize)>
}

impl Grid {
    fn new(edge_length: usize) -> Self {
        Self {
            lights: vec![vec![0; edge_length]; edge_length],
            light_index: HashMap::new()
        }
    }

    fn set_light(&mut self, row: usize, column: usize, light: u32) {
        self.lights[row][column] = light;
        self.light_index.insert(light, (row, column));
    }

    fn get_light_by_id(&self, id: &u32) -> Option<&u32> {
        self.light_index
            .get(id)
            .and_then(|(row, column)|
                self.get_light_at_index(row, column))
    }

    fn get_light_at_index(&self, row: &usize, column: &usize) -> Option<&u32> {
        self.lights
            .get(*row)
            .and_then(|grid_row| grid_row.get(*column))
    }

    fn get_edge_length(&self) -> usize {
        self.lights.len()
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_case_part_one() {
        let input = create_grid(&vec![
            vec![4, 9, 2],
            vec![1, 6, 5],
            vec![3, 8, 7],
        ]);
        assert_eq!(part_one(&input), "6")
    }

    #[test]
    fn parse_connection_test() {
        assert_eq!(parse_connection("7-8"),
                   (7, vec![8])
        );
        assert_eq!(parse_connection("6-9,8"),
                   (
                       6,
                       vec![9, 8]
                   )
        );
    }

    // #[test]
    // fn build_grid_test() {
    //     let input = &vec![
    //         String::from("7-8"),
    //         String::from("6-9,8"),
    //         String::from("1-4,6"),
    //         String::from("5-7,6,2"),
    //         String::from("9-2,4"),
    //         String::from("3-1"),
    //         String::from("8-3"),
    //     ];
    //     let grid = build_grid(input);
    //     let expected = create_grid(&vec![
    //         vec![4, 9, 2],
    //         vec![1, 6, 5],
    //         vec![3, 8, 7],
    //     ]);
    //     assert_eq!(grid, expected);
    // }

    fn create_grid(lines: &Vec<Vec<u32>>) -> Grid {
        let mut grid = Grid::new(lines.len());
        for (row_index, row) in lines.iter().enumerate() {
            for (column_index, cell) in row.iter().enumerate() {
                grid.set_light(row_index, column_index, *cell);
            }
        }
        grid
    }
}