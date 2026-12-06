use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    DayResult {
        part1: part_one(input),
        part2: String::new(),
    }
}

fn part_one(input: &[String]) -> String {
    String::new()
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
}