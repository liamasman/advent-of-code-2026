use crate::domain::day_result::DayResult;

enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl Waypoint {
    pub const fn code(&self) -> char {
        match self {
            Waypoint::Red => 'r',
            Waypoint::Orange => 'o',
            Waypoint::Yellow => 'y',
            Waypoint::Green => 'g',
            Waypoint::Blue => 'b',
            Waypoint::Violet => 'v',
        }
    }

    pub const fn distance_to(&self, other: &Waypoint) -> u32 {
        let index_self = self.index();
        let index_other = other.index();

        if index_self < index_other {
            return index_other - index_self
        }

        6 - index_self + index_other
    }

    const fn index(&self) -> u32 {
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
    fn from(color: Waypoint) -> char {
        color.code()
    }
}

pub fn run(input: &String) -> DayResult {

    let mut current_waypoint = Waypoint::Red;
    let mut distance = 0;
    for c in input.chars() {
        let destination = Waypoint::try_from(c).unwrap();
        distance += current_waypoint.distance_to(&destination);
        current_waypoint = destination;
    }

    DayResult {
        part1: distance.to_string(),
        part2: String::from(""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_cases_part_one() {
        assert_eq!("16", run(&String::from("obbvb")).part1);
        assert_eq!("11", run(&String::from("roygbv")).part1);
        assert_eq!("30", run(&String::from("vbgyor")).part1);
        assert_eq!("35", run(&String::from("vvvvvv")).part1);
    }
}