use crate::prelude::*;

#[aoc_generator(day4)]
fn parse(input: &str) -> Vec<String> {
    input.lines().map(|s| s.to_owned()).collect()
}

fn solve(inp: &str) -> usize {
    let chars: Vec<char> = inp.chars().collect();

    (1..=chars.len())
        .find(|&p| {
            (0..p).all(|offset| {
                let mut col = chars[offset..].iter().step_by(p).filter(|&&c| c != '?');
                col.next().is_none_or(|&first| col.all(|&c| c == first))
            })
        })
        .unwrap_or(0)
}

#[aoc(day4, part1)]
fn part1(inp: &[String]) -> usize {
    inp.iter().map(|s| solve(s)).sum()
}

#[aoc(day4, part2)]
fn part2(inp: &[String]) -> usize {
    solve(&inp.join(""))
}
