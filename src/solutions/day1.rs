use itertools::Itertools;

use crate::SolutionError;

pub(crate) fn part1(input: &str) -> Result<String, SolutionError> {
    let nums = parse_input(input)?;
    let count = count_ids(&nums);
    let top_three: u32 = count.iter().rev().take(3).map(|(id, _)| id).product();
    Ok(top_three.to_string())
}

pub(crate) fn part2(input: &str) -> Result<String, SolutionError> {
    let nums = parse_input(input)?;
    let count = count_ids(&nums);
    let bottom_three: u32 = count.iter().take(3).map(|(id, _)| id).product();
    Ok(bottom_three.to_string())
}

fn parse_input(input: &str) -> Result<Vec<u32>, SolutionError> {
    let nums = input
        .lines()
        .map(|line| line.parse::<u32>())
        .collect::<Result<Vec<_>, _>>()?;
    Ok(nums)
}

fn count_ids(nums: &[u32]) -> Vec<(u32, usize)> {
    nums.iter()
        .copied()
        .counts()
        .into_iter()
        .sorted_by_key(|(_, count)| *count)
        .collect()
}
