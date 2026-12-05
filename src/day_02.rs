use crate::Day;
use std::convert::Infallible;

pub(crate) struct Solution;

const COLORS: [u8; 6] = *b"roygbv";
const COLOR_LOOKUP: [usize; 26] = {
    let mut lookup = [usize::MAX; 26];
    let mut i = 0;
    while i < COLORS.len() {
        lookup[(COLORS[i] - b'a') as usize] = i;
        i += 1;
    }
    lookup
};
const DIST: [usize; 36] = {
    let mut dist = [0; 36];
    let mut i = 0;
    while i < 6 {
        let mut j = 0;
        while j < 6 {
            dist[i * 6 + j] = (j + 11 - i) % 6 + 1;
            j += 1;
        }
        i += 1;
    }
    dist
};

impl Day for Solution {
    type Input = Vec<u8>;
    type ParseError = Infallible;
    type Answer = usize;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError> {
        Ok(input.into_bytes())
    }

    fn part_one(input: &Self::Input) -> Result<usize, String> {
        let mut prev = b'r';
        let mut total = 0;
        for &ch in input {
            if !ch.is_ascii_lowercase() {
                continue;
            }
            let from = COLOR_LOOKUP[(prev - b'a') as usize];
            let to = COLOR_LOOKUP[(ch - b'a') as usize];
            total += DIST[from * 6 + to];
            prev = ch;
        }
        Ok(total)
    }

    fn part_two(input: &Self::Input) -> Result<usize, String> {
        let mut counts = [0; 6];
        for &ch in input {
            if !ch.is_ascii_lowercase() {
                continue;
            }
            let color_index = COLOR_LOOKUP[(ch - b'a') as usize];
            counts[color_index] += 1;
        }
        let mut prev = 0;
        let mut steps = 0;
        for i in [0, 5, 4, 3, 2, 1] {
            let count = counts[i];
            if count > 0 {
                steps += DIST[prev * 6 + i] + 6 * (count - 1);
                prev = i;
            }
        }
        Ok(steps) // > 5819
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_2_example_1() {
        const TEST: &str = "rybryb";
        const EXPECTED: usize = 32;
        let parsed = Solution::parse_input(TEST.to_string()).unwrap();
        let result = Solution::part_two(&parsed).unwrap();
        assert_eq!(result, EXPECTED);
    }

    #[test]
    fn test_part_2_example_2() {
        const TEST: &str = "vrvbvg";
        const EXPECTED: usize = 33;
        let parsed = Solution::parse_input(TEST.to_string()).unwrap();
        let result = Solution::part_two(&parsed).unwrap();
        assert_eq!(result, EXPECTED);
    }

    #[test]
    fn test_part_2_example_3() {
        const TEST: &str = "groovyyoyo";
        const EXPECTED: usize = 55;
        let parsed = Solution::parse_input(TEST.to_string()).unwrap();
        let result = Solution::part_two(&parsed).unwrap();
        assert_eq!(result, EXPECTED);
    }

    #[test]
    fn test_part_2_example_4() {
        const TEST: &str = "roygbvroygbvroygbv";
        const EXPECTED: usize = 103;
        let parsed = Solution::parse_input(TEST.to_string()).unwrap();
        let result = Solution::part_two(&parsed).unwrap();
        assert_eq!(result, EXPECTED);
    }
}
