mod challenge;
mod days;
mod grid;
mod input;

use crate::{challenge::Challenge, days::Day04};
use std::env;
use std::error::Error;
use std::process;

use crate::days::{Day01, Day02, Day03};

fn main() {
    if let Err(e) = run_cli() {
        eprintln!("Error: {e}");
        process::exit(1);
    }
}

fn run_cli() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);

    let day: u8 = args
        .next()
        .ok_or("Usage: cargo run -- <day> [input_path]")?
        .parse()
        .map_err(|_| "Day must be a valid number (e.g., 1)")?;

    // Use custom path if provided, otherwise default to "inputs/dayXX.txt"
    let path = args
        .next()
        .unwrap_or_else(|| format!("inputs/day{day:02}.txt"));

    println!("=== Day {day:02} ({path}) ===");

    match day {
        1 => Day01::run(&path)?,
        2 => Day02::run(&path)?,
        3 => Day03::run(&path)?,
        4 => Day04::run(&path)?,
        _ => return Err(format!("Day {day} is not implemented yet").into()),
    }

    Ok(())
}
