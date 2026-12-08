use std::collections::HashSet;

use anyhow::Result;

const DAY: u8 = 4;

fn match_sequence(source: &[char], pattern: &str) -> bool {
    if pattern.is_empty() {
        return false;
    }

    let pattern_chars: Vec<char> = pattern.chars().cycle().take(source.len()).collect();

    for (i, &c) in source.iter().enumerate() {
        if c == '?' {
            continue;
        }

        if pattern_chars[i] != c {
            return false;
        }
    }

    true
}

fn minimum_instructions(
    sequence: &Vec<char>,
    pattern: &str,
    unique_chars: &HashSet<char>,
) -> (String, u64) {
    if sequence.len() == pattern.len() {
        return (String::from("pattern"), pattern.len() as u64);
    }

    if match_sequence(sequence, pattern) {
        return (String::from(pattern), pattern.len() as u64);
    }

    unique_chars
        .iter()
        .map(|&c| {
            let mut s = pattern.to_string();
            s.push(c);

            minimum_instructions(sequence, &s, unique_chars)
        })
        .min_by_key(|&(_, r)| r)
        .unwrap_or_default()
}

fn calculate_shortest_instructions(line: &str) -> u64 {
    let mut unique_sequence: HashSet<char> = HashSet::new();

    for c in line.chars() {
        if c == '?' {
            continue;
        }
        unique_sequence.insert(c);
    }

    if unique_sequence.is_empty() {
        unique_sequence.insert('r');
    }

    let sequence: Vec<char> = line.chars().collect();

    let (p, r) = minimum_instructions(&sequence, "", &unique_sequence);

    println!("S: {}, P: {}, R: {}", line, p, r);

    r
}

fn part1(input: &str) -> Result<u64> {
    let mut counter = 0;
    for l in input.lines() {
        let i = calculate_shortest_instructions(l);
        counter += i;
    }

    Ok(counter)
}

fn part2(input: &str) -> Result<u64> {
    let barcode: String = input.lines().collect();
    Ok(calculate_shortest_instructions(&barcode))
}

fn main() -> Result<()> {
    let input = aoc::read_input(DAY, false)?;
    println!("Part 1: {}", part1(&input)?);
    // println!("Part 2: {}", part2(&input)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let input = aoc::read_input(DAY, true).unwrap();
        assert_eq!(part1(&input).unwrap(), 18);
    }

    // #[test]
    // fn part2_example() {
    //     let input = aoc::read_input(DAY, true).unwrap();
    //     assert_eq!(part2(&input).unwrap(), 16);
    // }
}
