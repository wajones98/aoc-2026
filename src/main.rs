use std::{collections::HashMap, fs};

fn main() {
    let ids = fs::read_to_string("./input/day1.txt").unwrap().lines().map(|l| l.parse::<u32>().unwrap()).collect();
    println!("{}", day_one_part_one(&ids));
    println!("{}", day_one_part_two(&ids));
}

fn day_one_part_one(data: &Vec<u32>) -> u32 {
    let mut occurences: HashMap<u32, u32> = HashMap::new();
    for id in data {
        *occurences.entry(*id).or_insert(0) += 1;
    }

    let mut top_ids: Vec<_> = occurences.iter().collect();
    top_ids.sort_by(|a, b| b.1.cmp(a.1));

    top_ids[0].0 * top_ids[1].0 * top_ids[2].0 
}

fn day_one_part_two(data: &Vec<u32>) -> u32 {
    let mut occurences: HashMap<u32, u32> = HashMap::new();
    for id in data {
        *occurences.entry(*id).or_insert(0) += 1;
    }

    let mut top_ids: Vec<_> = occurences.iter().collect();
    top_ids.sort_by(|a, b| b.1.cmp(a.1));
    top_ids.reverse();

    top_ids[0].0 * top_ids[1].0 * top_ids[2].0 
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn test_day_one_part_one() {
        let test_data: Vec<u32> = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        assert_eq!(day_one_part_one(&test_data), 186276);
    }

    #[test]
    fn test_day_one_part_two() {
        let test_data: Vec<u32> = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        assert_eq!(day_one_part_two(&test_data), 193050);
    }
}
