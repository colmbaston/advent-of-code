use std::cmp::Reverse;
use std::collections::{ HashSet, HashMap, VecDeque, BinaryHeap };

fn main()
{
    let input = Maze::parse(include_str!("../input.txt"));

    let mut dist_map = input.bfs_mundane();
    for _ in 0 ..= 8 { dist_map = input.dijkstra_rec(&dist_map) }

    const WEST : usize = 3;
    const EAST : usize = 1;
    println!("{}", dist_map[&b'T'][WEST][EAST].unwrap()-1);
}

type Pos   = (i32, i32);
type Dists = [[Option<u64> ; 4] ; 4];

struct Room
{
    recursive: Vec<Vec<u8>>,
    mundane:   HashSet<Pos>
}

impl Room
{
    fn parse(s : &str) -> (u8, Room)
    {
        let mut split = s.split("\n\n");
        let name      = split.next().unwrap().as_bytes()[6];
        let recursive = split.next().unwrap().lines().map(|l| l.as_bytes().to_vec()).collect();

        let mut mundane = HashSet::new();
        for (l, y) in split.next().unwrap().lines().zip(0 ..)
        {
            for (b, x) in l.bytes().zip(0 ..)
            {
                if b == b'.' { mundane.insert((x, y)); }
            }
        }

        (name, Room { recursive, mundane })
    }

    fn size(&self) -> Pos
    {
        (self.recursive[0].len() as i32,
         self.recursive.len()    as i32)
    }

    fn bfs_mundane(&self) -> Dists
    {
        let mut dists   = [[None ; 4] ; 4];
        let mut visited = HashSet::new();
        let mut queue   = VecDeque::new();

        let (sx, sy) = self.size();
        let (mx, my) = (sx / 2, sy / 2);
        let mids = [(mx, 0), (sx-1, my), (mx, sy-1), (0, my)];
        for (i, start) in mids.into_iter().enumerate()
        {
            visited.clear();
            queue.clear();
            queue.push_back((1, start));
            'outer: while let Some((steps, pos@(x, y))) = queue.pop_front()
            {
                if !visited.insert(pos) { continue }

                for (j, mid) in mids.into_iter().enumerate().skip(i+1)
                {
                    if pos == mid
                    {
                        dists[i][j] = Some(steps);
                        dists[j][i] = Some(steps);
                        continue 'outer
                    }
                }

                for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)]
                {
                    let next = (x+dx, y+dy);
                    if !self.mundane.contains(&next) { continue }
                    queue.push_back((steps+1, next));
                }
            }
        }
        dists
    }

    fn dijkstra_rec(&self, dist_map : &HashMap<u8, Dists>) -> Dists
    {
        let mut dists   = [[None ; 4] ; 4];
        let mut visited = HashSet::new();
        let mut queue   = BinaryHeap::new();

        let (sx, sy) = self.size();
        let (mx, my) = (sx / 2, sy / 2);
        let mids = [(mx, 0), (sx-1, my), (mx, sy-1), (0, my)];
        for (start_dir, start) in mids.into_iter().enumerate()
        {
            visited.clear();
            queue.clear();
            queue.push((Reverse(0), start_dir, start));
            'outer: while let Some((Reverse(steps), i, pos@(x, y))) = queue.pop()
            {
                if !visited.insert((pos, i)) { continue }
                let room = self.recursive[y as usize][x as usize];

                for (j, mid) in mids.into_iter().enumerate().skip(start_dir+1)
                {
                    if pos == mid
                    && let Some(dist) = dist_map[&room][i][j]
                    {
                        dists[start_dir][j] = Some(steps+dist);
                        dists[j][start_dir] = Some(steps+dist);
                        continue 'outer
                    }
                }

                for (j, (dx, dy)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate()
                {
                    let next@(nx, ny) = (x+dx, y+dy);
                    if !(0 .. sx).contains(&nx)
                    || !(0 .. sy).contains(&ny) { continue }

                    let opposite = (j + 2) % 4;
                    if let Some(dist) = dist_map[&room][i][j]
                    {
                        queue.push((Reverse(steps+dist), opposite, next));
                    }
                }
            }
        }
        dists
    }
}

struct Maze
{
    rooms: HashMap<u8, Room>
}

impl Maze
{
    fn parse(s : &str) -> Maze
    {
        Maze{ rooms: s.split("\n\n\n").map(Room::parse).collect() }
    }

    fn bfs_mundane(&self) -> HashMap<u8, Dists>
    {
        self.rooms.iter().map(|(&k, room)| (k, room.bfs_mundane())).collect()
    }

    fn dijkstra_rec(&self, dist_map : &HashMap<u8, Dists>) -> HashMap<u8, Dists>
    {
        self.rooms.iter().map(|(&k, room)| (k, room.dijkstra_rec(dist_map))).collect()
    }
}
