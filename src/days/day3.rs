use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    DayResult {
        part1: part_one(input).to_string(),
        part2: String::new(),
    }
}

fn part_one(input: &[String]) -> u32 {
    let max_lines = input.len() - 1;
    let max_columns = input[0].len() - 1;

    let mut count = 0;
    for row in 0..max_lines {
        for column in 0..max_columns {
            if cell_at(input, row, column) != '#' {
                continue;
            }

            for column2 in column + 1..=max_columns {
                if cell_at(input, row, column2) == '#' {
                    let length = column2 - column;
                    let row2 = row + length;
                    if row2 > max_lines {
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

fn cell_at(input: &[String], row: usize, column: usize) -> char {
    input[row].char_indices().nth(column).unwrap().1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_case() {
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
}