use crate::domain::day_result::DayResult;

pub fn run(input: &[String]) -> DayResult {
    let input = parse_input(input);

    DayResult {
        part1: solve(input.seed, input.start_index, input.length),
        part2: solve(input.seed, input.start_index + 100000000000000, input.length),
    }
}

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
struct Input<'a> {
    seed: &'a str,
    start_index: usize,
    length: usize,
}

fn parse_input(input: &[String]) -> Input<'_> {
    let (_, seed) = &input[0].split_once(": ").expect("missing seed");
    let (_, start_index) = input[1].split_once(": ").expect("missing start index");
    let (_, length) = input[2].split_once(": ").expect("missing length");
    Input {
        seed,
        start_index: start_index.trim().parse().expect("invalid start index"),
        length: length.trim().parse().expect("invalid length"),
    }
}

fn solve(seed: &str, start_index: usize, length: usize) -> String {
    let mut result = String::new();

    for i in 0..length {
        result.push(resolve_letter(seed, start_index + i));
    }

    result
}

fn find_step_for_offset(offset: usize) -> usize {
    assert!(offset >= 1, "offset must be positive");
    let m = 8_u128 * (offset as u128) + 1;
    let s = m.isqrt();
    let ceil_root = if s * s == m { s } else { s + 1 };
    (ceil_root - 1).div_ceil(2) as usize
}

fn resolve_letter(seed: &str, index: usize) -> char {
    let seed_len = seed.len();
    let mut current = index;

    while current > seed_len {
        let offset = current - seed_len;
        let n = find_step_for_offset(offset);
        let prev_triangle = triangle_number(n - 1);
        current = 2 * n - (offset - prev_triangle);
    }

    seed.chars().nth(current - 1).unwrap()
}

fn triangle_number(n: usize) -> usize {
    (n * (n + 1)) / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_input_test() {
        let input: Vec<String> = vec![
            "Seed: ahsqold".to_owned(),
            "Password start: 2883".to_owned(),
            "Password length: 23".to_owned()
        ];
        let expected = Input {
            seed: "ahsqold",
            start_index: 2883,
            length: 23,
        };
        assert_eq!(parse_input(&input), expected)
    }

    #[test]
    fn resolve_letter_within_seed_test() {
        assert_eq!(resolve_letter("abcde", 1), 'a');
        assert_eq!(resolve_letter("abcde", 2), 'b');
        assert_eq!(resolve_letter("abcde", 3), 'c');
        assert_eq!(resolve_letter("abcde", 4), 'd');
        assert_eq!(resolve_letter("abcde", 5), 'e');
    }

    #[test]
    fn resolve_letter_outside_seed_test() {
        assert_eq!(resolve_letter("abcde", 6), 'a');
        assert_eq!(resolve_letter("abcde", 7), 'c');
        assert_eq!(resolve_letter("abcde", 8), 'b');
        assert_eq!(resolve_letter("abcde", 9), 'e');
        assert_eq!(resolve_letter("abcde", 10), 'd');
        assert_eq!(resolve_letter("abcde", 11), 'c');
        assert_eq!(resolve_letter("abcde", 12), 'c');
        assert_eq!(resolve_letter("abcde", 13), 'a');
        assert_eq!(resolve_letter("abcde", 14), 'e');

        assert_eq!(resolve_letter("abcde", 60), 'd');
        assert_eq!(resolve_letter("abcde", 61), 'c');
        assert_eq!(resolve_letter("abcde", 62), 'e');
        assert_eq!(resolve_letter("abcde", 63), 'a');
        assert_eq!(resolve_letter("abcde", 64), 'c');
        assert_eq!(resolve_letter("abcde", 65), 'b');
        assert_eq!(resolve_letter("abcde", 66), 'e');
        assert_eq!(resolve_letter("abcde", 67), 'd');
    }

    #[test]
    fn solve_test() {
        assert_eq!(solve("abcde", 60, 8), "dceacbed")
    }
}