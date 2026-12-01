use anyhow::{Context, Result};
use std::str::FromStr;

/// Read `data/<day>.input` (or `data/<day>.example` when `example` is true).
pub fn read_input(day: u8, example: bool) -> Result<String> {
    let ext = if example { "example" } else { "input" };
    let path = format!("{}/data/{day}.{ext}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).with_context(|| format!("reading {path}"))
}

/// Parse every non-empty line into `T`.
pub fn parse_lines<T>(input: &str) -> Result<Vec<T>>
where
    T: FromStr,
    T::Err: std::error::Error + Send + Sync + 'static,
{
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().parse::<T>().with_context(|| format!("parsing {l:?}")))
        .collect()
}

/// Split input into blank-line separated groups, parsing each line into `T`.
pub fn parse_groups<T>(input: &str) -> Result<Vec<Vec<T>>>
where
    T: FromStr,
    T::Err: std::error::Error + Send + Sync + 'static,
{
    input.replace("\r\n", "\n").split("\n\n").map(parse_lines).collect()
}

/// Parse input into a grid of chars.
pub fn parse_grid(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_and_groups() {
        assert_eq!(parse_lines::<u32>("1\n2\n\n3\n").unwrap(), vec![1, 2, 3]);
        assert_eq!(
            parse_groups::<u32>("1\n2\n\n3\r\n").unwrap(),
            vec![vec![1, 2], vec![3]]
        );
        assert_eq!(parse_grid("ab\ncd"), vec![vec!['a', 'b'], vec!['c', 'd']]);
    }
}
