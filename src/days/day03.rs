use crate::challenge::Challenge;
use crate::grid::Grid;
use crate::input::CharLoader;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Tree,
    Ground,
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

    fn part1(_input: &[Tile]) -> u32 {
        let grid = Grid::new(width, height, input);
    }

    fn part2(_input: &[Tile]) -> u32 {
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
