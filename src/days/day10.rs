use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::Hash;
use crate::days::day10::CellType::{Crystal, Shelter};
use crate::days::day10::Direction::{Down, Left, Right, Up};
use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    let maps = parse_maps(input);

    DayResult {
        part1: part_one(&maps).to_string(),
        part2: part_two(&maps).to_string(),
    }
}

fn part_one(maps: &Vec<Map>) -> u64 {
    maps.iter()
        .map(solve_map_part_one)
        .fold(1, |acc, x| acc * x)
}

fn part_two(maps: &Vec<Map>) -> u64 {
    maps.iter()
        .map(solve_map_part_two)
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

fn solve_map_part_one(map: &Map) -> u64 {
    let robots = map.get_robots();
    let robot_to_shelter: HashMap<Coordinate, Coordinate> = robots.iter()
        .map(|&robot| (robot, find_shelter(map, robot)))
        .collect();

    robot_to_shelter.iter()
        .map(|(&robot, &shelter)|
            find_shortest_distance(
                robot,
                shelter,
                |&coordinate| taxicab_distance(coordinate, shelter),
                |&coordinate| map.neighbours(coordinate).iter()
                    .filter(|&&coordinate| map.cell_at(coordinate) != Some(Crystal))
                    .map(|&coordinate| Coordinate::from(coordinate))
                    .collect()
            )
        )
        .sum()
}

enum Direction {
    Up,
    Down,
    Left,
    Right,
}

fn solve_map_part_two(map: &Map) -> u64 {
    let robots = map.get_robots();
    let shelters: Vec<Coordinate> = robots.iter()
        .map(|&robot| find_shelter(map, robot))
        .collect();
    let shelter_dists: Vec<HashMap<Coordinate, u64>> = shelters.iter()
        .map(|&s| distances_from_shelter(map, s)).collect();

    find_shortest_distance(
        robots,
        shelters.clone(),
        |coordinates| coordinates.iter()
            .enumerate()
            .filter_map(|(i, c)| shelter_dists[i].get(&c).copied())
            .max()
            .unwrap_or(0),
        |coordinates| {
            let mut next_steps = Vec::new();
            next_steps.push(move_coordinates(map, &coordinates, Up));
            next_steps.push(move_coordinates(map, &coordinates, Down));
            next_steps.push(move_coordinates(map, &coordinates, Left));
            next_steps.push(move_coordinates(map, &coordinates, Right));
            next_steps
        },
    )
}

fn move_coordinates(map: &Map, start_coordinates: &[Coordinate], direction: Direction) -> Vec<Coordinate> {
    let num_rows = map.map.len();
    let num_cols = map.map.first().map_or(0, Vec::len);

    let max_row = num_rows - 1;
    let max_col = num_cols - 1;

    start_coordinates
        .iter()
        .copied()
        .map(|coord| {
            let next = match direction {
                Up => Coordinate::new(coord.row.saturating_sub(1), coord.col),
                Down => Coordinate::new((coord.row + 1).min(max_row), coord.col),
                Left => Coordinate::new(coord.row, coord.col.saturating_sub(1)),
                Right => Coordinate::new(coord.row, (coord.col + 1).min(max_col)),
            };

            if map.cell_at(next) == Some(Crystal) {
                coord
            } else {
                next
            }
        })
        .collect()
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

fn distances_from_shelter(map: &Map, shelter: Coordinate) -> HashMap<Coordinate, u64> {
    let mut dist = HashMap::new();
    let mut queue = VecDeque::new();

    dist.insert(shelter, 0);
    queue.push_back(shelter);

    while let Some(coord) = queue.pop_front() {
        let next_d = dist[&coord] + 1;
        for neighbour in map.neighbours(coord) {
            if map.cell_at(neighbour) != Some(Crystal) && !dist.contains_key(&neighbour) {
                dist.insert(neighbour, next_d);
                queue.push_back(neighbour);
            }
        }
    }

    dist
}

///
///
/// # Arguments
///
/// * `start`: Starting value for the search
/// * `target`: Target value for the search
/// * `h`: Admissible heuristic
/// * `next_steps`: Provide the next possible values from the given value
///
/// returns: u64
///
/// # Examples
///
/// ```
///
/// ```
fn find_shortest_distance<T, H, NS>(start: T, target: T, h: H, next_steps: NS) -> u64
where
    T: Eq + Hash + Clone,
    H: Fn(&T) -> u64,
    NS: Fn(&T) -> Vec<T>,
{
    let mut open_set = BinaryHeap::new();
    let mut g_score: HashMap<T, u64> = HashMap::new();

    let start_h = h(&start);
    g_score.insert(start.clone(), 0);
    open_set.push(Reverse(SearchState {
        f_score: start_h,
        g_score: 0,
        value: start,
    }));

    while let Some(Reverse(current)) = open_set.pop() {
        if current.value == target {
            return current.g_score;
        }

        // Skip outdated heap entries when a shorter path was already recorded
        if let Some(&best_g) = g_score.get(&current.value)
            && current.g_score > best_g
        {
            continue;
        }

        let tentative_g_score = current.g_score + 1;

        for neighbour in next_steps(&current.value) {
            let should_update = match g_score.get(&neighbour) {
                Some(&existing_g) => tentative_g_score < existing_g,
                None => true,
            };

            if should_update {
                g_score.insert(neighbour.clone(), tentative_g_score);
                let f_score = tentative_g_score + h(&neighbour);
                open_set.push(Reverse(SearchState {
                    f_score,
                    g_score: tentative_g_score,
                    value: neighbour,
                }));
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

#[derive(Eq, PartialEq)]
struct SearchState<T: Eq> {
    f_score: u64,
    g_score: u64,
    value: T,
}

impl<T: Eq> Ord for SearchState<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.f_score
            .cmp(&other.f_score)
            .then_with(|| self.g_score.cmp(&other.g_score))
    }
}

impl<T: Eq> PartialOrd for SearchState<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_map_part_one_solve() {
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

        assert_eq!(solve_map_part_one(&grid), 28);
    }

    #[test]
    fn test_part_one_multi_map_solve() {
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

    #[test]
    fn test_single_map_part_two_solve() {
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

        assert_eq!(solve_map_part_two(&grid), 21);


        let input = vec![
            "#########################".to_owned(),
            "#@..#.#@....#@..#.#@....#".to_owned(),
            "#.###.#.#####.#.#.#####.#".to_owned(),
            "#.....#.#...#.#.#.#.#...#".to_owned(),
            "#####.#.#.###.###.#.#.###".to_owned(),
            "#....S#....S#....S#....S#".to_owned(),
            "#########################".to_owned(),
        ];
        let grid = parse_maps(&input)[0].clone();

        assert_eq!(solve_map_part_two(&grid), 16);


        let input = vec![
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
        let grid = parse_maps(&input)[0].clone();

        assert_eq!(solve_map_part_two(&grid), 34);
    }
}