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
    sequence: &[char],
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
        .expect("alphabet is never empty")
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

    let (_, r) = minimum_instructions(&sequence, "", &unique_sequence);

    r
}

fn part1(input: &str) -> Result<u64> {
    Ok(input.lines().map(calculate_shortest_instructions).sum())
}

fn fits(barcode: &[char], window: usize) -> bool {
    for col in 0..window {
        let mut ref_char = '?';

        for &c in barcode.iter().skip(col).step_by(window) {
            if c != '?' && ref_char == '?' {
                ref_char = c;
                continue;
            }

            match c {
                '?' => {}
                x if x == ref_char => {}
                _ => {
                    return false;
                }
            }
        }
    }

    true
}

fn part2(input: &str) -> Result<u64> {
    let barcode: Vec<char> = input.lines().flat_map(str::chars).collect();

    let mut window = 2;

    // [0,1,2,3,4,5,6] w=2 [(0,1),(2,3), (4,5), (6)]
    while window < barcode.len() {
        if fits(&barcode, window) {
            break;
        }
        window += 1;
    }

    Ok(window as u64)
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
        assert_eq!(part1(&input).unwrap(), 31);
    }

    #[test]
    fn part2_example() {
        let input = aoc::read_input(DAY, true).unwrap();
        assert_eq!(part2(&input).unwrap(), 16);
    }
}
