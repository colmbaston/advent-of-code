use std::collections::{ VecDeque, HashSet, BinaryHeap };
use std::cmp::Reverse;

fn main()
{
    let regions = include_str!("../input.txt").split("\n\n").map(Region::parse).collect::<Vec<_>>();
    println!("{}", regions.iter().map(|r| r.bfs()    as u64).product::<u64>());
    println!("{}", regions.iter().map(|r| r.a_star() as u64).product::<u64>());
}

type Pos = (i32, i32);

struct Region
{
    robots:   Vec<Pos>,
    shelters: HashSet<Pos>,
    grid:     HashSet<Pos>
}

impl Region
{
    fn parse(s : &str) -> Region
    {
        let mut robots   = Vec::new();
        let mut shelters = HashSet::new();
        let mut grid     = HashSet::new();
        for (l, y) in s.lines().zip(0 ..)
        {
            for (b, x) in l.bytes().zip(0 ..)
            {
                let pos = (x, y);
                match b
                {
                    b'@' => { grid.insert(pos); robots.push(pos);     },
                    b'S' => { grid.insert(pos); shelters.insert(pos); },
                    b'.' => { grid.insert(pos);                       },
                    _    => ()
                }
            }
        }
        Region { robots, shelters, grid }
    }

    fn bfs(&self) -> u32
    {
        let mut visited = HashSet::new();
        let mut queue   = VecDeque::new();
        queue.push_back((0, self.robots.clone()));
        while let Some((moves, robots)) = queue.pop_front()
        {
            if !visited.insert(robots.clone()) { continue }

            match robots.iter().position(|r| !self.shelters.contains(r))
            {
                None    => return moves,
                Some(i) =>
                {
                    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)]
                    {
                        let mut next = robots.clone();
                        next[i].0 += dx;
                        next[i].1 += dy;

                        if !self.grid.contains(&next[i]) || visited.contains(&next) { continue }
                        queue.push_back((moves+1, next))
                    }
                }
            }
        }
        u32::MAX
    }

    fn a_star(&self) -> u32
    {
        let mut visited = HashSet::new();
        let mut queue   = BinaryHeap::new();
        queue.push(Reverse((heuristic(&self.robots, &self.shelters), 0, self.robots.clone())));
        while let Some(Reverse((_, moves, robots))) = queue.pop()
        {
            if !visited.insert(robots.clone())                  { continue     }
            if robots.iter().all(|r| self.shelters.contains(r)) { return moves }

            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)]
            {
                let mut next = robots.clone();
                for r in next.iter_mut()
                {
                    let pos = (r.0+dx, r.1+dy);
                    if self.grid.contains(&pos) { *r = pos }
                }

                if visited.contains(&next) { continue }
                queue.push(Reverse((moves + heuristic(&next, &self.shelters), moves+1, next)))
            }
        }
        u32::MAX
    }
}

fn heuristic(robots : &[Pos], shelters : &HashSet<Pos>) -> u32
{
    robots.iter()
          .map(|r| shelters.iter()
                           .map(|s| r.0.abs_diff(s.0) + r.1.abs_diff(s.1))
                           .min().unwrap())
          .max().unwrap()
}
