use crate::challenge::Challenge;
use crate::input::{LineLoader};

pub struct Day0X;

impl Challenge for Day0X {
    type Input = u32;
    type InputLoader = LineLoader<u32>;
    type Output = u32;

    fn part1(_input: &[u32]) -> u32 {
        0
    }

    fn part2(_input: &[u32]) -> u32 {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day01() {
        let data = "";
        let (p1, p2) = Day0X::test(data).unwrap();
        assert_eq!(p1, 186_276);
        assert_eq!(p2, 193_050);
    }
}