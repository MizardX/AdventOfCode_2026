use crate::Day;
use std::num::ParseIntError;

pub(crate) struct Solution;

impl Day for Solution {
    type Input = Vec<usize>;
    type ParseError = ParseIntError;
    type Answer = usize;
    

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError> {
        input.lines().map(str::parse).collect()
    }

    fn part_one(input: &Self::Input) -> Result<usize, String> {
        let mut counts = [0; 1000];
        for &id in input {
            counts[id] += 1;
        }
        let mut ids = (0..1000).collect::<Vec<usize>>();
        let (_, _, &mut ref top3) = ids.select_nth_unstable_by_key(996, |&id| counts[id]);
        let &[gizmos, contraptions, apparatuses] = top3 else {
            unreachable!()
        };
        Ok(gizmos * contraptions * apparatuses)
    }

    fn part_two(input: &Self::Input) -> Result<usize, String> {
        let mut counts = [0; 1000];
        for &id in input {
            counts[id] += 1;
        }
        let mut ids = (0..1000).collect::<Vec<usize>>();
        let zeros = ids.iter().filter(|&&id| counts[id] == 0).count();
        let low = ids
            .select_nth_unstable_by_key(zeros + 3, |&id| counts[id])
            .0;
        let low = if zeros == 0 {
            low
        } else {
            low.select_nth_unstable_by_key(zeros - 1, |&id| counts[id])
                .2
        };
        let &mut [thingamabobs, thingamajigs, screws] = low else {
            unreachable!()
        };
        Ok(thingamabobs * thingamajigs * screws)
    }
}
