use std::fmt;

use crate::challenge::Challenge;
use crate::grid::Grid;
use crate::input::{CharLoader, InputData};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Tree,
    Ground,
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tile::Tree => write!(f, "#"),
            Tile::Ground => write!(f, "."),
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '#' => Ok(Tile::Tree),
            '.' => Ok(Tile::Ground),
            _ => Err(format!("Unknown tile: {c}")),
        }
    }
}
pub struct Day03;

impl Challenge for Day03 {
    type Input = Tile;
    type InputLoader = CharLoader<Tile>;
    type Output = u32;

    fn part1(input: &InputData<Tile>) -> Self::Output {
        let grid = Grid::new(
            input.col_length as usize,
            input.line_count as usize,
            &input.data,
        );

        for y in 0..grid.get_height() {
            for x in 0..grid.get_width() {}
        }

        0
    }

    fn part2(_input: &InputData<Tile>) -> Self::Output {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day01() {
        let data = "";
        let (p1, p2) = Day03::test(data).unwrap();
        assert_eq!(p1, 186_276);
        assert_eq!(p2, 193_050);
    }
}
