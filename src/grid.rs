use core::fmt;
use std::error::Error;

#[derive(Debug)]
pub enum GridError<E = Box<dyn Error>> {
    OutOfBounds {
        x: usize,
        y: usize,
        width: usize,
        height: usize,
    },
    IndexTooLarge(usize, usize),
    Custom(E),
}

impl<E: fmt::Display> fmt::Display for GridError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GridError::OutOfBounds {
                x,
                y,
                width,
                height,
            } => write!(
                f,
                "({x}, {y}) are out of the grid bounds ({width}, {height})"
            ),
            GridError::IndexTooLarge(i, len) => {
                write!(
                    f,
                    "Index {i} is too large for grids underlying data array of length {len}"
                )
            }
            GridError::Custom(err) => write!(f, "{err}"),
        }
    }
}

pub struct Grid<T: fmt::Display + std::clone::Clone> {
    width: usize,
    height: usize,
    cells: Vec<T>,
}

impl<T: fmt::Display + std::clone::Clone> Grid<T> {
    pub fn new(width: usize, height: usize, input: &[T]) -> Grid<T> {
        Grid {
            width,
            height,
            cells: input.to_vec(),
        }
    }

    pub fn put(&mut self, value: T, x: usize, y: usize) -> Result<(), GridError> {
        let i = self.get_index(x, y)?;
        self.cells[i] = value;
        Ok(())
    }

    pub fn get(&self, x: usize, y: usize) -> Result<&T, GridError> {
        self.check_bounds(x, y)?;
        Ok(self
            .cells
            .get(self.get_index(x, y)?)
            .expect("Should never reach here as we do bounds checking"))
    }

    pub fn get_index(&self, x: usize, y: usize) -> Result<usize, GridError> {
        self.check_bounds(x, y)?;
        Ok(y * self.width + x)
    }

    pub fn get_position(&self, index: usize) -> Result<(usize, usize), GridError> {
        if index >= self.cells.len() {
            return Err(GridError::IndexTooLarge(index, self.cells.len()));
        }
        Ok((index % self.width, index / self.width))
    }

    fn check_bounds(&self, x: usize, y: usize) -> Result<(), GridError> {
        if x >= self.width || y >= self.height {
            return Err(GridError::OutOfBounds {
                x,
                y,
                width: self.width,
                height: self.height,
            });
        }
        Ok(())
    }
}

impl<T: fmt::Display + std::clone::Clone> fmt::Display for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.width == 0 {
            return Ok(());
        }
        for row in self.cells.chunks(self.width) {
            for cell in row {
                match f.width() {
                    Some(w) => write!(f, "{cell:w$}")?,
                    None => write!(f, "{cell}")?,
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_grid() {}
}
