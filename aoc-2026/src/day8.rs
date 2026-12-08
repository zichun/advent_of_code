use crate::prelude::*;

#[aoc_generator(day8)]
fn parse(inp: &str) -> (String, usize, usize) {
    let mut tok = inp.lines();
    let seed = tok.next().unwrap().split(": ").skip(1).next().unwrap().to_owned();
    let start = tok.next().unwrap().split(": ").skip(1).next().unwrap().parse().unwrap();
    let len = tok.next().unwrap().split(": ").skip(1).next().unwrap().parse().unwrap();

    (seed, start, len)
}
fn inverse_tri(n: usize) -> usize {
    (((8.0 * n as f64 + 1.0).powf(0.5)  - 1.0) / 2.0).floor() as usize + 1
}

fn get(seed: &str, n: usize) -> char {
    fn f(seed: &str, n: usize) -> usize {
        let k = n - seed.len();
        let tri_ind = inverse_tri(k);
        let tri_right = (tri_ind * (tri_ind + 1)) / 2 - 1;
        tri_right - k + tri_ind - 1
    }

    if n < seed.len() {
        seed.chars().nth(n).unwrap()
    } else {
        get(seed, f(seed, n))
    }
}

#[aoc(day8, part1)]
fn part1(g: &(String, usize, usize)) -> String {
    let mut tr = String::new();
    for i in (g.1 - 1)..(g.1 - 1 + g.2) {
        tr.push(get(&g.0, i));
    }
    tr
}

#[aoc(day8, part2)]
fn part2(g: &(String, usize, usize)) -> String {
    let mut tr = String::new();
    let s = 100000000000000;
    for i in (s + g.1 - 1)..(s + g.1 - 1 + g.2) {
        tr.push(get(&g.0, i));
    }
    tr
}
