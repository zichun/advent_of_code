use crate::prelude::*;

struct Room {
    room: char,
    recur: Grid<char>,
    simple: Grid<char>,
}
impl Room {
    fn from_str(r: &str) -> Self {
        let mut tok = r.split("\n\n");
        let room = tok.next().unwrap().to_owned();
        let len = room.len();
        let room = room.as_bytes()[len - 3] as char;

        let recur = Grid::from_str(tok.next().unwrap()).unwrap();
        let simple = Grid::from_str(tok.next().unwrap()).unwrap();

        Room {
            room,
            recur,
            simple
        }
    }
}

#[aoc_generator(day12)]
fn parse(inp: &str) -> Vec<Room> {
    inp.split("\n\n\n").map(|r| Room::from_str(r)).collect()
}

fn cdir(r: usize, c: usize) -> Direction {
    if r == 0 { Direction::Up }
    else if c == 0 { Direction::Left }
    else if r > c { Direction::Down }
    else { Direction::Right }
}
#[derive(Clone, Default)]
struct Level {
    map: HashMap<char, HashMap<Direction, Vec<(Direction, usize)>>>
}
impl Level {
    fn log(&mut self, room: char, from: Direction, to: Direction, dist: usize) {
        assert!(from != to);
        self.map.entry(room).or_default()
            .entry(from).or_default()
            .push((to, dist));
    }
}
#[aoc(day12, part1)]
fn part1(inp: &[Room]) -> usize {
    let mut level = Level::default();
    for r in inp {
        let croom = r.room;
        let g = &r.simple;
        let (rr, cc) = g.dimensions();

        for (sr, sc) in [(rr / 2, 0), (0, cc/2), (rr - 1, cc/2), (rr / 2, cc - 1)] {
            let mut vis = vec![vec![false; cc]; rr];
            let mut q = VecDeque::new();

            q.push_back((sr, sc, 1));
            vis[sr][sc] = true;

            while !q.is_empty() {
                let (r, c, d) = q.pop_front().unwrap();
                if (r == 0 || c == 0 || r == rr - 1 || c == cc - 1 ) &&
                    (r != sr || c != sc) {
                        println!("{}: {} {}, {} {}, {:?} {:?} - {}", croom, sr, sc, r, c, cdir(sr, sc), cdir(r, c), d);
                        level.log(croom, cdir(sr, sc), cdir(r, c), d)
                    }
                let r = g.reachables(r, c, Direction::iter())
                    .filter(|(r, c)| !vis[*r][*c] && *g.get(*r, *c) != '#').collect::<Vec<_>>();
                r.iter().for_each(|(r, c)| {
                    vis[*r][*c] = true;
                        q.push_back((*r, *c, d + 1));
                    });
            }
        }
    }

    for _ in 0..9 {
        let mut newlevel = Level::default();

        for ro in inp {
            let g = &ro.recur;
            let (rr, cc) = g.dimensions();

            for (sr, sc) in [(rr / 2, 0), (0, cc/2), (rr - 1, cc/2), (rr / 2, cc - 1)] {
                let mut dijk = Dijkstra::<(usize, usize, Direction)>::new();
                dijk.visit((sr, sc, cdir(sr, sc)), 0);
                while let Some(((r, c, dir), d)) = dijk.pop() {
                    let room_char = *g.get(r, c);

                    if (r == 0 && c == cc / 2 || c == 0 && r == rr / 2 ||
                        r == rr - 1  && c == cc/2 || c == cc - 1 && r == rr/2) &&
                        (r != sr || c != sc) {
                            let edir = cdir(r, c);
                            for (newdir, dist) in level.map.entry(room_char).or_default().entry(dir).or_default() {
                                if *newdir == edir {
                                    println!("{}: {:?} {:?} - {}", ro.room, cdir(sr, sc), cdir(r, c), d + *dist);
                                    newlevel.log(ro.room, cdir(sr, sc), edir, d + *dist)
                                }
                            }
                        }

                    for (newdir, dist) in level.map.entry(room_char).or_default().entry(dir).or_default() {
                        if let Some((nr, nc)) = g.coord_with_dir(r, c, *newdir) {
                            dijk.visit((nr, nc, newdir.opp()), d + *dist);
                        }
                    }
                }
            }
        }

        level = newlevel;
    }

    level.map[&'T'][&Direction::Left].iter().filter_map(|(dir, dist)| {
        if *dir == Direction::Right { Some(*dist) } else { None }
    }).next().unwrap() - 1

}
