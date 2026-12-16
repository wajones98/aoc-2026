use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::marker::PhantomData;
use std::str::FromStr;

pub struct InputData<T> {
    pub line_count: u32,
    pub col_length: u32,
    pub data: Vec<T>,
}

#[derive(Debug)]
pub enum LoadError<E = Box<dyn Error>> {
    Io(io::Error),
    Parse {
        line: usize,
        column: usize,
        source: E,
    },
    Custom(E),
}

impl<E: fmt::Display> fmt::Display for LoadError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Io(err) => write!(f, "I/O error: {err}"),
            LoadError::Parse {
                line,
                column,
                source,
            } => write!(
                f,
                "Parse error on line {line} and column {column}: {source}"
            ),
            LoadError::Custom(err) => write!(f, "{err}"),
        }
    }
}

impl<E: fmt::Debug + fmt::Display> Error for LoadError<E> {}

impl<E> From<io::Error> for LoadError<E> {
    fn from(err: io::Error) -> Self {
        LoadError::Io(err)
    }
}

pub trait Loader<Item = String> {
    type Err;

    // Required method: defines how a &str becomes Vec<Item>
    fn parse(input: &str) -> Result<InputData<Item>, LoadError<Self::Err>>;

    // Default method: reads a file and passes it to parse()
    fn load(path: &str) -> Result<InputData<Item>, LoadError<Self::Err>> {
        let content = fs::read_to_string(path)?;
        Self::parse(&content)
    }
}

pub struct LineLoader<T = String>(PhantomData<T>);

impl<T: FromStr> Loader<T> for LineLoader<T> {
    type Err = T::Err;

    fn parse(input: &str) -> Result<InputData<T>, LoadError<Self::Err>> {
        let mut line_count: u32 = 0;
        let mut col_length: usize = 0;
        let data: Vec<T> = input
            .lines()
            .enumerate()
            .map(|(idx, line)| {
                line_count += 1;
                if line.len() > col_length {
                    col_length = line.len();
                }
                line.parse::<T>().map_err(|source| LoadError::Parse {
                    line: idx + 1,
                    column: 1,
                    source,
                })
            })
            .collect::<Result<Vec<T>, LoadError<T::Err>>>()?;
        Ok(InputData {
            line_count,
            col_length: col_length.try_into().map_err(|err| {
                LoadError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, err))
            })?,
            data,
        })
    }
}

pub struct CharLoader<T>(PhantomData<T>);

impl<T: TryFrom<char>> Loader<T> for CharLoader<T> {
    type Err = T::Error;

    fn parse(input: &str) -> Result<InputData<T>, LoadError<Self::Err>> {
        let mut line_count: u32 = 0;
        let mut col_length: usize = 0;
        let data: Vec<T> = input
            .trim()
            .lines()
            .enumerate()
            .flat_map(|(row, line)| {
                line_count += 1;
                if line.len() > col_length {
                    col_length = line.len();
                }
                line.chars().enumerate().map(move |(col, ch)| {
                    T::try_from(ch).map_err(|source| LoadError::Parse {
                        line: row + 1,
                        column: col + 1,
                        source,
                    })
                })
            })
            .collect::<Result<Vec<T>, LoadError<T::Error>>>()?;
        Ok(InputData {
            line_count,
            col_length: col_length.try_into().map_err(|err| {
                LoadError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, err))
            })?,
            data,
        })
    }
}
