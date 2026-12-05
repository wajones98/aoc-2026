use crate::input::{LineLoader, LoadError, Loader};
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
        input.iter().sum()
    }

    fn part2(input: &[u32]) -> u32 {
        input.iter().product()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day01() {
        let (p1, p2) = Day01::test("10\n20\n30").unwrap();
        assert_eq!(p1, 60);
        assert_eq!(p2, 6000);
    }
}
