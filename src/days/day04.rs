use crate::challenge::Challenge;
use crate::input::{InputData, LineLoader};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Barcode {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl TryFrom<char> for Barcode {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Barcode::Red),
            'o' => Ok(Barcode::Orange),
            'y' => Ok(Barcode::Yellow),
            'g' => Ok(Barcode::Green),
            'b' => Ok(Barcode::Blue),
            'v' => Ok(Barcode::Violet),
            '?' => Ok(Barcode::Unknown),
            _ => Err(format!("Unknown barcode: {c}")),
        }
    }
}

pub struct Day04;

impl Challenge for Day04 {
    type Input = String;
    type InputLoader = LineLoader<String>;
    type Output = u32;

    fn part1(input: &InputData<String>) -> u32 {
        let instructions: Vec<Vec<Barcode>> = input
            .data
            .iter()
            .map(|l| l.chars().map(|c| c.try_into().unwrap()).collect())
            .collect();
        println!("{:?}", instructions);
        0
    }

    fn part2(_input: &InputData<String>) -> u32 {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day01() {
        let test_cases: Vec<(&str, u32)> = vec![
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];
        for (input, expected) in test_cases {
            let (p1, _) = Day04::test(input).unwrap();
            assert_eq!(
                p1, expected,
                "Expected {} instructions for input {}",
                expected, input
            );
        }
    }
}
