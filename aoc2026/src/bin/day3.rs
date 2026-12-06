use std::collections::HashSet;

use anyhow::Result;

const DAY: u8 = 3;

struct Forest {
    trees: Vec<(u64, u64)>,
    tree_map: HashSet<(u64, u64)>,
    height: u64,
}

fn parse(input: &str) -> Forest {
    let mut tree_map: HashSet<(u64, u64)> = HashSet::new();
    let mut trees: Vec<(u64, u64)> = Vec::new();
    let mut x: u64 = 0;
    let mut y: u64 = 0;
    for line in input.lines() {
        for c in line.chars() {
            if c == '#' {
                tree_map.insert((x, y));
                trees.push((x, y));
            }
            x += 1;
        }
        x = 0;
        y += 1;
    }

    Forest {
        trees,
        tree_map,
        height: y,
    }
}

fn is_square(tree_a: (u64, u64), tree_b: (u64, u64), tree_map: &HashSet<(u64, u64)>) -> bool {
    let dist = tree_b.1 - tree_a.1;
    let tree_c = (tree_a.0 + dist, tree_a.1);
    let tree_d = (tree_b.0 + dist, tree_b.1);

    tree_map.contains(&tree_c) && tree_map.contains(&tree_d)
}

fn is_square_rotated(
    tree_a: (u64, u64),
    tree_b: (u64, u64),
    tree_map: &HashSet<(u64, u64)>,
) -> bool {
    debug_assert!(tree_b.1 > tree_a.1);

    let delta_x = tree_b.0 as i64 - tree_a.0 as i64;
    let delta_y = tree_b.1 as i64 - tree_a.1 as i64;

    let tree_c = (
        tree_b.0.checked_add_signed(delta_y),
        tree_b.1.checked_sub_signed(delta_x),
    );
    let tree_d = (
        tree_a.0.checked_add_signed(delta_y),
        tree_a.1.checked_sub_signed(delta_x),
    );

    let (Some(cx), Some(cy)) = tree_c else {
        return false;
    };
    let (Some(dx), Some(dy)) = tree_d else {
        return false;
    };

    tree_map.contains(&(cx, cy)) && tree_map.contains(&(dx, dy))
}

fn part1(input: &str) -> Result<u64> {
    let forest = parse(input);

    let mut counter = 0;
    for (x, y) in forest.trees {
        for i in (y + 1)..=forest.height {
            if forest.tree_map.contains(&(x, i)) && is_square((x, y), (x, i), &forest.tree_map) {
                counter += 1;
            }
        }
    }
    Ok(counter)
}

fn part2(input: &str) -> Result<u64> {
    let forest = parse(input);

    let mut counter = 0;
    for (x, y) in forest.trees {
        for i in (y + 1)..=forest.height {
            if forest.tree_map.contains(&(x, i)) && is_square((x, y), (x, i), &forest.tree_map) {
                counter += 1;
            }
        }
        for i in 0..x {
            for j in (y + 1)..=forest.height {
                if forest.tree_map.contains(&(i, j))
                    && is_square_rotated((x, y), (i, j), &forest.tree_map)
                {
                    counter += 1;
                }
            }
        }
    }
    Ok(counter)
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
        assert_eq!(part1(&input).unwrap(), 1);
    }

    #[test]
    fn part2_example() {
        let input = aoc::read_input(DAY, true).unwrap();
        assert_eq!(part2(&input).unwrap(), 5);
    }
}
