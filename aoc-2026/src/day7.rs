use crate::prelude::*;

#[derive(Clone)]
enum Edge {
    DeltaFrom(String, i64, i64),
    Btwn(String, String),
    Outside(String, String),
}

#[derive(Default, Clone)]
struct Graph {
    adj: HashMap<String, Vec<Edge>>,
    coord: HashMap<String, (i64, i64)>
}

impl Graph {
    fn add_from(&mut self, from: &str, to: &str, x: i64, y: i64) {
        self.adj.entry(from.to_owned())
            .or_default()
            .push(Edge::DeltaFrom(to.to_owned(), x, y));
        self.adj.entry(to.to_owned())
            .or_default()
            .push(Edge::DeltaFrom(from.to_owned(), -x, -y));
    }
    fn add_between(&mut self, center: &str, one: &str, two: &str) {
        self.adj.entry(center.to_owned()).or_default()
            .push(Edge::Btwn(one.to_owned(), two.to_owned()));
        self.adj.entry(one.to_owned()).or_default()
            .push(Edge::Outside(center.to_owned(), two.to_owned()));
        self.adj.entry(two.to_owned()).or_default()
            .push(Edge::Outside(center.to_owned(), one.to_owned()));
    }
    fn is_at(&mut self, node: &str, x: i64, y: i64) {
        self.coord.insert(node.to_owned(), (x, y));
    }
    fn complete(&mut self) {
        let mut q = VecDeque::new();
        self.coord.iter().for_each(|(k, _v)| {
            q.push_back(k.to_owned());
        });

        // straight forward soln that only works for part 1
        while !q.is_empty() {
            let n = q.pop_front().unwrap();
            let (x, y) = self.coord.get(&n).unwrap().clone();
            for e in self.adj[&n].iter() {
                let e = e.clone();
                match &e {
                    Edge::DeltaFrom(from, dx, dy) => {
                        // to = from + dx/dy
                        if self.coord.insert(from.clone(), (x - dx, y - dy)).is_none() {
                            q.push_back(from.clone());
                        }
                    }
                    Edge::Btwn(a, b) => {
                        // n is btwn a, b
                        if let Some((ax, ay)) = self.coord.get(a).to_owned() {
                            if (self.coord.insert(b.clone(), (x - ax + x, y - ay + y))).is_none() {
                                q.push_back(b.clone());
                            }
                        } else if let Some((bx, by)) = self.coord.get(b).to_owned() {
                            if (self.coord.insert(a.clone(), (x - bx + x, y - by + y))).is_none() {
                                q.push_back(a.clone());
                            }
                        }
                    }
                    Edge::Outside(a, b) => {
                        // n .. a .. b
                        if let Some((ax, ay)) = self.coord.get(a).to_owned() {
                            if (self.coord.insert(b.clone(), (ax - x + ax, ay - y + ay))).is_none() {
                                q.push_back(b.clone());
                            }
                        } else if let Some((bx, by)) = self.coord.get(b).to_owned() {
                            if (self.coord.insert(a.clone(), ((x + bx) / 2, (y + by) / 2))).is_none() {
                                q.push_back(a.clone());
                            }
                        }
                    }
                }
            }
        }

        // part 2

        let mut cnter = 0;
        let mut ind_map = HashMap::new();
        let mut row = 0;

        let mut mat = Matrix::new(560, 560, vec![0 as f64; 560 * 560]);
        let mut xmat = Matrix::new(560, 1, vec![0 as f64; 560]);
        let mut ymat = Matrix::new(560, 1, vec![0 as f64; 560]);

        fn ins(k: &str, ind_map: &mut HashMap<String, usize>, cnter: &mut usize) -> usize {
            let kcnter = *ind_map.entry(k.to_string()).or_insert(*cnter);
            if kcnter == *cnter {
                *cnter += 1;
            }
            kcnter
        }
        self.adj.iter().for_each(|(k, v)| {
            if !self.coord.contains_key(k) {
                let kcnter = ins(k, &mut ind_map, &mut cnter);

                for e in v {
                    match e {
                        Edge::DeltaFrom(from, dx, dy) => {
                            // k - from == dx/dyfsdaf
                            assert!(!self.coord.contains_key(from));
                            let acnter = ins(from, &mut ind_map, &mut cnter);
                            mat.set(row, kcnter, 1.0);
                            mat.set(row, acnter, -1.0);
                            xmat.set(row, 0, *dx as f64);
                            ymat.set(row, 0, *dy as f64);
                            row += 1;
                        },
                        Edge::Btwn(a, b) => {
                            // 2k - a - b = 0
                            if let Some((ax, ay)) = self.coord.get(a) {
                                assert!(!self.coord.contains_key(b));
                                let bcnter = ins(b, &mut ind_map, &mut cnter);
                                mat.set(row, kcnter, 2.0);
                                mat.set(row, bcnter, -1.0);
                                xmat.set(row, 0, *ax as f64);
                                ymat.set(row, 0, *ay as f64);
                            } else if let Some((bx, by)) = self.coord.get(b) {
                                assert!(!self.coord.contains_key(a));
                                let acnter = ins(a, &mut ind_map, &mut cnter);
                                mat.set(row, kcnter, 2.0);
                                mat.set(row, acnter, -1.0);
                                xmat.set(row, 0, *bx as f64);
                                ymat.set(row, 0, *by as f64);
                            } else {
                                let acnter = ins(a, &mut ind_map, &mut cnter);
                                let bcnter = ins(b, &mut ind_map, &mut cnter);
                                mat.set(row, kcnter, 2.0);
                                mat.set(row, acnter, -1.0);
                                mat.set(row, bcnter, -1.0);
                                xmat.set(row, 0, 0.0);
                                ymat.set(row, 0, 0.0);
                            }
                            row += 1;
                        }
                        Edge::Outside(a, b) => {
                            // 2a - k - b = 0
                            if let Some((ax, ay)) = self.coord.get(a) {
                                // k + b == 2a
                                assert!(!self.coord.contains_key(b));
                                let bcnter = ins(b, &mut ind_map, &mut cnter);
                                mat.set(row, kcnter, 1.0);
                                mat.set(row, bcnter, 1.0);
                                xmat.set(row, 0, *ax as f64 * 2.0);
                                ymat.set(row, 0, *ay as f64 * 2.0);
                            } else if let Some((bx, by)) = self.coord.get(b) {
                                // 2a - k = b
                                assert!(!self.coord.contains_key(a));
                                let acnter = ins(a, &mut ind_map, &mut cnter);
                                mat.set(row, kcnter, -1.0);
                                mat.set(row, acnter, 2.0);
                                xmat.set(row, 0, *bx as f64);
                                ymat.set(row, 0, *by as f64);
                            } else {
                                let acnter = ins(a, &mut ind_map, &mut cnter);
                                let bcnter = ins(b, &mut ind_map, &mut cnter);
                                mat.set(row, kcnter, -1.0);
                                mat.set(row, acnter, 2.0);
                                mat.set(row, bcnter, -1.0);
                                xmat.set(row, 0, 0.0);
                                ymat.set(row, 0, 0.0);
                            }
                            row += 1;
                        }
                    }
                }
            }
        });
        //        let pinv = mat.pseudoinverse();
        let xs = mat.solve_partial(&xmat);
        let ys = mat.solve_partial(&ymat);
        ind_map.iter().for_each(|(s, ind)| {
            if s == "X" {
                if let Some(x) = &xs.0[*ind] {
                    self.coord.insert(s.to_owned(), (x[0].clone() as i64, ys.0[*ind].as_ref().unwrap()[0].clone() as i64));
                }
            }
        });
//        println!("{:?}", xs);
//        let ys = mat.solve(&ymat).unwrap();
//        println!("{:?} {:?}", xs, ys);
//        let xs = pinv.multiply(&xmat);
//        let ys = pinv.multiply(&ymat);
    }
}

#[aoc_generator(day7)]
fn parse(inp: &str) -> Graph {
    let mut g = Graph::default();

    inp.lines()
        .for_each(|l| {
            let re = Regex::new(r"([A-Z]+) is ([\+-][0-9]+),([\+-][0-9]+) from ([A-Z]+)").unwrap();
            if let Some(c) = re.captures(l) {
                g.add_from(&c[1], &c[4], c[2].parse().unwrap(), c[3].parse().unwrap());
                return;
            }

            let re = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
            if let Some(c) = re.captures(l) {
                g.add_between(&c[1], &c[2], &c[3]);
                return;
            }

            let re = Regex::new(r"([A-Z]+) is at ([0-9]+),([0-9]+)").unwrap();
            if let Some(c) = re.captures(l) {
                g.is_at(&c[1], c[2].parse().unwrap(), c[3].parse().unwrap());
                return;
            }

        });
    g.complete();
    g
}

#[aoc(day7, part1)]
fn part1(g: &Graph) -> String {
    let (x, y) = g.coord.get("SHOVEL").unwrap();
    format!("{},{}", x, y)
}

#[aoc(day7, part2)]
fn part2(g: &Graph) -> String {
    let (x, y) = g.coord.get("X").unwrap();
    format!("{},{}", x, y)
}
