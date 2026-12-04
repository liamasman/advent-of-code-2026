use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    DayResult {
        part1: part_one(input).to_string(),
        part2: part_two(input).to_string(),
    }
}

fn part_one(input: &[String]) -> u64 {
    input.iter().map(|barcode| barcode_cost(barcode)).sum()
}

fn part_two(input: &[String]) -> u64 {
    let barcode: String = input.join("");
    barcode_cost(&barcode)
}

fn barcode_cost(barcode: &str) -> u64 {
    for len in 1..barcode.len() {
        if is_instructable(barcode, len) {
            return len as u64
        }
    }
    barcode.len() as u64
}

fn is_instructable(barcode: &str, instruction_size: usize) -> bool {
    let mut instruction_chars = vec!['?'; instruction_size];

    for (index, character) in barcode.chars().enumerate() {
        if character == '?' {
            continue;
        }

        let current_instruction_char = &mut instruction_chars[index % instruction_size];

        match *current_instruction_char {
            '?' => *current_instruction_char = character,
            existing if existing == character => {},
            _ => return false,
        }

        if *current_instruction_char != character {
            if *current_instruction_char == '?' {
                *current_instruction_char = character;
                continue;
            } else {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barcode_cost_test() {
        assert_eq!(barcode_cost("rgbrgbrgbr"), 3);
        assert_eq!(barcode_cost("?rv"), 2);
        assert_eq!(barcode_cost("o??v???y"), 5);
        assert_eq!(barcode_cost("??bg?v??"), 4);
        assert_eq!(barcode_cost("??b?????"), 1);
        assert_eq!(barcode_cost("???"), 1);
    }

    #[test]
    fn part_one_test() {
        assert_eq!(part_one(&[
            String::from("rgbrgbrgbr"),
            String::from("?rv"),
            String::from("o??v???y"),
            String::from("??bg?v??"),
            String::from("??b?????"),
            String::from("???")]), 16);
    }

    #[test]
    fn part_two_test() {
        assert_eq!(part_two(&[
            String::from("rro??"),
            String::from("?g"),
            String::from("?g???"),
            String::from("??r?????"),
            String::from("??g?"),
            String::from("??"),
            String::from("yy?v?o"),
            String::from("???v"),
            String::from("b?g??"),
            String::from("?y??v?or"),
            String::from("????r?o"),
            String::from("??"),
            String::from("?????"),
            String::from("?r??v?r"),
            ]), 16);
    }
}