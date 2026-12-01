use anyhow::Result;

const DAY: u8 = 1;

fn part1(input: &str) -> Result<u64> {
    let _ = input;
    Ok(0)
}

fn part2(input: &str) -> Result<u64> {
    let _ = input;
    Ok(0)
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
        println!("Input: {}", input);
        assert_eq!(part1(&input).unwrap(), 186276);
    }

    #[test]
    fn part2_example() {
        let input = aoc::read_input(DAY, true).unwrap();
        assert_eq!(part2(&input).unwrap(), 0);
    }
}
