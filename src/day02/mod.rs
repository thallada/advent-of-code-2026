use std::str::FromStr;

use color_eyre::Result;
use tracing::{debug, instrument};

pub const INPUT: &str = include_str!("input/input.txt");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Color {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

#[derive(Debug)]
struct Program {
    sequence: Vec<Color>,
}

impl TryFrom<char> for Color {
    type Error = color_eyre::Report;

    fn try_from(c: char) -> Result<Self> {
        match c {
            'r' => Ok(Self::R),
            'o' => Ok(Self::O),
            'y' => Ok(Self::Y),
            'g' => Ok(Self::G),
            'b' => Ok(Self::B),
            'v' => Ok(Self::V),
            _ => Err(color_eyre::eyre::eyre!("Invalid color: {c}")),
        }
    }
}

impl FromStr for Program {
    type Err = color_eyre::Report;

    fn from_str(s: &str) -> Result<Self> {
        let sequence = s
            .trim()
            .chars()
            .map(Color::try_from)
            .collect::<Result<Vec<_>>>()?;
        Ok(Self { sequence })
    }
}

impl Program {
    pub fn count_moves(self, start: Color) -> i32 {
        let mut cur = start as u8;
        let mut moves: i32 = 0;
        for color in self.sequence {
            let color = color as u8;
            let mut m = (color.cast_signed() - cur.cast_signed()).rem_euclid(6);
            if m == 0 {
                m = 6;
            }
            moves += i32::from(m);
            cur = color;
            debug!(color, m, moves);
        }
        moves
    }
}

#[instrument(skip(input))]
pub fn part1(input: &str) -> Result<i32> {
    let program = input
        .trim()
        .lines()
        .next()
        .ok_or_else(|| color_eyre::eyre::eyre!("Input is empty"))?
        .parse::<Program>()?;

    Ok(program.count_moves(Color::R))
}

#[instrument(skip(input))]
pub fn part2(input: &str) -> Result<i32> {
    let mut program = input
        .trim()
        .lines()
        .next()
        .ok_or_else(|| color_eyre::eyre::eyre!("Input is empty"))?
        .parse::<Program>()?;
    program.sequence.sort_by_key(|c| {
        if c == &Color::R {
            *c as u8
        } else {
            6 - (*c as u8)
        }
    });

    Ok(program.count_moves(Color::R))
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;

    const TEST_INPUT1: &str = include_str!("input/test1.txt");
    const TEST_INPUT2: &str = include_str!("input/test2.txt");
    const TEST_INPUT3: &str = include_str!("input/test3.txt");
    const TEST_INPUT4: &str = include_str!("input/test4.txt");
    const TEST_INPUT5: &str = include_str!("input/test5.txt");
    const TEST_INPUT6: &str = include_str!("input/test6.txt");
    const TEST_INPUT7: &str = include_str!("input/test7.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(TEST_INPUT1).unwrap(), 16);
        assert_eq!(part1(TEST_INPUT2).unwrap(), 11);
        assert_eq!(part1(TEST_INPUT3).unwrap(), 30);
        assert_eq!(part1(TEST_INPUT4).unwrap(), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(TEST_INPUT5).unwrap(), 33);
        assert_eq!(part2(TEST_INPUT6).unwrap(), 55);
        assert_eq!(part2(TEST_INPUT7).unwrap(), 103);
    }
}
