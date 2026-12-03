use std::fmt::Formatter;

#[derive(Debug, Clone, PartialEq)]
pub struct DayResult {
    pub part1: String,
    pub part2: String,
}

impl std::fmt::Display for DayResult {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Part1: {}\nPart2: {}", self.part1, self.part2)
    }
}