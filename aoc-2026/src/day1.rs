use crate::prelude::*;

#[aoc_generator(day1)]
fn parse(input: &str) -> Vec<(u64, usize)> {
    input
        .lines()
        .map(|s| {
            s.parse::<u64>().unwrap()
        })
        .fold(HashMap::new(),
            |mut acc, el| {
                *acc.entry(el.clone()).or_insert(0) += 1;
                acc
            })
        .into_iter()
        .collect::<Vec<(u64, usize)>>()
}

#[aoc(day1, part1)]
fn part1(inp: &Vec<(u64, usize)>) -> u64 {
    let mut h = inp.clone();
    h.sort_by(|a, b|
        b.1.cmp(&a.1));
    h[0].0 * h[1].0 * h[2].0
}

#[aoc(day1, part2)]
fn part2(inp: &Vec<(u64, usize)>) -> u64 {
    let mut h = inp.clone();
    h.sort_by(|a, b|
        a.1.cmp(&b.1));
    h[0].0 * h[1].0 * h[2].0
}

