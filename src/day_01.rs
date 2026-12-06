use crate::Day;
use std::num::ParseIntError;

pub struct Solution;

impl Day for Solution {
    type Input = Vec<u16>;
    type ParseError = ParseIntError;
    type Answer1 = u32;
    type Answer2 = u32;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError> {
        input.lines().map(str::parse).collect()
    }

    fn part_one(input: &Self::Input) -> Result<Self::Answer1, String> {
        let mut counts = [0_u32; 1000];
        for &id in input {
            counts[id as usize] += 1;
        }
        let mut ids = (0..1000).collect::<Vec<u16>>();
        let (_, _, &mut ref top3) = ids.select_nth_unstable_by_key(996, |&id| counts[id as usize]);
        let &[gizmos, contraptions, apparatuses] = top3 else {
            unreachable!()
        };
        Ok(gizmos as u32 * contraptions as u32 * apparatuses as u32)
    }

    fn part_two(input: &Self::Input) -> Result<Self::Answer2, String> {
        let mut counts = [0_u16; 1000];
        let mut zeros = 1000;
        for &id in input {
            let count = &mut counts[id as usize];
            *count += 1;
            if *count == 1 {
                zeros -= 1;
            }
        }
        let mut ids = (0..1000).collect::<Vec<u16>>();
        let nonzero = if zeros == 0 {
            &mut ids
        } else {
            let (_, _, nonzero) =
                ids.select_nth_unstable_by_key(zeros - 1, |&id| counts[id as usize]);
            nonzero
        };
        if nonzero.len() < 3 {
            return Err("Not enough unique items".into());
        }
        let (low3, _, _) = nonzero.select_nth_unstable_by_key(3, |&id| counts[id as usize]);
        let &mut [thingamabobs, thingamajigs, screws] = low3 else {
            return Err("Math error".into());
        };
        Ok(thingamabobs as u32 * thingamajigs as u32 * screws as u32)
    }
}
