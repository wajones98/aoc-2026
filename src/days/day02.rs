use crate::{
    challenge::Challenge,
    input::{CharLoader, InputData},
};

pub struct Day02;

impl Challenge for Day02 {
    type Input = Waypoint;

    type InputLoader = CharLoader<Waypoint>;

    type Output = i32;

    fn part1(input: &InputData<Self::Input>) -> Self::Output {
        std::iter::once(&Waypoint::Red)
            .chain(&input.data)
            .zip(&input.data)
            .map(|(from, to)| calculate_distance(from, to))
            .sum()
    }

    fn part2(input: &InputData<Self::Input>) -> Self::Output {
        let mut waypoints: Vec<Waypoint> = input.data.to_vec();

        waypoints.sort_by_key(|wp| match wp {
            Waypoint::Red => 1,
            Waypoint::Violet => 2,
            Waypoint::Blue => 3,
            Waypoint::Green => 4,
            Waypoint::Yellow => 5,
            Waypoint::Orange => 6,
        });

        std::iter::once(&Waypoint::Red)
            .chain(&waypoints)
            .zip(&waypoints)
            .map(|(from, to)| calculate_distance(from, to))
            .sum()
    }
}

fn calculate_distance(from: &Waypoint, to: &Waypoint) -> i32 {
    (*to as i32 - *from as i32 - 1).rem_euclid(6) + 1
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
            assert_eq!(
                expected,
                calculate_distance(&from, &to),
                "Expected {} for source {:?} and destination {:?}",
                expected,
                from,
                to
            );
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

    #[test]
    fn test_part2() {
        let test_cases: Vec<(&str, &str, i32)> = vec![
            ("vrvbvg", "rvvvbg", 33),
            ("groovyyoyo", "rvgyyyoooo", 55),
            ("roygbvroygbvroygbv", "rrrvvvbbbgggyyyooo", 103),
        ];
        for (input, expected_string, expected_sum) in test_cases {
            let (_, p2) = Day02::test(input).unwrap();
            assert_eq!(
                expected_sum, p2,
                "Expected {} for input {:?} with sorting {:?}",
                expected_sum, input, expected_string
            );
        }
    }
}
