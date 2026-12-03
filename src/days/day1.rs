use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    DayResult {
        part1: format!("{} lines", input.len()),
        part2: "todo".to_string(),
    }
}