use std::{collections::HashSet, str::FromStr};

use anyhow::Result;

const DAY: u8 = 5;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Button {
    Num(u64),
    Mul(u64),
    Div(u64),
    Swap(u64, u64),
    Oct,
    Bksp,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.strip_prefix('[').unwrap().strip_suffix(']').unwrap();

        if let Some((a, b)) = s.split_once("->") {
            let a = a.parse::<u64>().unwrap();
            let b = b.parse::<u64>().unwrap();

            return Ok(Button::Swap(a, b));
        }

        match s {
            "oct" => Ok(Button::Oct),
            "bksp" => Ok(Button::Bksp),
            t if t.starts_with("*") => t
                .strip_prefix("*")
                .unwrap()
                .parse()
                .map(Button::Mul)
                .map_err(|e| e.to_string()),
            t if t.starts_with("/") => t
                .strip_prefix("/")
                .unwrap()
                .parse()
                .map(Button::Div)
                .map_err(|e| e.to_string()),

            s => s.parse().map(Button::Num).map_err(|e| e.to_string()),
        }
    }
}

fn part1(input: &str) -> Result<u64> {
    let buttons = input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<Vec<Button>, _>>()
        .map_err(anyhow::Error::msg)?;

    let mut results: HashSet<u64> = HashSet::new();

    let mut buf: Vec<Button> = Vec::with_capacity(4);
    for &b in buttons.iter() {
        buf.push(b);
        results.insert(calculate_buttons_output(&buf));
        for &bb in buttons.iter() {
            buf.push(bb);
            results.insert(calculate_buttons_output(&buf));
            for &bbb in buttons.iter() {
                buf.push(bbb);
                results.insert(calculate_buttons_output(&buf));
                buf.pop();
            }
            buf.pop();
        }
        buf.pop();
    }

    Ok(results.iter().sum())
}

fn convert_octal(n: u64) -> u64 {
    let (mut rest, mut out, mut place) = (n, 0u64, 1u64);
    while rest > 0 {
        let d = rest % 8;
        out += d * place;
        rest /= 8;
        place *= 10;
    }
    out
}

fn calculate_buttons_output(comb: &[Button]) -> u64 {
    let mut result: u64 = 0;

    for &b in comb {
        match b {
            Button::Num(n) => {
                result = if result == 0 { n } else { (result * 10) + n };
            }
            Button::Mul(n) => result *= n,
            Button::Div(n) => result /= n,
            Button::Swap(n, m) => {
                result = result
                    .to_string()
                    .replace(&n.to_string(), &m.to_string())
                    .parse()
                    .unwrap()
            }
            Button::Oct => result = convert_octal(result),
            Button::Bksp => result /= 10,
        }
    }

    result
}

fn compute_numbers(buttons: &[Button], buf: &mut Vec<Button>, outputs: &mut HashSet<u64>) {
    for b in buttons.iter() {
        buf.push(*b);
        let r = calculate_buttons_output(buf);
        if r <= 9999 && outputs.insert(r) {
            compute_numbers(buttons, buf, outputs)
        }
        buf.pop();
    }
}

fn part2(input: &str) -> Result<u64> {
    let buttons = input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<Vec<Button>, _>>()
        .map_err(anyhow::Error::msg)?;

    let mut results: HashSet<u64> = HashSet::new();

    let mut buf: Vec<Button> = vec![buttons[0]];

    compute_numbers(&buttons, &mut buf, &mut results);

    Ok(results.iter().sum())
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
        assert_eq!(part1(&input).unwrap(), 4268);
    }

    #[test]
    fn part2_example() {
        let input = aoc::read_input(DAY, true).unwrap();
        assert_eq!(part2(&input).unwrap(), 35332647);
    }
}
