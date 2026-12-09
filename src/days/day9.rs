use std::cmp::PartialEq;
use std::collections::HashSet;
use std::fmt::{Debug, Display, Formatter, Write};
use crate::days::day9::Cell::{CornerBottomLeft, CornerBottomRight, CornerTopLeft, CornerTopRight, Damaged, Horizontal, Obstruction, Vertical};
use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    let mut grid = parse_input(input);

    partially_solve(&mut grid);

    let part_one_result = calculate_value(&grid);

    fully_solve(&mut grid);

    let part_two_result = calculate_value(&grid);

    DayResult {
        part1: part_one_result.to_string(),
        part2: part_two_result.to_string(),
    }
}

fn parse_input(input: &[String]) -> Grid {
    let cells = input.iter()
        .map(|line| {
            line.chars()
                .map(Cell::from)
                .map(|c| c.expect("Could not create cell"))
                .collect()
        })
        .collect();
    Grid{
        cells,
    }
}

fn partially_solve(grid: &mut Grid) {
    let mut damaged_cells = find_damaged_cells(grid);

    let mut work_done = true;
    while work_done && !damaged_cells.is_empty(){
        work_done = false;
        let mut resolved_coordinates: Vec<Coordinate> = Vec::new();
        for damaged_coordinate in &damaged_cells {
            let (enters_above, enterable_above) = match damaged_coordinate.above() {
                Some(above) =>
                    grid.cell_at(above)
                        .map_or( (false, false), |cell| (cell.enters_below(), cell.enterable_from_below())),
                None => (false, false),
            };
            let (enters_below, enterable_below) = match damaged_coordinate.below() {
                Some(below) => grid.cell_at(below)
                    .map_or((false, false), |cell| (cell.enters_above(), cell.enterable_from_above())),
                None => (false, false),
            };
            let (enters_left, enterable_left) = match damaged_coordinate.left() {
                Some(left) => grid.cell_at(left)
                    .map_or((false, false), |cell| (cell.enters_right(), cell.enterable_from_right())),
                None => (false, false),
            };
            let (enters_right, enterable_right) = match damaged_coordinate.right() {
                Some(right) => grid.cell_at(right)
                    .map_or((false, false), |cell| (cell.enters_left(), cell.enterable_from_left())),
                None => (false, false),
            };

            let mut enterable_count = 0;
            if enterable_above { enterable_count += 1 };
            if enterable_below { enterable_count += 1 };
            if enterable_left { enterable_count += 1 };
            if enterable_right { enterable_count += 1 };
            let enterable_count = enterable_count;

            let resolved_cell: Option<Cell> = if enterable_count == 2 {
                Some(resolve_cell(enterable_above, enterable_below, enterable_left, enterable_right))
            } else {
                match (enters_above, enters_below, enters_left, enters_right) {
                    (false, false, true, true) => Some(Horizontal),
                    (false, true, false, true) => Some(CornerTopLeft),
                    (false, true, true, false) => Some(CornerTopRight),
                    (true, false, false, true) => Some(CornerBottomLeft),
                    (true, false, true, false) => Some(CornerBottomRight),
                    (true, true, false, false) => Some(Vertical),
                    _ => None,
                }
            };

            if let Some(resolved_cell) = resolved_cell {
                grid.set_cell(*damaged_coordinate, resolved_cell).expect("Could not set cell");
                resolved_coordinates.push(*damaged_coordinate);
                work_done = true;
            }
        }
        resolved_coordinates.iter().for_each(|coordinate| {
            damaged_cells.remove(&coordinate);
        });
    }
}

const TRACE_VARIANTS: [Cell; 6] = [
    Horizontal,
    Vertical,
    CornerTopLeft,
    CornerTopRight,
    CornerBottomLeft,
    CornerBottomRight,
];

fn fully_solve(grid: &mut Grid) {
    let mut remaining: Vec<Coordinate> = find_damaged_cells(grid).into_iter().collect();
    remaining.sort_by_key(|c| (c.row, c.column));
    let mut dsu = init_disjoint_set(grid);

    let solved = solve_with_dsu(grid, &remaining, 0, &mut dsu);
    assert!(solved, "No valid single loop found");
}

fn solve_with_dsu(
    grid: &mut Grid,
    remaining: &[Coordinate],
    idx: usize,
    dsu: &mut DisjointSet,
) -> bool {
    if idx == remaining.len() {
        return true;
    }

    let coord = remaining[idx];
    let is_last_cell = idx + 1 == remaining.len();

    for candidate in TRACE_VARIANTS {
        if !candidate_compatible_with_neighbors(grid, coord, candidate) {
            continue;
        }
        // Reject premature loops; allow closing the final loop on the last cell
        if !is_last_cell && would_close_loop(grid, dsu, coord, &candidate) {
            continue;
        }

        let mut next_dsu = DisjointSet {
            parent: dsu.parent.clone(),
            rank: dsu.rank.clone(),
        };
        grid.set_cell(coord, candidate)
            .expect("coordinate out of bounds");
        let cell_idx = cell_index(grid, coord);
        for neighbor in connected_pipe_neighbors(grid, coord, &candidate) {
            let _ = next_dsu.union(cell_idx, cell_index(grid, neighbor));
        }

        if solve_with_dsu(grid, remaining, idx + 1, &mut next_dsu) {
            return true;
        }
    }

    grid.set_cell(coord, Damaged)
        .expect("coordinate out of bounds");
    false
}

fn candidate_compatible_with_neighbors(grid: &Grid, coordinate: Coordinate, candidate: Cell) -> bool {
    let above_ok = match coordinate.above().and_then(|c| grid.cell_at(c)) {
        Some(&nc) if nc == Damaged => true,
        Some(&nc) if nc == Obstruction => !candidate.enters_above(),
        Some(&nc) => candidate.enters_above() == nc.enters_below(),
        None => !candidate.enters_above(),
    };
    if !above_ok {
        return false;
    }

    let below_ok = match coordinate.below().and_then(|c| grid.cell_at(c)) {
        Some(&nc) if nc == Damaged => true,
        Some(&nc) if nc == Obstruction => !candidate.enters_below(),
        Some(&nc) => candidate.enters_below() == nc.enters_above(),
        None => !candidate.enters_below(),
    };
    if !below_ok {
        return false;
    }

    let left_ok = match coordinate.left().and_then(|c| grid.cell_at(c)) {
        Some(&nc) if nc == Damaged => true,
        Some(&nc) if nc == Obstruction => !candidate.enters_left(),
        Some(&nc) => candidate.enters_left() == nc.enters_right(),
        None => !candidate.enters_left(),
    };
    if !left_ok {
        return false;
    }

    let right_ok = match coordinate.right().and_then(|c| grid.cell_at(c)) {
        Some(&nc) if nc == Damaged => true,
        Some(&nc) if nc == Obstruction => !candidate.enters_right(),
        Some(&nc) => candidate.enters_right() == nc.enters_left(),
        None => !candidate.enters_right(),
    };
    right_ok
}

fn cell_index(grid: &Grid, coordinate: Coordinate) -> usize {
    coordinate.row * grid.num_columns() + coordinate.column
}

fn init_disjoint_set(grid: &Grid) -> DisjointSet {
    let total = grid.num_rows() * grid.num_columns();
    let mut dsu = DisjointSet::new(total);

    for (coord, cell) in grid.iter_coordinate() {
        if matches!(cell, Damaged | Obstruction) {
            continue;
        }
        let idx = cell_index(grid, coord);
        for neighbor in connected_pipe_neighbors(grid, coord, cell) {
            let _ = dsu.union(idx, cell_index(grid, neighbor));
        }
    }

    dsu
}

fn connected_pipe_neighbors(grid: &Grid, coordinate: Coordinate, cell: &Cell) -> Vec<Coordinate> {
    let mut result = Vec::new();
    if cell.enters_above()
        && let Some(n) = coordinate.above()
        && let Some(nc) = grid.cell_at(n)
        && !matches!(nc, Damaged | Obstruction)
        && nc.enters_below()
    {
        result.push(n);
    }
    if cell.enters_below()
        && let Some(n) = coordinate.below()
        && let Some(nc) = grid.cell_at(n)
        && !matches!(nc, Damaged | Obstruction)
        && nc.enters_above()
    {
        result.push(n);
    }
    if cell.enters_left()
        && let Some(n) = coordinate.left()
        && let Some(nc) = grid.cell_at(n)
        && !matches!(nc, Damaged | Obstruction)
        && nc.enters_right()
    {
        result.push(n);
    }
    if cell.enters_right()
        && let Some(n) = coordinate.right()
        && let Some(nc) = grid.cell_at(n)
        && !matches!(nc, Damaged | Obstruction)
        && nc.enters_left()
    {
        result.push(n);
    }
    result
}

fn would_close_loop(grid: &Grid, dsu: &mut DisjointSet, coord: Coordinate, candidate: &Cell) -> bool {
    let endpoints: Vec<usize> = connected_pipe_neighbors(grid, coord, candidate)
        .into_iter()
        .map(|n| dsu.find(cell_index(grid, n)))
        .collect();

    // If two connected neighbors already belong to the same set, placing `candidate`
    // would join two ends of the same component into a cycle.
    for i in 0..endpoints.len() {
        for j in (i + 1)..endpoints.len() {
            if endpoints[i] == endpoints[j] {
                return true;
            }
        }
    }

    // Also reject if `coord` itself is already in a component with one of its new endpoints
    let self_root = dsu.find(cell_index(grid, coord));
    endpoints.into_iter().any(|ep| ep == self_root)
}

fn calculate_value(grid: &Grid) -> u64 {
    grid.iter_coordinate()
        .map(|(coordinate, cell)| cell.value() * (coordinate.row as u64 + 1 + coordinate.column as u64 * 1000))
        .sum()
}

fn resolve_cell(enterable_above: bool, enterable_below: bool, enterable_left: bool, enterable_right: bool) -> Cell {
    if enterable_above {
        if enterable_below { Vertical }
        else if enterable_left { CornerBottomRight }
        else if enterable_right { CornerBottomLeft }
        else { panic!("Illegal state") }
    } else if enterable_below {
        if enterable_left { CornerTopRight }
        else if enterable_right { CornerTopLeft }
        else { panic!("Illegal state" ) }
    } else if enterable_left {
        if enterable_right { Horizontal }
        else { panic!("Illegal state") }
    } else {
        panic!("Illegal state")
    }
}

fn find_damaged_cells(grid: &Grid) -> HashSet<Coordinate> {
    grid.iter_coordinate()
        .filter(|(_, cell)| **cell == Damaged)
        .map(|(coordinate, _)| coordinate)
        .collect()
}

#[derive(Debug, Eq, PartialEq, Hash, Copy, Clone)]
enum Cell {
    Damaged,
    Obstruction,
    Vertical,
    Horizontal,
    CornerBottomRight,
    CornerBottomLeft,
    CornerTopRight,
    CornerTopLeft,
}

impl Cell {
    fn from(c: char) -> Result<Self, String> {
        match c {
            '.' => Ok(Damaged),
            '#' => Ok(Obstruction),
            '|' => Ok(Vertical),
            '-' => Ok(Horizontal),
            'F' => Ok(CornerTopLeft),
            '7' => Ok(CornerTopRight),
            'L' => Ok(CornerBottomLeft),
            'J' => Ok(CornerBottomRight),
            unknown => Err(format!("Could not parse character {unknown}"))
        }
    }

    fn value(&self) -> u64 {
        match self {
            Damaged | Obstruction => 0,
            Vertical => 2,
            Horizontal => 3,
            CornerTopLeft => 5,
            CornerTopRight => 7,
            CornerBottomLeft => 11,
            CornerBottomRight => 13,
        }
    }

    fn enters_below(&self) -> bool {
        match self {
            Damaged | Obstruction | Horizontal | CornerBottomRight | CornerBottomLeft => false,
            Vertical | CornerTopRight | CornerTopLeft => true,
        }
    }

    fn enterable_from_below(&self) -> bool {
        match self {
            Obstruction | Horizontal | CornerBottomRight | CornerBottomLeft => false,
            Damaged | Vertical | CornerTopRight | CornerTopLeft => true,
        }
    }

    fn enters_left(&self) -> bool {
        match self {
            Damaged | Obstruction | Vertical | CornerBottomLeft | CornerTopLeft => false,
            Horizontal | CornerTopRight | CornerBottomRight => true,
        }
    }

    fn enterable_from_left(&self) -> bool {
        match self {
            Obstruction | Vertical | CornerBottomLeft | CornerTopLeft => false,
            Damaged | Horizontal | CornerTopRight | CornerBottomRight => true,
        }
    }

    fn enters_above(&self) -> bool {
        match self {
            Damaged | Obstruction | Horizontal | CornerTopRight | CornerTopLeft => false,
            Vertical | CornerBottomRight | CornerBottomLeft => true,
        }
    }

    fn enterable_from_above(&self) -> bool {
        match self {
            Obstruction | Horizontal | CornerTopRight | CornerTopLeft => false,
            Damaged | Vertical | CornerBottomRight | CornerBottomLeft => true,
        }
    }

    fn enters_right(&self) -> bool {
        match self {
            Damaged | Obstruction | Vertical | CornerTopRight | CornerBottomRight => false,
            Horizontal | CornerTopLeft| CornerBottomLeft => true,
        }
    }

    fn enterable_from_right(&self) -> bool {
        match self {
            Obstruction | Vertical | CornerTopRight | CornerBottomRight => false,
            Damaged | Horizontal | CornerTopLeft| CornerBottomLeft => true,
        }
    }
}

impl Display for Cell {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Damaged => write!(f, "."),
            Obstruction => write!(f, "#"),
            Vertical => write!(f, "|"),
            Horizontal => write!(f, "-"),
            CornerBottomRight => write!(f, "J"),
            CornerBottomLeft => write!(f, "L"),
            CornerTopRight => write!(f, "7"),
            CornerTopLeft => write!(f, "F"),
        }
    }
}

#[derive(PartialEq)]
struct Grid {
    cells: Vec<Vec<Cell>>,
}

impl Grid {
    fn num_rows(&self) -> usize {
        self.cells.len()
    }

    fn num_columns(&self) -> usize {
        if self.num_rows() == 0 {
            0
        } else {
            self.cells[0].len()
        }
    }

    fn cell_at(&self, coordinate: Coordinate) -> Option<&Cell> {
        self.cells.get(coordinate.row)
            .and_then(|row| row.get(coordinate.column))
    }

    fn set_cell(&mut self, coordinate: Coordinate, cell: Cell) -> Result<(), String>{
        if let Some(cell_ref) = self.cells.get_mut(coordinate.row)
            .and_then(|row| row.get_mut(coordinate.column)) {
            *cell_ref = cell;
            Ok(())
        } else {
            Err(format!("Could not find cell at {}", coordinate))
        }
    }

    unsafe fn cell_at_unchecked(&self, coordinate: Coordinate) -> &Cell {
        unsafe {
            self.cells.get_unchecked(coordinate.row)
                .get_unchecked(coordinate.column)
        }
    }

    fn iter_coordinate(&self) -> GridCoordinateIter<'_> {
        GridCoordinateIter::new(self)
    }
}

impl Debug for Grid {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        self.cells.iter().for_each(|row| {
            row.iter().for_each(|cell| {
                write!(f, "{cell}").unwrap();
            });
            f.write_char('\n').unwrap();
        });
        Ok(())
    }
}

struct GridCoordinateIter<'a> {
    grid: &'a Grid,
    current_row: usize,
    current_column: usize,
}

impl<'a> GridCoordinateIter<'a> {
    fn new(grid: &'a Grid) -> Self {
        GridCoordinateIter {
            grid,
            current_row: 0,
            current_column: 0,
        }
    }
}

impl<'a> Iterator for GridCoordinateIter<'a> {
    type Item = (Coordinate, &'a Cell);

    fn next(&mut self) -> Option<Self::Item> {
        if self.current_column >= self.grid.num_columns() {
            self.current_column = 0;
            self.current_row += 1;
        }
        if self.current_row >= self.grid.num_rows() {
            None
        } else {
            let coordinate = Coordinate {
                row: self.current_row,
                column: self.current_column,
            };
            let cell = unsafe {
                self.grid.cell_at_unchecked(coordinate)
            };
            self.current_column += 1;
            Some((coordinate, cell))
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
struct Coordinate {
    row: usize,
    column: usize,
}

impl Display for Coordinate {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{{row: {}, column: {}}}", self.row, self.column)
    }
}

impl Coordinate {
    fn above(&self) -> Option<Coordinate> {
        if self.row == 0 {
            None
        } else {
            Some(Coordinate {
                row: self.row - 1,
                column: self.column,
            })
        }
    }

    fn below(&self) -> Option<Coordinate> {
        Some(Coordinate {
            row: self.row + 1,
            column: self.column,
        })
    }

    fn left(&self) -> Option<Coordinate> {
        if self.column == 0 {
            None
        } else {
            Some(Coordinate {
                row: self.row,
                column: self.column - 1
            })
        }
    }

    fn right(&self) -> Option<Coordinate> {
        Some(Coordinate {
            row: self.row,
            column: self.column + 1,
        })
    }
}

struct DisjointSet {
    parent: Vec<usize>,
    rank: Vec<usize>,
}

impl DisjointSet {
    fn new(size: usize) -> Self {
        Self {
            parent: (0..size).collect(),
            rank: vec![0; size],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            let root = self.find(self.parent[x]);
            self.parent[x] = root;
        }
        self.parent[x]
    }

    fn union(&mut self, a: usize, b: usize) -> bool {
        let root_a = self.find(a);
        let root_b = self.find(b);
        if root_a == root_b {
            return false;
        }
        if self.rank[root_a] < self.rank[root_b] {
            self.parent[root_a] = root_b;
        } else if self.rank[root_a] > self.rank[root_b] {
            self.parent[root_b] = root_a;
        } else {
            self.parent[root_b] = root_a;
            self.rank[root_a] += 1;
        }
        true
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parse_grid() {
        let input = vec![
            "F-7".to_owned(),
            "|#|".to_owned(),
            "L-J".to_owned()
        ];
        let result = parse_input(&input);
        let expected = Grid {
            cells: vec![
                vec![CornerTopLeft, Horizontal, CornerTopRight],
                vec![Vertical, Obstruction, Vertical],
                vec![CornerBottomLeft, Horizontal, CornerBottomRight]
            ]
        };
        assert_eq!(result, expected);
    }

    #[test]
    fn test_partial_solve_grid() {
        let input = vec![
          "...#..".to_owned(),
          "......".to_owned(),
          "F...F.".to_owned(),
          "L..7..".to_owned(),
          "......".to_owned(),
          "...#..".to_owned(),
        ];
        let mut grid = parse_input(&input);
        partially_solve(&mut grid);
        let expected = Grid {
            cells: vec![
                vec![CornerTopLeft, Horizontal, CornerTopRight, Obstruction, CornerTopLeft, CornerTopRight],
                vec![CornerBottomLeft, Damaged, Damaged, Damaged, Damaged, Damaged],
                vec![CornerTopLeft, Damaged, Damaged, CornerBottomRight, CornerTopLeft, Damaged],
                vec![CornerBottomLeft, Damaged, Damaged, CornerTopRight, Damaged, Damaged],
                vec![CornerTopLeft, Damaged, Damaged, Damaged, Damaged, Damaged],
                vec![CornerBottomLeft, Horizontal, CornerBottomRight, Obstruction, CornerBottomLeft, CornerBottomRight],
            ]
        };
        assert_eq!(grid, expected)
    }

    #[test]
    fn test_full_solve_grid_one() {
        let input = vec![
            "F-7#F7".to_owned(),
            "L.....".to_owned(),
            "F..JF.".to_owned(),
            "L..7..".to_owned(),
            "F.....".to_owned(),
            "L-J#LJ".to_owned(),
        ];
        let mut grid = parse_input(&input);
        fully_solve(&mut grid);
        let expected = vec![
            "F-7#F7".to_owned(),
            "L7|FJ|".to_owned(),
            "FJLJFJ".to_owned(),
            "L7F7L7".to_owned(),
            "FJ|L7|".to_owned(),
            "L-J#LJ".to_owned(),
        ];
        assert_eq!(grid, parse_input(&expected));
    }

    #[test]
    fn test_full_solve_grid_two() {
        let input = vec![
            "F7F-.....7".to_owned(),
            "|||F..|L..".to_owned(),
            "..||FJL-..".to_owned(),
            "...LJF-..J".to_owned(),
            "L..7#L..-7".to_owned(),
            "F..JF-.F7|".to_owned(),
            "|F7#L..|||".to_owned(),
            "|||F...JLJ".to_owned(),
            "||||..---7".to_owned(),
            "LJLJL----J".to_owned(),
        ];
        let mut grid = parse_input(&input);
        fully_solve(&mut grid);
        let expected = vec![
            "F7F-7F7F-7".to_owned(),
            "|||FJ||L7|".to_owned(),
            "||||FJL-J|".to_owned(),
            "|LJLJF---J".to_owned(),
            "L--7#L---7".to_owned(),
            "F--JF-7F7|".to_owned(),
            "|F7#L7||||".to_owned(),
            "|||F7|LJLJ".to_owned(),
            "|||||L---7".to_owned(),
            "LJLJL----J".to_owned(),
        ];
        assert_eq!(grid, parse_input(&expected));
    }
}