pub struct DayResult {
    pub part1: String,
    pub part2: String,
}

impl DayResult {
    pub fn display(&self) -> String {
        format!("Part 1: {}\nPart 2: {}", self.part1, self.part2)
    }
}