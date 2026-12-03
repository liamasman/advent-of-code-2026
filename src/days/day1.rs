use std::collections::HashMap;
use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    let mut count: HashMap<String, u32> = HashMap::new();
    for line in input {
        if line.is_empty() {
            continue;
        }
        *count.entry(String::from(line)).or_insert(0) += 1;
    }

    let mut ranked: Vec<_> = count.iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(a.1));

    let top_three = &ranked[..3];
    let bottom_three = &ranked[ranked.len() - 3..];

    let part_one = multiply_values(top_three).to_string();
    let part_two = multiply_values(bottom_three).to_string();

    DayResult {
        part1: part_one,
        part2: part_two
    }
}

fn multiply_values(values: &[(&String, &u32)]) -> u64 {
    values[0].0.parse::<u64>().unwrap()
    * values[1].0.parse::<u64>().unwrap()
    * values[2].0.parse::<u64>().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_test_case() {
        let input: Vec<String> = "57\n\
                          57\n\
                          55\n\
                          57\n\
                          76\n\
                          78\n\
                          57\n\
                          45\n\
                          43\n\
                          78\n\
                          43\n\
                          76\n\
                          43\n\
                          78\n\
                          57\n\
                          45\n\
                          57\n\
                          76\n\
                          43\n\
                          43\n\
                          76".lines().map(String::from).collect();

        let expected = DayResult {
            part1: String::from("186276"),
            part2: String::from("193050")
        };

        assert_eq!(run(&input), expected)
    }
}
