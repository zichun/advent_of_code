use crate::prelude::*;

#[aoc_generator(day6)]
fn parse(inp: &str) -> Graph<usize> {
    let mut g = Graph::new();
    inp.lines().for_each(|l| {
        let mut tok = l.split("-");
        let from: usize = tok.next_token();
        let to = tok.next_token::<String>();
        to.split(",").for_each(|t| {
            let to = t.parse::<usize>().unwrap();
            g.add_edge(from, to);
            g.add_edge(to, from);
        });
    });
    g
}

#[aoc(day6, part1)]
fn part1(g: &Graph<usize>) -> usize {
    let mut g = g.clone();

    let mut q = g.vertices.iter()
        .filter(|&v| g.in_degree.get(v).unwrap() == &2)
        .map(|v| v.to_owned())
        .collect::<VecDeque<_>>();
    let mut vis = HashSet::new();
    q.iter().for_each(|&v| {
        vis.insert(v);
    });

    let mut last = 0;
    while !q.is_empty() {
        let v = q.pop_front().unwrap();
        g.adj_list.get(&v).unwrap().iter().filter(|&vn| g.in_degree.get(vn).unwrap() == &3)
            .for_each(|vn| {
                if !vis.contains(vn) {
                    vis.insert(*vn);
                    q.push_back(*vn);
                }
            });
        last = v;
        g.remove_vertex(&v);
    }

    last
}

fn find_intersection(c: usize, n0: usize, n1: usize, g: &Graph<usize>, co: &mut HashMap<usize, (usize, usize)>) -> Vec<(usize, usize, usize)>{
    let (c_r, c_c) = co[&c];
    let (n0_r, n0_c) = co[&n0];
    let (n1_r, n1_c) = co[&n1];

    let n0_out = g.adj_list[&n0].iter().filter(|&n| if let Some((rr, cc)) = co.get(n) {
        *rr >= n0_r && *cc >= n0_c
    } else {
        true
    }).copied().collect::<Vec<_>>();
    let n1_out = g.adj_list[&n1].iter().filter(|&n| if let Some((rr, cc)) = co.get(n) {
        *rr >= n1_r && *cc >= n1_c
    } else {
        true
    }).copied().collect::<Vec<_>>();
    let inter = n0_out.iter().filter(|&n| n1_out.contains(n)).copied().next().unwrap();
    let n0_out = n0_out.iter().filter(|&&n| n != inter).copied().next();
    let n1_out = n1_out.iter().filter(|&&n| n != inter).copied().next();


    let mut tr = Vec::new();
    co.insert(inter, (n0_r.max(n1_r), n0_c.max(n1_c)));
    if let Some(n0_out) = n0_out {
        co.insert(n0_out, (n0_r + n0_r - c_r, n0_c + n0_c - c_c));
        tr.push((n0, n0_out, inter));
    }
    if let Some(n1_out) = n1_out {
        co.insert(n1_out, (n1_r + n1_r - c_r, n1_c + n1_c - c_c));
        tr.push((n1, inter, n1_out));
    }
    tr
}

#[aoc(day6, part2)]
fn part2(g: &Graph<usize>) -> String {
    let corners = g.vertices.iter()
        .filter(|&v| g.in_degree.get(v).unwrap() == &2)
        .collect::<Vec<_>>();
    for &corner in corners {
        let mut co = HashMap::<usize, (usize, usize)>::new();

        let mut q = VecDeque::new();
        let mut nxt = g.adj_list[&corner].iter();
        let mut vis = HashSet::new();
        let (n0, n1) = (nxt.next().unwrap(), nxt.next().unwrap());
        vis.insert(corner);
        co.insert(corner, (0, 0));
        co.insert(*n0, (1, 0));
        co.insert(*n1, (0, 1));

        q.push_back((corner, *n0, *n1));
        while !q.is_empty() {
            let (c, n0, n1) = q.pop_front().unwrap();
            for trip in find_intersection(c, n0, n1, &g, &mut co) {
                if !vis.contains(&trip.0) {
                    vis.insert(trip.0);
                    q.push_back(trip);
                }
            }
        }

        // map coordinates
        let mut coord = vec![(0,0), (47, 30), (29, 59), (56, 35)];
        let mut aligned = true;
        for i in 1..3 {
            let a = *co.get(&i).unwrap();
            let b = *co.get(&(i + 1)).unwrap();
            if (coord[i + 1].0 > coord[i].0) != (b.0 > a.0) ||
                (coord[i + 1].1 > coord[i].1) != (b.1 > a.1) {
                    aligned = false;
                    break;
                }
        }
        if aligned {
            let one = *co.get(&1).unwrap();
            let two = *co.get(&2).unwrap();
            let target = *co.get(&2026).unwrap();

            let targetx = (coord[2].0 - coord[1].0) / (two.0 - one.0) * (target.0 - one.0) + coord[1].0;
            let targety = (coord[2].1 - coord[1].1) / (two.1 - one.1) * (target.1 - one.1) + coord[1].1;
            return format!("{},{}", targetx, targety);
        }
    }

    unreachable!()
}
