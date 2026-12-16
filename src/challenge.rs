use crate::input::{InputData, LoadError, Loader};
use std::error::Error;
use std::fmt::{Debug, Display};
use std::time::Instant;

pub trait Challenge {
    type Input;
    type InputLoader: Loader<Self::Input>;
    type Output: Display;

    fn part1(input: &InputData<Self::Input>) -> Self::Output;
    fn part2(input: &InputData<Self::Input>) -> Self::Output;

    fn test(
        sample: &str,
    ) -> Result<
        (Self::Output, Self::Output),
        LoadError<<Self::InputLoader as Loader<Self::Input>>::Err>,
    > {
        let input = Self::InputLoader::parse(sample)?;
        Ok((Self::part1(&input), Self::part2(&input)))
    }

    fn run(path: &str) -> Result<(), Box<dyn Error>>
    where
        <Self::InputLoader as Loader<Self::Input>>::Err: Debug + Display + 'static,
    {
        let start = Instant::now();
        let input = Self::InputLoader::load(path)?;
        let load_time = start.elapsed();

        let p1_start = Instant::now();
        let p1 = Self::part1(&input);
        let p1_time = p1_start.elapsed();

        let p2_start = Instant::now();
        let p2 = Self::part2(&input);
        let p2_time = p2_start.elapsed();

        println!("Load:   {load_time:?}");
        println!("Part 1: {p1} ({p1_time:?})");
        println!("Part 2: {p2} ({p2_time:?})");
        Ok(())
    }
}
