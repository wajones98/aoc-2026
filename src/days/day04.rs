use crate::challenge::Challenge;
use crate::input::{InputData, LineLoader};

pub struct Day04;

impl Challenge for Day04 {
    type Input = u32;
    type InputLoader = LineLoader<u32>;
    type Output = u32;

    fn part1(_input: &InputData<u32>) -> u32 {
        0
    }

    fn part2(_input: &InputData<u32>) -> u32 {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day01() {
        let data = "";
        let (p1, p2) = Day04::test(data).unwrap();
        assert_eq!(p1, 186_276);
        assert_eq!(p2, 193_050);
    }
}
