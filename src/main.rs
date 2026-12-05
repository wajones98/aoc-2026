// use std::{collections::HashMap, error::Error, fs};

// mod challenge;
// mod input;

// use crate::input::*;

// fn main()  -> Result<(), Box<dyn Error>> {
//     let data = input::LineLoader::<u32>::load("./input/day1.txt")?;
//     println!("{}", day_one_part_one(&data));
//     println!("{}", day_one_part_two(&data));
//     Ok(())
// }

// fn day_one_part_one(data: &Vec<u32>) -> u32 {
//     let mut occurences: HashMap<u32, u32> = HashMap::new();
//     for id in data {
//         *occurences.entry(*id).or_insert(0) += 1;
//     }

//     let mut top_ids: Vec<_> = occurences.iter().collect();
//     top_ids.sort_by(|a, b| b.1.cmp(a.1));

//     top_ids[0].0 * top_ids[1].0 * top_ids[2].0 
// }

// fn day_one_part_two(data: &Vec<u32>) -> u32 {
//     let mut occurences: HashMap<u32, u32> = HashMap::new();
//     for id in data {
//         *occurences.entry(*id).or_insert(0) += 1;
//     }

//     let mut top_ids: Vec<_> = occurences.iter().collect();
//     top_ids.sort_by(|a, b| b.1.cmp(a.1));
//     top_ids.reverse();

//     top_ids[0].0 * top_ids[1].0 * top_ids[2].0 
// }

// #[cfg(test)]
// mod tests {
//     // Note this useful idiom: importing names from outer (for mod tests) scope.
//     use super::*;

//     #[test]
//     fn test_day_one_part_one() {
//         let test_data: Vec<u32> = vec![
//             57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
//         ];

//         assert_eq!(day_one_part_one(&test_data), 186276);
//     }

//     #[test]
//     fn test_day_one_part_two() {
//         let test_data: Vec<u32> = vec![
//             57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
//         ];

//         assert_eq!(day_one_part_two(&test_data), 193050);
//     }
// }
mod challenge;
mod input;

use crate::challenge::{Challenge, Day01};
use std::env;
use std::error::Error;
use std::process;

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
        // 2 => Day02::run(&path)?,
        _ => return Err(format!("Day {day} is not implemented yet").into()),
    }

    Ok(())
}

