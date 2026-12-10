use std::collections::{HashMap, HashSet};
use crate::days::day10::CellType::{Shelter};
use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    let maps = parse_maps(input);

    DayResult {
        part1: part_one(&maps).to_string(),
        part2: "".to_owned(),
    }
}

fn part_one(maps: &Vec<Map>) -> u64 {
    maps.iter()
        .map(solve_map)
        .fold(1, |acc, x| acc * x)
}

fn parse_maps(input: &[String]) -> Vec<Map> {
    let mut maps: Vec<Map> = Vec::new();
    let mut current_map = Vec::new();
    for line in input {
        if line.trim().is_empty() {
            maps.push(Map::from(current_map));
            current_map = Vec::new();
        } else {
            current_map.push(parse_line(line));
        }
    }
    if !current_map.is_empty() {
        maps.push(Map::from(current_map));
    }
    maps
}

fn parse_line(input: &String) -> Vec<CellType> {
    input.chars()
        .map(CellType::from_char)
        .collect()
}

fn solve_map(map: &Map) -> u64 {
    let robots = map.get_robots();
    let robot_to_shelter: HashMap<Coordinate, Coordinate> = robots.iter()
        .map(|&robot| (robot, find_shelter(map, robot)))
        .collect();

    robot_to_shelter.iter()
        .map(|(&robot, &shelter)| find_shortest_distance(map, robot, shelter))
        .sum()
}

fn find_shelter(map: &Map, start_coordinate: Coordinate) -> Coordinate {
    // Simple search
    let mut visited = HashSet::<Coordinate>::new();
    let mut open_set = vec![start_coordinate];

    while let Some(candidate) = open_set.pop() {
        if map.cell_at(candidate) == Some(Shelter) {
            return candidate;
        }

        for neighbour in map.neighbours(candidate) {
            if let Some(cell_type) = map.cell_at(neighbour)
                && cell_type != CellType::Crystal
                && !visited.contains(&neighbour) {
                open_set.push(neighbour);
            }
        }
        visited.insert(candidate);
    }

    panic!("Could not find shelter");
}

fn find_shortest_distance(map: &Map, start: Coordinate, target: Coordinate) -> u64 {
    // A* Search

    // f(n) = g(n) + h(n)

    let h = |coord| taxicab_distance(coord, target);
    let mut open_set: HashSet<Coordinate> = HashSet::new();
    let mut g_score: HashMap<Coordinate, u64> = HashMap::new();

    open_set.insert(start);
    g_score.insert(start, 0);

    let mut f_score: HashMap<Coordinate, u64> = HashMap::new();
    f_score.insert(start, h(start));

    while !(&open_set).is_empty() {
        let current = *open_set.iter().min_by(|a, b| f_score[a].cmp(&f_score[b])).unwrap();
        if current == target {
            return f_score[&current];
        }

        open_set.remove(&current);

        for neighbour in map.neighbours(current) {
            if map.cell_at(neighbour) == Some(CellType::Crystal) {
                continue;
            }
            let tentative_g_score = g_score[&current] + 1;
            let should_update = match g_score.get(&neighbour) {
                Some(current_g_score) => tentative_g_score < *current_g_score,
                None => true,
            };

            if should_update {
                g_score.insert(neighbour, tentative_g_score);
                f_score.insert(neighbour, tentative_g_score + h(neighbour));
                open_set.insert(neighbour);
            }
        }
    }

    panic!("Failed to find target");
}

fn taxicab_distance(start: Coordinate, end: Coordinate) -> u64 {
    start.row.abs_diff(end.row) as u64 + start.col.abs_diff(end.col) as u64
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum CellType {
    Path,
    Crystal,
    Robot,
    Shelter
}

impl CellType {
    fn from_char(c: char) -> CellType {
        match c {
            '.' => CellType::Path,
            '#' => CellType::Crystal,
            '@' => CellType::Robot,
            'S' => CellType::Shelter,
            _ => panic!("Unknown cell type {}", c)
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Map {
    map: Vec<Vec<CellType>>,
}

impl Map {
    fn from(map: Vec<Vec<CellType>>) -> Map {
        Map { map }
    }

    fn get_robots(&self) -> Vec<Coordinate> {
        let mut coordinates = Vec::new();
        for (row_num, row) in self.map.iter().enumerate() {
            for (col_num, cell_type) in row.iter().enumerate() {
                if cell_type == &CellType::Robot {
                    coordinates.push(Coordinate::new(row_num, col_num));
                }
            }
        }
        coordinates
    }

    fn cell_at(&self, coordinate: Coordinate) -> Option<CellType> {
        if coordinate.row >= self.map.len() {
            return None;
        }
        let row = &self.map[coordinate.row];
        if coordinate.col >= row.len() {
            return None;
        }
        Some(row[coordinate.col])
    }

    fn neighbours(&self, coordinate: Coordinate) -> Vec<Coordinate> {
        let mut neighbours = Vec::new();
        if coordinate.row + 1 < self.map.len() {
            neighbours.push(Coordinate::new(coordinate.row + 1, coordinate.col));
        }
        if coordinate.row > 0 {
            neighbours.push(Coordinate::new(coordinate.row - 1, coordinate.col));
        }
        if coordinate.col + 1 < self.map[coordinate.row].len() {
            neighbours.push(Coordinate::new(coordinate.row, coordinate.col + 1));
        }
        if coordinate.col > 0 {
            neighbours.push(Coordinate::new(coordinate.row, coordinate.col - 1));
        }
        neighbours
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
struct Coordinate {
    row: usize,
    col: usize,
}

impl Coordinate {
    fn new(row: usize, col: usize) -> Coordinate {
        Coordinate { row, col }
    }
}

#[cfg(test)]
mod tests {
    use crate::days::day10::{parse_maps, part_one, solve_map};

    #[test]
    fn test_single_map_solve() {
        let input = vec![
"###################".to_owned(),
"#@#...#@....#@....#".to_owned(),
"#.#.#.#.###.#.#####".to_owned(),
"#...#.#.#.#.#.#...#".to_owned(),
"#.#####.#.#.#.#.#.#".to_owned(),
"#....S#...#S#...#S#".to_owned(),
"###################".to_owned(),
        ];
        let grid = parse_maps(&input)[0].clone();

        assert_eq!(solve_map(&grid), 28);
    }

    #[test]
    fn test_multi_map_solve() {
        let input = vec![
            "###################".to_owned(),
            "#@#...#@....#@....#".to_owned(),
            "#.#.#.#.###.#.#####".to_owned(),
            "#...#.#.#.#.#.#...#".to_owned(),
            "#.#####.#.#.#.#.#.#".to_owned(),
            "#....S#...#S#...#S#".to_owned(),
            "###################".to_owned(),
            "".to_owned(),
            "#########################".to_owned(),
            "#@..#.#@....#@..#.#@....#".to_owned(),
            "#.###.#.#####.#.#.#####.#".to_owned(),
            "#.....#.#...#.#.#.#.#...#".to_owned(),
            "#####.#.#.###.###.#.#.###".to_owned(),
            "#....S#....S#....S#....S#".to_owned(),
            "#########################".to_owned(),
            "".to_owned(),
            "#########################".to_owned(),
            "#@..#...#@....#.#@......#".to_owned(),
            "#.#.#.#.#.#####.#.#.#####".to_owned(),
            "#.#...#.#.#.....#.#.....#".to_owned(),
            "#.#######.#.###.#.#####.#".to_owned(),
            "#...#...#.#...#.#.#...#.#".to_owned(),
            "#.#.#.###.###.#.#.###.#.#".to_owned(),
            "#.#....S#.....#S#...#..S#".to_owned(),
            "#########################".to_owned(),
        ];
        let maps = parse_maps(&input);
        assert_eq!(part_one(&maps), 48384);
    }
}