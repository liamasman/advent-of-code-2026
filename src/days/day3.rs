use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    DayResult {
        part1: part_one(input).to_string(),
        part2: part_two(input).to_string(),
    }
}

fn part_one(input: &[String]) -> u32 {
    let max_rows = input.len() - 1;
    let max_columns = input[0].len() - 1;

    let mut count = 0;
    for row in 0..max_rows {
        for column in 0..max_columns {
            if cell_at(input, row, column) != '#' {
                continue;
            }

            for column2 in column + 1..=max_columns {
                if cell_at(input, row, column2) == '#' {
                    let length = column2 - column;
                    let row2 = row + length;
                    if row2 > max_rows {
                        continue;
                    }
                    if cell_at(input, row2, column) == '#' &&
                        cell_at(input, row2, column2) == '#' {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn part_two(input: &[String]) -> u32 {
    let max_rows = input.len() - 1;
    let max_columns = input[0].len() - 1;

    let mut count = 0;

    for row in 0..max_rows {
        for column in 0..max_columns {
            if cell_at(input, row, column) != '#' {
                continue;
            }

            for column2 in column + 1..=max_columns {
                for row2 in row..=max_rows {
                    if cell_at(input, row2, column2) != '#' {
                        continue;
                    }

                    let across = column2 - column;
                    let down = row2 - row;

                    if column < down {
                        continue;
                    }
                    let column3 = column2 - down;
                    let row3 = row2 + across;
                    let column4 = column - down;
                    let row4 = row + across;
                    if row3 > max_rows {
                        continue
                    }
                    if cell_at(input, row3, column3) == '#' &&
                        cell_at(input, row4, column4) == '#' {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn cell_at(input: &[String], row: usize, column: usize) -> char {
    input[row].char_indices().nth(column).unwrap().1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_cases_part_one() {
        let case1 = "#...#\n\
            .....\n\
            .....\n\
            .....\n\
            #...#";
        assert_eq!(1, part_one(&case1.lines().map(String::from).collect::<Vec<String>>()));
        let case2 = ".#..#\n\
            .....\n\
            .....\n\
            .#..#\n\
            .....";
        assert_eq!(1, part_one(&case2.lines().map(String::from).collect::<Vec<String>>()));
        let case3 = ".....\n\
            .....\n\
            .##..\n\
            .##..\n\
            .....";
        assert_eq!(1, part_one(&case3.lines().map(String::from).collect::<Vec<String>>()));
        let case4 = "#.###\n\
            .##.#\n\
            ##.##\n\
            .#.#.\n\
            .##.#";
        assert_eq!(1, part_one(&case4.lines().map(String::from).collect::<Vec<String>>()));

        let case5 = "#..#\n\
            .##.\n\
            .##.\n\
            #..#";
        assert_eq!(2, part_one(&case5.lines().map(String::from).collect::<Vec<String>>()));
        let case6 = "#...#\n\
            .....\n\
            ..#.#\n\
            .....\n\
            #.#.#";
        assert_eq!(2, part_one(&case6.lines().map(String::from).collect::<Vec<String>>()));
        let case7 = "#...#..\n\
            .......\n\
            ..#...#\n\
            .......\n\
            #...#..\n\
            .......\n\
            ..#...#";
        assert_eq!(2, part_one(&case7.lines().map(String::from).collect::<Vec<String>>()));
        let case8 = ".##..\n\
            .##.#\n\
            .....\n\
            #.##.\n\
            ..##.";
        assert_eq!(2, part_one(&case8.lines().map(String::from).collect::<Vec<String>>()));

        let case9 = "#.#.#\n\
            .....\n\
            #.#.#\n\
            .....\n\
            #.#.#";
        assert_eq!(5, part_one(&case9.lines().map(String::from).collect::<Vec<String>>()));

        let case10 = "#####\n\
            #####\n\
            #####\n\
            #####\n\
            #####";
        assert_eq!(30, part_one(&case10.lines().map(String::from).collect::<Vec<String>>()));
    }

    #[test]
    fn given_cases_part_two() {
        let case1 = "#...#\n\
            .....\n\
            .....\n\
            .....\n\
            #...#";
        assert_eq!(1, part_two(&case1.lines().map(String::from).collect::<Vec<String>>()));
        let case2 = ".#...\n\
            ....#\n\
            .....\n\
            #....\n\
            ...#.";
        assert_eq!(1, part_two(&case2.lines().map(String::from).collect::<Vec<String>>()));
        let case3 = "..#..\n\
            .....\n\
            #...#\n\
            .....\n\
            ..#..";
        assert_eq!(1, part_two(&case3.lines().map(String::from).collect::<Vec<String>>()));
        let case4 = "....#..\n\
            .......\n\
            #......\n\
            .......\n\
            ......#\n\
            .......\n\
            ..#....";
        assert_eq!(1, part_two(&case4.lines().map(String::from).collect::<Vec<String>>()));

        let case5 = "#..#..#\n\
            .......\n\
            .......\n\
            #..#..#\n\
            .......\n\
            .......\n\
            #..#..#";
        assert_eq!(6, part_two(&case5.lines().map(String::from).collect::<Vec<String>>()));

        let case6 = "..#....\n\
            ....#..\n\
            .#....#\n\
            ...#...\n\
            #....#.\n\
            ..#....\n\
            ....#..";
        assert_eq!(6, part_two(&case6.lines().map(String::from).collect::<Vec<String>>()));

        let case7 = "#.###\n\
            .##.#\n\
            ##.##\n\
            .#.#.\n\
            .##.#";
        assert_eq!(5, part_two(&case7.lines().map(String::from).collect::<Vec<String>>()));

        let case8 = "#######\n\
            #######\n\
            #######\n\
            #######\n\
            #######\n\
            #######\n\
            #######";
        assert_eq!(196, part_two(&case8.lines().map(String::from).collect::<Vec<String>>()));
    }
}