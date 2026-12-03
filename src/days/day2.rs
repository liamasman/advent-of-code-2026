use crate::domain::day_result::DayResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Waypoint {

    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl Waypoint {
    const ALL: [Self; 6] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet
    ];
    const COUNT: u32 = Self::ALL.len() as u32;

    pub const fn code(self) -> char {
        match self {
            Waypoint::Red => 'r',
            Waypoint::Orange => 'o',
            Waypoint::Yellow => 'y',
            Waypoint::Green => 'g',
            Waypoint::Blue => 'b',
            Waypoint::Violet => 'v',
        }
    }

    pub const fn distance_to(self, other: Waypoint) -> u32 {
        let from = self.index();
        let to = other.index();

        if from < to {
            to - from
        } else {
            Self::COUNT - from + to
        }
    }

    const fn index(self) -> u32 {
        match self {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }
}

impl TryFrom<char> for Waypoint {
    type Error = char;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            other => Err(other),
        }
    }
}

impl From<Waypoint> for char {
    fn from(waypoint: Waypoint) -> char {
        waypoint.code()
    }
}

pub fn run(input: &str) -> DayResult {
    DayResult {
        part1: part_one(input),
        part2: part_two(input),
    }
}

fn part_one(input: &str) -> String {
    let waypoints = parse_waypoints(input);
    distance(&waypoints).to_string()
}

fn part_two(input: &str) -> String {
    let mut waypoints: Vec<Waypoint> = parse_waypoints(input);
    waypoints.sort_by_key(|&w| match w {
        Waypoint::Red => (0, std::cmp::Reverse(0)),
        other => (1, std::cmp::Reverse(other.index())),
    });

    distance(&waypoints).to_string()
}

fn parse_waypoints(input: &str) -> Vec<Waypoint> {
    input
        .chars()
        .map(Waypoint::try_from)
        .collect::<Result<Vec<_>, _>>()
        .unwrap_or_else(|bad_char| panic!("Unexpected waypoint character '{bad_char}"))
}

fn distance(input: &[Waypoint]) -> u32 {
    let mut current_waypoint = Waypoint::Red;
    let mut distance = 0;
    for &destination in input {
        distance += current_waypoint.distance_to(destination);
        current_waypoint = destination;
    }
    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_cases_part_one() {
        assert_eq!("16", run("obbvb").part1);
        assert_eq!("11", run("roygbv").part1);
        assert_eq!("30", run("vbgyor").part1);
        assert_eq!("35", run("vvvvvv").part1);
    }

    #[test]
    fn given_cases_part_two() {
        assert_eq!("32", run("rybryb").part2);
        assert_eq!("33", run("vrvbvg").part2);
        assert_eq!("55", run("groovyyoyo").part2);
        assert_eq!("103", run("roygbvroygbvroygbv").part2);
    }
}