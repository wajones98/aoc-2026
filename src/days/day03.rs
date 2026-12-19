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

        let mut squares = 0;

        for y in 0..grid.get_height() {
            for x in 0..grid.get_width() {
                let cell = grid.get(x, y).unwrap();
                if *cell != Tile::Tree {
                    continue;
                }

                let mut size = 1;
                loop {
                    if y + size >= grid.get_height() || x + size >= grid.get_width() {
                        break;
                    }
                    let bottom = grid.get(x, y + size).unwrap();
                    let right = grid.get(x + size, y).unwrap();
                    let diagonal = grid.get(x + size, y + size).unwrap();

                    if *bottom == Tile::Tree && *right == Tile::Tree && *diagonal == Tile::Tree {
                        squares += 1;
                    }

                    size += 1;
                }
            }
        }

        squares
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
        let test_cases: Vec<(&str, u32)> = vec![
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#..#\n.....\n.....\n.#..#\n.....", 1),
            (".....\n.....\n.##..\n.##..\n.....", 1),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
            ("#..#\n.##.\n.##.\n#..#", 2),
            ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
            // (".....\n.....\n.....\n.....\n.....", 2),
        ];
        for (input, expected) in test_cases {
            let (p1, _) = Day03::test(input).unwrap();
            assert_eq!(
                p1, expected,
                "Expected {} squares for grid\n{}\n",
                expected, input
            );
        }
    }
}
