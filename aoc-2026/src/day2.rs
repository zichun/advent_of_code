use crate::prelude::*;

#[aoc_generator(day2)]
fn parse(input: &str) -> Vec<char> {
    input.chars().collect()
}

const PAT: &'static str = "roygbv";

#[aoc(day2, part1)]
fn part1(inp: &[char]) -> usize {
    let mut indices: Vec<usize> = (1..=PAT.len()).collect();
    let mut cur_ind  = 0;

    for c in inp.iter() {
        let nxt_ind = PAT.chars().position(|pc| &pc == c).unwrap();
        if nxt_ind > cur_ind {
            for i in cur_ind..nxt_ind {
                indices[i] += PAT.len();
            }
        } else {
            for i in 0..nxt_ind {
                indices[i] += PAT.len();
            }
            for i in cur_ind..indices.len() {
                indices[i] += PAT.len();
            }
        }
        cur_ind = nxt_ind;
    }
    indices[cur_ind] - 1
}

#[aoc(day2, part2)]
fn part2(inp: &[char]) -> usize {
    const GREED: &'static str = "rvbgyo";
    let mut v = Vec::new();
    GREED.chars().for_each(|c| {
        for _ in 0..inp.iter().filter(|ic| **ic == c).count() {
            v.push(c)
        }
    });
    part1(&v)
}
