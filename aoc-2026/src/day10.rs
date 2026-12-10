use crate::prelude::*;

#[aoc_generator(day10)]
fn parse(inp: &str) -> Vec<Grid<char>> {
    inp.split("\n\n")
        .map(|s| {
            Grid::from_str(s).unwrap()
        }).collect::<Vec<_>>()
}

fn solve_p1(g: &Grid<char>) -> u64 {
    let (R, C) = g.dimensions();
    g.iter().filter(|&(_coord, c)| {
        *c == '@'
    }).map(|((r, c), _)| {
        let mut q = VecDeque::new();
        let mut vis = vec![vec![false; C + 1]; R + 1];
        q.push_back((r, c, 0));
        vis[r][c] = true;

        while !q.is_empty() {
            let (r, c, d) = q.pop_front().unwrap();
            if *g.get(r, c) == 'S' {
                return d;
            }
            g.reachables(r, c, Direction::iter()).for_each(|(r, c)| {
                if *g.get(r, c) != '#' && !vis[r][c] {
                    vis[r][c] = true;
                    q.push_back((r, c, d + 1));
                }
            });
        }
        0
    }).sum()
}

fn solve_p2(g: &Grid<char>) -> u64 {
    let starts = g.iter().filter(|&(_coord, c)| {
        *c == '@'
    }).map(|(coord, _)| coord).collect::<Vec<_>>();

    let mut q = VecDeque::new();
    let mut vis = HashSet::new();

    q.push_back((starts.clone(), 0));
    vis.insert(starts);

    while !q.is_empty() {
        let (coords, d) = q.pop_front().unwrap();
        if coords.iter().filter(|(r, c)| *g.get(*r, *c) != 'S').count() == 0 {
            return d;
        }
        Direction::iter().for_each(|dir| {
            let newc = coords.iter().map(|&(r, c)| {
                let (rr, cc) = g.coord_with_dir(r, c, dir).unwrap();
                if *g.get(rr, cc) == '#' {
                    (r, c)
                } else {
                    (rr, cc)
                }
            }).collect::<Vec<_>>();
            if !vis.contains(&newc) {
                vis.insert(newc.clone());
                q.push_back((newc, d + 1));
            }
        });
    }
    0
}

#[aoc(day10, part1)]
fn part1(inp: &[Grid<char>]) -> u64 {
    inp.iter()
        .map(|g| solve_p1(g))
        .product()
}

#[aoc(day10, part2)]
fn part2(inp: &[Grid<char>]) -> u64 {
    inp.iter()
        .map(|g| solve_p2(g))
        .product()
}
