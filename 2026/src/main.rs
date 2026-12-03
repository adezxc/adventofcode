mod day01;
mod day02;
mod day03;

use std::path::{Path, PathBuf};
use std::process::exit;

fn main() {
    let day = match parse_day() {
        Some(day) => day,
        None => usage(),
    };

    let path = input_path(day);
    let input = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => panic!("Problem reading {}: {error:?}", path.display()),
    };

    let (part1, part2) = solve(day, &input);
    println!("{part1}");
    println!("{part2}");
}

fn parse_day() -> Option<u32> {
    let arg = std::env::args().nth(1)?;
    arg.strip_prefix("day").unwrap_or(arg.as_str()).parse().ok()
}

fn input_path(day: u32) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("realdata")
        .join(format!("day{day}.txt"))
}

fn solve(day: u32, input: &str) -> (String, String) {
    match day {
        01 => day01::run(input),
        02 => day02::run(input),
        03 => day03::run(input),
        _ => {
            eprintln!("day {day} not implemented yet");
            exit(1);
        }
    }
}

fn usage() -> ! {
    eprintln!("usage: aoc <day>");
    eprintln!("  e.g. aoc day1");
    exit(2);
}
