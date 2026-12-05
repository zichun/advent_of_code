use crate::prelude::*;

enum Button {
    App(u64),
    Mul(u64),
    Div(u64),
    Rep(u64, u64),
    Oct,
    Bksp
}

#[aoc_generator(day5)]
fn parse(input: &str) -> Vec<Button> {
    input.split(" ")
        .map(|s| {
            let slice = &s[1..s.len() - 1];
            if slice == "oct" {
                Button::Oct
            } else if slice == "bksp" {
                Button::Bksp
            } else if slice.chars().nth(0).unwrap() == '*' {
                Button::Mul(slice[1..].parse::<u64>().unwrap())
            } else if slice.chars().nth(0).unwrap() == '/' {
                Button::Div(slice[1..].parse::<u64>().unwrap())
            } else if slice.len() == 1 {
                Button::App(slice.parse::<u64>().unwrap())
            } else {
                Button::Rep(slice.chars().nth(0).unwrap() as u64 - '0' as u64, slice.chars().nth(3).unwrap() as u64 - '0' as u64)
            }
        })
        .collect()
}

#[derive(Debug, Clone, Copy)]
struct Val(u64);

impl Val {
    fn apply(&mut self, button: &Button) {
        match button {
            Button::App(x) => {
                if self.0 * 10 + x < 10000 {
                    self.0 = self.0 * 10 + x;
                }
            },
            Button::Mul(x) => {
                if self.0 * x < 10000 {
                    self.0 = self.0 * x;
                }
            },
            Button::Div(x) => {
                self.0 = self.0 / x;
            }
            Button::Rep(f, t) => {
                if *f == 0 && self.0 == 0 {
                    self.0 = *t;
                    return;
                }

                let mut new = Vec::new();
                while self.0 > 0 {
                    new.push(self.0 % 10);
                    self.0 /= 10;
                }
                new.reverse();
                self.0 = new.iter().fold(0, |acc, a| {
                    acc * 10 + if a == f { t } else { a }
                });
            },
            Button::Oct => {
                let mut new = Vec::new();
                let old = self.0;
                while self.0 > 0 {
                    new.push(self.0 % 8);
                    self.0 /= 8;
                }
                new.reverse();
                let new = new.iter().fold(0, |acc, a| {
                    acc * 10 + a
                });
                self.0 = if new < 10000 { new } else { old };
            }
            Button::Bksp => {
                self.0 /= 10;
            }
        }
    }
}

fn permu(dep: usize, cur: Val, inp: &Vec<Button>, set: &mut HashSet<u64>, memo: bool) {
    if memo && set.contains(&cur.0) {
        return;
    }
    set.insert(cur.0);

    if dep == 0 {
        return;
    }

    inp.iter().for_each(|but| {
        let mut nxt = cur.clone();
        nxt.apply(but);
        permu(dep - 1, nxt, inp, set, memo);
    });
}

#[aoc(day5, part1)]
fn part1(inp: &Vec<Button>) -> u64 {
    let v = Val(0);
    let mut set = HashSet::new();
    permu(3, v, inp, &mut set, false);
    set.iter().sum()
}

#[aoc(day5, part2)]
fn part2(inp: &Vec<Button>) -> u64 {
    let v = Val(0);
    let mut set = HashSet::new();
    permu(10000, v, inp, &mut set, true);
    set.iter().sum()
}
