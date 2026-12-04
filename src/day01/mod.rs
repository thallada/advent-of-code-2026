use std::collections::HashMap;

use color_eyre::Result;
use itertools::Itertools;
use tracing::instrument;

pub const INPUT: &str = include_str!("input/input.txt");

type NumCounts = HashMap<i32, usize>;

fn parse_num_counts(input: &str) -> Result<NumCounts> {
    Ok(input
        .trim()
        .lines()
        .map(str::parse::<i32>)
        .process_results(|nums| nums.counts())?)
}

#[instrument(skip(input))]
pub fn part1(input: &str) -> Result<i32> {
    let num_counts = parse_num_counts(input)?;
    Ok(num_counts
        .into_iter()
        .sorted_by_key(|a| a.1)
        .rev()
        .take(3)
        .map(|(num, _)| num)
        .product())
}

#[instrument(skip(input))]
pub fn part2(input: &str) -> Result<i32> {
    let num_counts = parse_num_counts(input)?;
    Ok(num_counts
        .into_iter()
        .sorted_by_key(|a| a.1)
        .take(3)
        .map(|(num, _)| num)
        .product())
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;

    const TEST_INPUT1: &str = include_str!("input/test1.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(TEST_INPUT1).unwrap(), 186_276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(TEST_INPUT1).unwrap(), 193_050);
    }
}
