use crate::prelude::*;
use enum_iterator::*;

#[aoc_generator(day9)]
fn parse(inp: &str) -> Grid<char> {
    let mut g = Grid::from_str(inp).unwrap();
    loop {
        let v = g.iter().filter_map(|((r, c), ch)| {
            if *ch != '.' {
                return None;
            }
            let must = get_must(&g, r, c);
            let f = if must.len() == 2 {
                vec![Trace::from_dirs(must)]
            } else {
                all::<Trace>().filter(|t| {
                    t.dirs().iter().all(|dir| {
                        if let Some((r1, c1)) = g.coord_with_dir(r, c, *dir) {
                            let ch = *g.get(r1, c1);
                            if ch == '.' {
                                true
                            } else if ch == '#' {
                                false
                            } else {
                                Trace::from_ch(ch).unwrap().dirs().iter().any(|&dir2| dir.opp() == dir2)
                            }
                        } else {
                            false
                        }
                    })
                }).collect::<Vec<_>>()
            };

            if f.len() == 1 {
                Some((r, c, f[0].to_char()))
            } else {
                None
            }
        }).collect::<Vec<_>>();
        v.iter().for_each(|&(r, c, trace)| {
            g.set(r, c, trace);
        });
        if v.len() == 0 {
            break;
        }
    }
    g
}

#[derive(Copy, Clone, Debug, PartialEq, Sequence)]
enum Trace {
    NS,
    EW,
    SE,
    SW,
    NE,
    NW,
}
impl Trace {
    fn cost(&self) -> u64 {
        match self {
            Trace::NS => 2,
            Trace::EW => 3,
            Trace::SE => 5,
            Trace::SW => 7,
            Trace::NE => 11,
            Trace::NW => 13,
        }
    }
    fn from_ch(ch: char) -> Option<Self> {
        match ch {
            '|' => Some(Trace::NS),
            '-' => Some(Trace::EW),
            'F' => Some(Trace::SE),
            '7' => Some(Trace::SW),
            'L' => Some(Trace::NE),
            'J' => Some(Trace::NW),
            _ => None,
        }
    }
    fn to_char(&self) -> char {
        match self {
            Trace::NS => '|',
            Trace::EW => '-',
            Trace::SE => 'F',
            Trace::SW => '7',
            Trace::NE => 'L',
            Trace::NW => 'J',
        }
    }
    fn dirs(&self) -> [Direction;2] {
        match self {
            Trace::NS => [Direction::Up, Direction::Down],
            Trace::EW => [Direction::Right, Direction::Left],
            Trace::SE => [Direction::Right, Direction::Down],
            Trace::SW => [Direction::Down, Direction::Left],
            Trace::NE => [Direction::Up, Direction::Right],
            Trace::NW => [Direction::Up, Direction::Left],
       }
    }
    fn from_dirs(v: Vec<Direction>) -> Self {
        assert!(v.len() == 2);
        all::<Self>().find(|t| {
            let d = t.dirs();
            d[0] == v[0] && d[1] == v[1]
        }).unwrap()
    }
}

fn cost(g: &Grid<char>) -> u64 {
    g.iter().map(|((r, c), ch)| {
        let fact = (1 + r + c * 1000) as u64;
        if *ch != '.' && *ch != '#' {
            Trace::from_ch(*ch).unwrap().cost() * fact
        } else {
            0
        }
    }).sum()
}

#[aoc(day9, part1)]
fn part1(g: &Grid<char>) -> u64 {
    cost(g)
}

fn get_must(g: &Grid<char>, r: usize, c: usize) -> Vec<Direction> {
    Direction::iter().filter(|dir| {
        if let Some((r1, c1)) = g.coord_with_dir(r, c, *dir) {
            let ch = *g.get(r1, c1);
            if let Some(t) = Trace::from_ch(ch) {
                return t.dirs().iter().any(|&dir2| dir.opp() == dir2)
            }
        }
        false
    }).collect::<Vec<_>>()
}
fn get_cango(g: &Grid<char>, r: usize, c: usize) -> Vec<Direction> {
    Direction::iter().filter(|dir| {
        if let Some((r1, c1)) = g.coord_with_dir(r, c, *dir) {
            let ch = *g.get(r1, c1);
            if ch == '.' {
                return true;
            } else if let Some(t) = Trace::from_ch(ch) {
                return t.dirs().iter().any(|&dir2| dir.opp() == dir2);
            }
        }
        false
    }).collect::<Vec<_>>()
}
fn allow(g: &Grid<char>, r: usize, c: usize) -> bool {
    !g.reachables(r, c, Direction::iter())
        .filter(|&(r, c)| {
            *g.get(r, c) == '.'
        })
        .any(|(r, c)| {
            get_must(g, r, c).len() >= 3 || get_cango(g, r, c).len() < 2
        })
}
fn dfs(g: &mut Grid<char>, vis: &mut Vec<Vec<bool>>, r: usize, c: usize, fr: usize, fc: usize, cnt: usize) -> bool {
    if cnt == 1 {
        return true;
    }

    let ch = *g.get(r, c);
    assert!(ch != '#');

    if let Some(t) = Trace::from_ch(ch) {
        let dir = t.dirs().iter().find(|dir|
            g.coord_with_dir(r, c, **dir).unwrap() != (fr, fc)).unwrap().clone();
        let (nr, nc) = g.coord_with_dir(r, c, dir).unwrap();
        if vis[nr][nc] {
            return false;
        }
        return dfs(g, vis, nr, nc, r, c, cnt - 1);
    }

    let must = get_must(g, r, c);
    if must.len() == 3 {
        return false;
    }
    let cand = if must.len() == 2 {
        vec![Trace::from_dirs(must)]
    } else {
        all::<Trace>().filter(|t| {
            (must.len() == 0 || t.dirs().contains(&must[0])) &&
            t.dirs().iter().any(|dir| {
                if let Some((r1, c1)) = g.coord_with_dir(r, c, *dir) && (r1, c1) == (fr, fc) {
                    true
                } else {
                    false
                }
            }) &&
                t.dirs().iter().all(|dir| {
                    if let Some((r1, c1)) = g.coord_with_dir(r, c, *dir) {
                        let ch = *g.get(r1, c1);
                        if ch == '.' {
                            true
                        } else if ch == '#' {
                            false
                        } else {
                            Trace::from_ch(ch).unwrap().dirs().iter().any(|&dir2| dir.opp() == dir2)
                        }
                    } else {
                        false
                    }
                })
        }).collect::<Vec<_>>()
    };

    for t in cand {
        let dir = t.dirs().iter().find(|dir|
            g.coord_with_dir(r, c, **dir).unwrap() != (fr, fc)).unwrap().clone();
        let (nr, nc) = g.coord_with_dir(r, c, dir).unwrap();
        if !vis[nr][nc] {
            vis[nr][nc] = true;

            g.set(r, c, t.to_char());
            if allow(g, r, c) && dfs(g, vis, nr, nc, r, c, cnt - 1) {
                return true;
            }
            g.set(r, c, '.');
            vis[nr][nc] = false;
        }
    }

    false
}

#[aoc(day9, part2)]
fn part2(g: &Grid<char>) -> u64 {
    let mut g = g.clone();
    let (rr, cc) = g.dimensions();
    let mut vis = vec![vec![false; cc]; rr];
    let cnt = g.iter().filter(|(_, ch)| **ch != '#').count();

    dfs(&mut g, &mut vis, 0, 0, 0, 0, cnt);
    g.print();
    cost(&g)
}
