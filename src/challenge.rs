use crate::input::{LineLoader, LoadError, Loader};
use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Debug, Display};
use std::time::Instant;

pub trait Challenge {
    type Input;
    type InputLoader: Loader<Self::Input>;
    type Output: Display;

    fn part1(input: &[Self::Input]) -> Self::Output;
    fn part2(input: &[Self::Input]) -> Self::Output;

    fn test(
        sample: &str,
    ) -> Result<(Self::Output, Self::Output), LoadError<<Self::InputLoader as Loader<Self::Input>>::Err>>
    {
        let data = Self::InputLoader::parse(sample)?;
        Ok((Self::part1(&data), Self::part2(&data)))
    }

    fn run(path: &str) -> Result<(), Box<dyn Error>>
    where
        <Self::InputLoader as Loader<Self::Input>>::Err: Debug + Display + 'static,
    {
        let start = Instant::now();
        let data = Self::InputLoader::load(path)?;
        let load_time = start.elapsed();

        let p1_start = Instant::now();
        let p1 = Self::part1(&data);
        let p1_time = p1_start.elapsed();

        let p2_start = Instant::now();
        let p2 = Self::part2(&data);
        let p2_time = p2_start.elapsed();

        println!("Load:   {load_time:?}");
        println!("Part 1: {p1} ({p1_time:?})");
        println!("Part 2: {p2} ({p2_time:?})");
        Ok(())
    }
}

pub struct Day01;

impl Challenge for Day01 {
    type Input = u32;
    type InputLoader = LineLoader<u32>;
    type Output = u32;

    fn part1(input: &[u32]) -> u32 {
        let mut occurences: HashMap<u32, u32> = HashMap::new();
        for id in input {
            *occurences.entry(*id).or_insert(0) += 1;
        }

        let mut top_occurences: Vec<_> = occurences.iter().collect();  
        top_occurences.sort_by(|a, b| b.1.cmp(a.1));

        top_occurences[0..3].into_iter().map(|f| f.0).product() 
    }

    fn part2(input: &[u32]) -> u32 {
        let mut occurences: HashMap<u32, u32> = HashMap::new();
        for id in input {
            *occurences.entry(*id).or_insert(0) += 1;
        }

        let mut top_occurences: Vec<_> = occurences.iter().collect();  
        top_occurences.sort_by(|a, b| b.1.cmp(a.1));
        top_occurences.reverse();

        top_occurences[0..3].into_iter().map(|f| f.0).product() 
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day01() {
        let data = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        let (p1, p2) = Day01::test(data).unwrap();
        assert_eq!(p1, 186_276);
        assert_eq!(p2, 193_050);
    }
}
