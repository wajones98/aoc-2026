use crate::{challenge::Challenge, input::CharLoader};

pub struct Day02;

impl Challenge for Day02 {
    type Input = Waypoint;

    type InputLoader = CharLoader<Waypoint>;

    type Output = u32;

    fn part1(_input: &[Self::Input]) -> Self::Output {
        todo!()
    }

    fn part2(_input: &[Self::Input]) -> Self::Output {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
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
    fn test_day02() {
        let data = "";
        let (p1, p2) = Day02::test(data).unwrap();
        assert_eq!(p1, 0);
        assert_eq!(p2, 0);
    }
}