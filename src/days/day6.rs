use std::collections::{HashMap};
use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    DayResult {
        part1: part_one(input),
        part2: String::new(),
    }
}

fn part_one(input: &[String]) -> String {
    let grid = build_grid(input);

    let corner_lights: Vec<&Light> = grid.iter()
        .filter(|light| light.num_connections() == 2)
        .collect();

    let distance_to_corners = calculate_distances_from_nodes(&grid, &corner_lights);

    for (id, distances) in distance_to_corners {
        if distances.iter().all(|d| *d == distances[0]) {
            return id
        }
    }

    panic!("Could not find an id that was in the centre")
}

fn calculate_distances_from_nodes(grid: &Grid, start_nodes: &Vec<&Light>) -> HashMap<String, Vec<i32>> {
    let mut result = HashMap::new();

    for node in start_nodes {
        let distances = calculate_distances_from_node(grid, node);
        for (id, distance) in distances {
            result.entry(id)
                .or_insert_with(|| Vec::new())
                .push(distance);
        }
    }

    result
}

fn calculate_distances_from_node(grid: &Grid, start_node: &Light) -> HashMap<String, i32> {
    let mut to_visit = vec!((start_node.id.to_owned(), 0));
    let mut distances = HashMap::new();

    while let Some((next_node_id, next_distance)) = to_visit.pop() {
        if let Some(current_distance) = distances.get(&next_node_id) && *current_distance <= next_distance {
            continue;
        }

        distances.insert(next_node_id.to_owned(), next_distance);
        let next_node = grid.get_light(&next_node_id).unwrap();
        next_node.connections.iter()
            .for_each(|node|  {
                to_visit.push((node.to_owned(), next_distance + 1));
            });
    }

    distances
}

fn build_grid(input: &[String]) -> Grid {

    let mut grid = Grid {
        lights: HashMap::new()
    };

    input.iter()
        .map(|line: &String| parse_connection(line))
        .for_each(|(id, connections)|
            grid.add_connections(&id, &connections));

    grid
}

fn parse_connection(input: &str) -> (String, Vec<String>) {
    input.split_once('-')
        .map(|(left, right)| (
            String::from(left),
            right.split(',').map(String::from).collect()))
        .unwrap()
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
    fn add_connections(&mut self, id: &str, connections: &[String]) {
        for connection in connections {
             self.lights
                .entry(connection.to_owned())
                .or_insert_with(|| Light {
                    id: connection.to_owned(),
                    connections: Vec::new()
                })
                 .connections.push(id.to_owned());
        }

        let light = self.lights
            .entry(id.to_owned())
            .or_insert_with(|| Light {
            id: id.to_owned(),
            connections: Vec::new()
        });
        light.connections.extend(connections.iter().cloned());
    }
}

impl Grid {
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
            grid_iterator: self.lights.values().into_iter(),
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
        assert_eq!(part_one(&vec!(
            String::from("7-8"),
            String::from("6-9,8"),
            String::from("1-4,6"),
            String::from("5-7,6,2"),
            String::from("9-2,4"),
            String::from("3-1"),
            String::from("8-3"),
        )), "6")
    }

    #[test]
    fn parse_connection_test() {
        assert_eq!(parse_connection("7-8"), (String::from("7"), vec!(String::from("8"))));
        assert_eq!(parse_connection("6-9,8"), (String::from("6"), vec!(String::from("9"), String::from("8"))));
    }
}