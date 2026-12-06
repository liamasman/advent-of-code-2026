use std::collections::{HashMap, VecDeque};
use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    DayResult {
        part1: part_one(input),
        part2: String::new(),
    }
}

fn part_one(input: &[String]) -> String {
    let grid = build_grid(input);

    let corner_lights: Vec<&Light> = grid
        .iter()
        .filter(|light| light.num_connections() == 2)
        .collect();

    let distance_to_corners = calculate_distances_from_nodes(&grid, &corner_lights);

    for (id, distances) in distance_to_corners {
        if let Some(&first) = distances.first() &&
            distances.iter().all(|&d| d == first)
        {
            return id
        }
    }

    panic!("Could not find an id that was in the centre")
}

fn calculate_distances_from_nodes(
    grid: &Grid,
    start_nodes: &Vec<&Light>
) -> HashMap<String, Vec<u32>> {
    let mut result: HashMap<String, Vec<u32>> = HashMap::new();

    for node in start_nodes {
        let distances = calculate_distances_from_node(grid, node);
        for (id, distance) in distances {
            result.entry(id).or_default().push(distance);
        }
    }

    result
}

fn calculate_distances_from_node(grid: &Grid, start_node: &Light) -> HashMap<String, u32> {
    let mut to_visit = VecDeque::from([(start_node.id.as_str(), 0_u32)]);
    let mut distances: HashMap<String, u32> = HashMap::new();

    while let Some((current_id, current_distance)) = to_visit.pop_front() {
        if distances.contains_key(current_id) {
            continue;
        }

        distances.insert(current_id.to_owned(), current_distance);

        let Some(node) = grid.get_light(current_id) else {
            continue;
        };

        for neighbour_id in &node.connections {
            if !distances.contains_key(neighbour_id.as_str()) {
                to_visit.push_back((neighbour_id.as_str(), current_distance + 1));
            }
        }
    }

    distances
}

fn build_grid(input: &[String]) -> Grid {

    let mut grid = Grid::new();

    for line in input {
        let (id, connections) = parse_connection(line);
        grid.add_connections(&id, &connections);
    }

    grid
}

fn parse_connection(input: &str) -> (String, Vec<String>) {
    let (left, right) = input
        .split_once('-')
        .unwrap_or_else(|| panic!("Invalid connection format: '{input}'"));

    let connections = right.split(',').map(str::to_owned).collect();
    (left.to_owned(), connections)
}

struct Light {
    id: String,
    connections: Vec<String>
}

impl Light {
    fn num_connections(&self) -> usize {
        self.connections.len()
    }
}

struct Grid {
    lights: HashMap<String, Light>
}

impl Grid {
    fn new() -> Self {
        Self {
            lights: HashMap::new(),
        }
    }

    fn add_connections(&mut self, id: &str, connections: &[String]) {
        for connection in connections {
             self.lights
                .entry(connection.clone())
                .or_insert_with(|| Light {
                    id: connection.clone(),
                    connections: Vec::new()
                })
                 .connections
                 .push(id.to_owned());
        }

        let light = self.lights
            .entry(id.to_owned())
            .or_insert_with(|| Light {
            id: id.to_owned(),
            connections: Vec::new()
        });
        light.connections.extend(connections.iter().cloned());
    }

    fn get_light(&self, id: &str) -> Option<&Light> {
        self.lights.get(id)
    }

    fn iter(&self) -> GridIntoIterator<'_> {
        self.into_iter()
    }
}

impl<'a> IntoIterator for &'a Grid {
    type Item = &'a Light;
    type IntoIter = GridIntoIterator<'a>;

    fn into_iter(self) -> Self::IntoIter {
        GridIntoIterator {
            grid_iterator: self.lights.values(),
        }
    }
}

struct GridIntoIterator<'a> {
    grid_iterator: std::collections::hash_map::Values<'a, String, Light>
}

impl<'a> Iterator for GridIntoIterator<'a> {
    type Item = &'a Light;

    fn next(&mut self) -> Option<Self::Item> {
        self.grid_iterator.next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_case_part_one() {
        let input = &vec![
            String::from("7-8"),
            String::from("6-9,8"),
            String::from("1-4,6"),
            String::from("5-7,6,2"),
            String::from("9-2,4"),
            String::from("3-1"),
            String::from("8-3"),
        ];
        assert_eq!(part_one(&input), "6")
    }

    #[test]
    fn parse_connection_test() {
        assert_eq!(parse_connection("7-8"),
                   (String::from("7"), vec![String::from("8")])
        );
        assert_eq!(parse_connection("6-9,8"),
                   (
                       String::from("6"),
                       vec![String::from("9"), String::from("8")]
                   )
        );
    }
}