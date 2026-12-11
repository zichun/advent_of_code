use crate::prelude::*;

type Range = (i64, i64); // inclusive [start, end]

enum Predicate {
    None,
    LessThan(i64),
    MoreThan(i64),
}

impl Predicate {
    fn eval(&self, acc: i64) -> bool {
        match *self {
            Predicate::None => true,
            Predicate::LessThan(x) => acc < x,
            Predicate::MoreThan(x) => acc > x,
        }
    }

    /// Intersects `range` with values where this predicate is true.
    fn filter_true(&self, (l, r): Range) -> Option<Range> {
        let (l, r) = match *self {
            Predicate::None => (l, r),
            Predicate::LessThan(x) => (l, r.min(x - 1)),
            Predicate::MoreThan(x) => (l.max(x + 1), r),
        };
        (l <= r).then_some((l, r))
    }

    /// Intersects `range` with values where this predicate is false.
    fn filter_false(&self, (l, r): Range) -> Option<Range> {
        let (l, r) = match *self {
            Predicate::None => return None,
            Predicate::LessThan(x) => (l.max(x), r),
            Predicate::MoreThan(x) => (l, r.min(x)),
        };
        (l <= r).then_some((l, r))
    }
}

enum Op {
    AccAdd(i64),
    MinusAcc(i64),
}

impl Op {
    fn eval(&self, acc: i64) -> i64 {
        match *self {
            Op::AccAdd(x) => acc + x,
            Op::MinusAcc(x) => x - acc,
        }
    }

    fn invert_range(&self, (l, r): Range) -> Range {
        match *self {
            Op::AccAdd(x) => (l - x, r - x),
            Op::MinusAcc(x) => (x - r, x - l),
        }
    }
}

struct Instruction {
    op: Op,
    predicate: Predicate,
}

impl Instruction {
    fn eval(&self, acc: i64) -> i64 {
        if self.predicate.eval(acc) {
            self.op.eval(acc)
        } else {
            acc
        }
    }

    fn invert_range(&self, target: Range) -> impl Iterator<Item = Range> {
        let unchanged = self.predicate.filter_false(target);
        let transformed = self.predicate.filter_true(self.op.invert_range(target));
        unchanged.into_iter().chain(transformed)
    }
}

fn merge_ranges(mut ranges: Vec<Range>) -> Vec<Range> {
    ranges.sort_unstable();
    let mut merged: Vec<Range> = Vec::new();
    for (l, r) in ranges {
        if let Some(last) = merged.last_mut() {
            if last.1 + 1 >= l {
                last.1 = last.1.max(r);
                continue;
            }
        }
        merged.push((l, r));
    }
    merged
}

#[aoc_generator(day11)]
fn parse(inp: &str) -> Vec<Instruction> {
    inp.lines()
        .map(|l| {
            let (assign, cond) = l.split_once(" if ").map_or((l, None), |(a, c)| (a, Some(c)));
            let (_, expr) = assign.split_once(" = ").unwrap();

            let predicate = match cond {
                None => Predicate::None,
                Some(p) => {
                    if let Some((_, val)) = p.split_once(" < ") {
                        Predicate::LessThan(val.parse().unwrap())
                    } else {
                        let (_, val) = p.split_once(" > ").unwrap();
                        Predicate::MoreThan(val.parse().unwrap())
                    }
                }
            };

            let op = if let Some((_, val)) = expr.split_once(" + ") {
                Op::AccAdd(val.parse().unwrap())
            } else {
                let (val, _) = expr.split_once(" - ").unwrap();
                Op::MinusAcc(val.parse().unwrap())
            };

            Instruction { op, predicate }
        })
        .collect()
}

#[aoc(day11, part1)]
fn part1(inp: &[Instruction]) -> i64 {
    inp.iter().fold(2026, |acc, ins| ins.eval(acc))
}

#[aoc(day11, part2)]
fn part2(inp: &[Instruction]) -> i64 {
    let mut targets = vec![(2026, 2026)];

    for ins in inp.iter().rev() {
        let nxt_targets = targets
            .into_iter()
            .flat_map(|r| ins.invert_range(r))
            .collect();
        targets = merge_ranges(nxt_targets);
    }

    targets.iter().map(|(a, b)| b + 1 - a).sum()
}
