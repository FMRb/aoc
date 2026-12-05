use std::{cmp::Ordering, collections::HashMap};

use anyhow::{Context, Result};

const DAY: u8 = 2;

fn calculate_travel(program: &[char]) -> Result<u64> {
    let mut index = 0;
    let mut travel_count = 0;

    let sequence_map: HashMap<char, usize> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let sequence_size = sequence_map.len();

    for c in program {
        let pos = sequence_map.get(c).copied().context("Char do not exist")?;

        match index.cmp(&pos) {
            Ordering::Less => {
                travel_count += pos - index;
                index = pos;
            }

            Ordering::Equal => travel_count += sequence_size,
            Ordering::Greater => {
                travel_count += (sequence_size - index) + pos;
                index = pos
            }
        }
    }

    Ok(travel_count as u64)
}

fn part1(input: &str) -> Result<u64> {
    let line = input.lines().next().context("empty input")?;
    let program: Vec<char> = line.chars().collect();

    calculate_travel(&program)
}

fn part2(input: &str) -> Result<u64> {
    let line = input.lines().next().context("empty input")?;
    let program: Vec<char> = line.chars().collect();

    let mut map_program: HashMap<char, usize> = HashMap::new();

    for p in program.into_iter() {
        *map_program.entry(p).or_default() += 1;
    }

    let mut sequence_check = vec!['r', 'v', 'b', 'g', 'y', 'o'];

    let mut reorder_program: Vec<char> = Vec::new();
    while !sequence_check.is_empty() {
        let c = sequence_check[0];
        if !map_program.contains_key(&c) {
            sequence_check.remove(0);
            continue;
        }

        reorder_program.push(c);
        if let Some(count) = map_program.get_mut(&c) {
            if *count == 1 {
                sequence_check.remove(0);
            }

            *count -= 1;
        }
    }

    calculate_travel(&reorder_program)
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
        assert_eq!(part1(&input).unwrap(), 21);
    }

    #[test]
    fn part2_example() {
        let input = aoc::read_input(DAY, true).unwrap();
        assert_eq!(part2(&input).unwrap(), 33);
    }
}
