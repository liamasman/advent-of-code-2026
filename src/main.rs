use std::fs::File;
use std::io::BufRead;
use std::path::Path;
use std::process::exit;
use std::{env, io};

mod days;
mod domain;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        print_usage_and_exit(&args[0]);
    }

    let day = match args[1].parse::<u32>() {
        Ok(d)   => d,
        Err(_) => print_usage_and_exit(&args[0]),
    };

    let input_path = Path::new(&args[2]);
    let input_file = match File::open(input_path) {
        Ok(file) => file,
        Err(err) => {
            eprintln!("Could not open file '{}': {err}", input_path.display());
            exit(1);
        }
    };

    let input = match read_lines(input_file) {
        Ok(lines) => lines,
        Err(err) => {
            eprintln!("Failed reading '{}': {err}", input_path.display());
            exit(1);
        }
    };

    println!("Advent of Code 2026. Day {day}");
    time_execution(|| run_day(day, &input));
}

fn time_execution(task: impl FnOnce()) {
    use std::time::Instant;
    let start = Instant::now();
    task();
    let elapsed = start.elapsed();
    println!("Execution time: {} microseconds", elapsed.as_micros())
}

fn read_lines(input_file: File) -> io::Result<Vec<String>> {
    io::BufReader::new(input_file).lines().collect()
}

fn print_usage_and_exit(program_name: &str) -> ! {
    eprintln!("Usage: {program_name} <day> <input_file>");
    exit(1);
}

fn run_day(day: u32, input: &[String]) {
    let result = match day {
        1 => days::day1::run(input),
        2 => days::day2::run(&input[0]),
        3 => days::day3::run(input),
        4 => days::day4::run(input),
        5 => days::day5::run(&input[0]),
        6 => days::day6::run(input),
        7 => days::day7::run(input),
        8 => days::day8::run(input),
        9 => days::day9::run(input),
        10 => days::day10::run(input),
        11 => days::day11::run(input),
        _ => {
            eprintln!("Day {day} not implemented");
            exit(2);
        }
    };
    println!("{}", result)
}