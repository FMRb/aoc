use std::{cmp::Reverse, collections::HashMap};

use anyhow::{Context, Result};

const DAY: u8 = 1;

fn counts_by_frequency(input: &str) -> Result<Vec<(u64, usize)>> {
    let mut map: HashMap<u64, usize> = HashMap::new();

    for s in input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().parse::<u64>().unwrap())
    {
        *map.entry(s).or_insert(0) += 1;
    }

    let mut entries: Vec<(u64, usize)> = map.into_iter().collect();

    entries.sort_by_key(|&(_, count)| Reverse(count));
    Ok(entries)
}

fn part1(input: &str) -> Result<u64> {
    let entries = counts_by_frequency(input)?;
    let tops: &[(u64, usize)] = entries.get(..3).context("fewer than 3 entries")?;

    Ok(tops.iter().map(|&(k, _)| k).product())
}

fn part2(input: &str) -> Result<u64> {
    let entries = counts_by_frequency(input)?;

    // Clamp at 0: gives "up to 3", fewer if the Vec is shorter
    // let bottoms: &[(u64, usize)] = &entries[entries.len().saturating_sub(3)..];
    let bottoms: &[(u64, usize)] = entries
        .get(entries.len() - 3..)
        .context("fewer than 3 entries")?;

    Ok(bottoms.iter().map(|&(k, _)| k).product())
}

fn main() -> Result<()> {
    let input = aoc::read_input(DAY, false)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let input = aoc::read_input(DAY, true).unwrap();
        assert_eq!(part1(&input).unwrap(), 186276);
    }

    #[test]
    fn part2_example() {
        let input = aoc::read_input(DAY, true).unwrap();
        assert_eq!(part2(&input).unwrap(), 193050);
    }
}
