use std::ops::Range;

fn main()
{
    let input = include_str!("../input.txt").lines().map(Inst::parse).collect::<Vec<Inst>>();
    println!("{}", input.iter().fold(2026, |acc, inst| inst.run(acc)));

    let mut ranges = vec![2026 .. 2027];
    for inst in input.iter().rev()
    {
        ranges = ranges.into_iter().flat_map(|r| inst.split_range(r)).filter(|r| !r.is_empty()).collect();
        ranges.sort_unstable_by_key(|r| r.start);
        ranges.dedup_by(|r, s|
        {
            let merge = r.start <= s.end;
            if merge { s.end = s.end.max(r.end) }
            merge
        });
    }
    println!("{}", ranges.iter().map(|r| r.end - r.start).sum::<i64>());
}

#[derive(Copy, Clone)]
struct Inst
{
    op:   Op,
    cond: Option<Cond>
}

#[derive(Copy, Clone)]
enum Op
{
    Add(i64),
    Sub(i64)
}

#[derive(Copy, Clone)]
enum Cond
{
    Lt(i64),
    Gt(i64)
}

impl Inst
{
    fn parse(s : &str) -> Inst
    {
        let s = s.strip_prefix("acc = ").unwrap();
        let (a, b) = s.split_once(" if acc ").unwrap_or((s, ""));

        let op = match a.strip_prefix("acc + ")
        {
            Some(k) => Op::Add(k.parse().unwrap()),
            None    =>
            {
                let (k, _) = a.split_once(' ').unwrap();
                Op::Sub(k.parse().unwrap())
            }
        };

        let cond = b.split_once(' ').map(|(c, k)|
        {
            let k = k.parse().unwrap();
            if c == "<" { Cond::Lt(k) } else { Cond::Gt(k) }
        });

        Inst { op, cond }
    }

    fn run(self, mut acc : i64) -> i64
    {
        if self.cond.is_none_or(|c| c.test(acc))
        {
            acc = self.op.run(acc)
        }
        acc
    }

    fn split_range(self, r : Range<i64>) -> Vec<Range<i64>>
    {
        let new = match self.op
        {
            Op::Add(k) => r.start - k   .. r.end - k,
            Op::Sub(k) => k - r.end + 1 .. k - r.start + 1
        };

        match self.cond
        {
            None              => vec![new],
            Some(Cond::Lt(k)) => vec![r.start.max(k) .. r.end, new.start .. new.end.min(k)],
            Some(Cond::Gt(k)) => vec![r.start .. r.end.min(k+1), new.start.max(k+1) .. new.end]
        }
    }
}

impl Op
{
    fn run(self, acc : i64) -> i64
    {
        match self
        {
            Op::Add(k) => acc + k,
            Op::Sub(k) => k - acc
        }
    }
}

impl Cond
{
    fn test(self, acc : i64) -> bool
    {
        match self
        {
            Cond::Lt(k) => acc < k,
            Cond::Gt(k) => acc > k
        }
    }
}
