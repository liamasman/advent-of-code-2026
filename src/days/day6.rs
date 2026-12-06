use std::collections::{HashMap};
use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    let grid = build_grid(input);

    let part_one_result = part_one(&grid);
    let (part_two_result_row, part_two_result_col) = part_two(&grid);

    DayResult {
        part1: part_one_result.to_string(),
        part2: format!("{part_two_result_row},{part_two_result_col}"),
    }
}

fn part_one(grid: &Grid) -> u32 {
    let middle = grid.get_edge_length() / 2;
    *grid.get_light_at_index(&middle, &middle).unwrap()
}

fn part_two(grid: &Grid) -> (isize, isize) {
    // Grid points
    let (p1_row, p1_col) = grid.get_coordinates_of_light(&1).unwrap();
    let (p2_row, p2_col) = grid.get_coordinates_of_light(&2).unwrap();
    let (p3_row, p3_col) = grid.get_coordinates_of_light(&3).unwrap();

    // Given points
    let (q1_row, q1_col) = (47isize, 30isize);
    let (q2_row, q2_col) = (29isize, 59isize);
    let (q3_row, q3_col) = (56isize, 35isize);

    // Edge vectors
    let (u1_row, u1_col) = (*p2_row as isize - *p1_row as isize, *p2_col as isize - *p1_col as isize);
    let (u2_row, u2_col) = (*p3_row as isize - *p1_row as isize, *p3_col as isize - *p1_col as isize);
    let (v1_row, v1_col) = (q2_row - q1_row, q2_col - q1_col);
    let (v2_row, v2_col) = (q3_row - q1_row, q3_col - q1_col);

    const D4_MATRICES: [((isize, isize), (isize, isize)); 8] = [
        ((1, 0), (0, 1)),   // Identity
        ((0, -1), (1, 0)),  // 90 CCW
        ((-1, 0), (0, -1)), // 180
        ((0, 1), (-1, 0)),  // 270 CCW
        ((-1, 0), (0, 1)),  // Flip row
        ((1, 0), (0, -1)),  // Flip col
        ((0, 1), (1, 0)),   // Main diagonal
        ((0, -1), (-1, 0)), // Anti-diagonal
    ];

    let u1 = (u1_row, u1_col);
    let u2 = (u2_row, u2_col);
    let v1 = (v1_row, v1_col);
    let v2 = (v2_row, v2_col);

    let matrix_transform = D4_MATRICES
        .into_iter()
        .find(|&m| matrix_apply(m, u1) == v1 && matrix_apply(m, u2) == v2)
        .unwrap_or_else(|| panic!("No D4 transform maps (({u1_row}, {u1_col}), ({u2_row}, {u2_col})) -> (({v1_row}, {v1_col}), ({v2_row}, {v2_col})); check point ordering or grid wrapping"));

    // recover the translation
    let translation = vector_subtract((q1_row, q1_col), matrix_apply(matrix_transform, (*p1_row as isize, *p1_col as isize)));

    let (p2026_row, p2026_col) = grid.get_coordinates_of_light(&2026).unwrap();
    vector_add(translation, matrix_apply(matrix_transform, (*p2026_row as isize, *p2026_col as isize)))
}

fn vector_subtract(a: (isize, isize), b: (isize, isize)) -> (isize, isize) {
    (a.0 - b.0, a.1 - b.1)
}

fn vector_add(a: (isize, isize), b: (isize, isize)) -> (isize, isize) {
    (a.0 + b.0, a.1 + b.1)
}

fn matrix_apply(matrix: ((isize, isize), (isize, isize)), vector: (isize, isize)) -> (isize, isize) {
    (
        matrix.0.0 * vector.0 + matrix.0.1 * vector.1,
        matrix.1.0 * vector.0 + matrix.1.1 * vector.1
    )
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

    fn get_light_at_index(&self, row: &usize, column: &usize) -> Option<&u32> {
        self.lights
            .get(*row)
            .and_then(|grid_row| grid_row.get(*column))
    }

    fn get_coordinates_of_light(&self, id: &u32) -> Option<&(usize, usize)> {
        self.light_index.get(id)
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
        assert_eq!(part_one(&input), 6)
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