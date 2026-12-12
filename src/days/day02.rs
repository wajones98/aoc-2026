use crate::{challenge::Challenge, input::CharLoader};

const POSITIONS: [Waypoint; 6] = [Waypoint::Red, Waypoint::Orange, Waypoint::Yellow, Waypoint::Green, Waypoint::Blue, Waypoint::Violet];

pub struct Day02;

impl Challenge for Day02 {
    type Input = Waypoint;

    type InputLoader = CharLoader<Waypoint>;

    type Output = i32;

    fn part1(input: &[Self::Input]) -> Self::Output {
        let mut i = 0; 
        let mut sum = calculate_distance(&Waypoint::Red, &input[0]);
        while i < input.len() - 1 {
            sum += calculate_distance(&input[i],&input[i + 1]);
            i += 1;
        } 
        sum
    }

    fn part2(_input: &[Self::Input]) -> Self::Output {
        0
    }
}

fn calculate_distance(from: &Waypoint, to: &Waypoint) -> i32 {
    if from == to {
        return 6;
    } else if *from as i32 > *to as i32 {
        return 5 - *from as i32 + *to as i32 + 1;
    }
    (*to as i32 - *from as i32).abs()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => Err(format!("Unknown waypoint: {c}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_distance() {
        let test_cases: Vec<(Waypoint, Waypoint, i32)> = vec![
            (Waypoint::Red, Waypoint::Orange, 1),
            (Waypoint::Orange, Waypoint::Yellow, 1),
            (Waypoint::Red, Waypoint::Yellow, 2),
            (Waypoint::Red, Waypoint::Violet, 5),
            (Waypoint::Violet, Waypoint::Red, 1),
            (Waypoint::Yellow, Waypoint::Orange, 5),
            (Waypoint::Violet, Waypoint::Violet, 6),
            (Waypoint::Yellow, Waypoint::Red, 4),
            (Waypoint::Violet, Waypoint::Blue, 5),
        ];
        for (from, to, expected) in test_cases {
            assert_eq!(expected, calculate_distance(&from, &to), "Expected {} for source {:?} and destination {:?}", expected, from, to);
        }
    }

    #[test]
    fn test_roygbv() {
        let data = "roygbv";
        let (p1, _) = Day02::test(data).unwrap();
        assert_eq!(p1, 11);
    }

    #[test]
    fn test_vbgyor() {
        let data = "vbgyor";
        let (p1, _) = Day02::test(data).unwrap();
        assert_eq!(p1, 30);
    }

    #[test]
    fn test_vvvvvv() {
        let data = "vvvvvv";
        let (p1, _) = Day02::test(data).unwrap();
        assert_eq!(p1, 35);
    }
}
