use crate::{challenge::Challenge, input::CharLoader};

pub struct Day02;

impl Challenge for Day02 {
    type Input = Waypoint;

    type InputLoader = CharLoader<Waypoint>;

    type Output = i32;

    fn part1(input: &[Self::Input]) -> Self::Output {
       let mut sum: i32 = 0; 
       let mut current: Option<&Waypoint> = None;
       for w in input {
        if current == None {
            current = Some(w);
            continue;
        } else if w == current.unwrap() {
            sum += *w as i32 + 1
        }

        sum += *current.unwrap() as i32 - *w as i32 + 1;
        current = Some(w);
       }
       sum
    }

    fn part2(_input: &[Self::Input]) -> Self::Output {
       0 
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