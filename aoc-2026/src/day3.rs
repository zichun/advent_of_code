use crate::prelude::*;

#[aoc_generator(day3)]
fn parse(input: &str) -> Grid<char> {
    Grid::from_str(input).unwrap()
}

#[aoc(day3, part1)]
fn part1(g: &Grid<char>) -> usize {
    let (rr, cc) = g.dimensions();
    let n = rr.max(cc);

    g.iter()
        .map(|((r, c), &ch)| {
            if ch != '#' {
                return 0;
            }
            (1..n).map(|i| {
                if r + i >= rr || c + i >= cc {
                    return 0;
                }
                if *g.get(r + i, c) == '#' &&
                    *g.get(r, c + i) == '#' &&
                    *g.get(r + i, c + i) == '#' {
                        1
                    } else {
                        0
                    }
            }).sum()
        })
        .sum()
}

#[aoc(day3 part2)]
fn part2(g: &Grid<char>) -> usize {
    let (rr, cc) = g.dimensions();
    let n = rr.max(cc);

    g.iter()
        .map(|((r, c), &ch)| {
            if ch != '#' {
                return 0;
            }
            let mut tr = 0;
            for i in 1..n {
                for j in 0..n {
                    if r + j >= rr || c + i >= cc || r + i >= rr || j > c || r + j + i >= rr || c + i - j >= cc || c + i < j {
                        break;
                    }
                    if *g.get(r + j, c + i) == '#' &&
                        *g.get(r + i, c - j) == '#' &&
                        *g.get(r + j + i, c + i - j) == '#' {
                            tr += 1;
                        }
                }
            }
            tr
        })
        .sum()
}
