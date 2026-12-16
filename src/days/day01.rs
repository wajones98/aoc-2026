use std::collections::HashMap;

use crate::challenge::Challenge;
use crate::input::{InputData, LineLoader};

pub struct Day01;

impl Challenge for Day01 {
    type Input = u32;
    type InputLoader = LineLoader<u32>;
    type Output = u32;

    fn part1(input: &InputData<Self::Input>) -> u32 {
        let mut occurences: HashMap<u32, u32> = HashMap::new();
        for id in &input.data {
            *occurences.entry(*id).or_insert(0) += 1;
        }

        let mut top_occurences: Vec<_> = occurences.iter().collect();
        top_occurences.sort_by(|a, b| b.1.cmp(a.1));

        top_occurences[0..3].into_iter().map(|f| f.0).product()
    }

    fn part2(input: &InputData<Self::Input>) -> u32 {
        let mut occurences: HashMap<u32, u32> = HashMap::new();
        for id in &input.data {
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
