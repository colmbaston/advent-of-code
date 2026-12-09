use std::collections::HashMap;

fn main()
{
    let mut traces = parse_traces(include_str!("../input.txt"));
    solve(&mut traces, false);
    println!("{}", traces.iter().map(|(&pos, &trace)| print_time(pos, trace)).sum::<u64>());
    solve(&mut traces, true);
    println!("{}", traces.iter().map(|(&pos, &trace)| print_time(pos, trace)).sum::<u64>());
}

const NORTH : u8 = 0b0001;
const EAST  : u8 = 0b0010;
const SOUTH : u8 = 0b0100;
const WEST  : u8 = 0b1000;

type Pos = (i32, i32);

fn parse_traces(s : &str) -> HashMap<Pos, u8>
{
    let mut traces = HashMap::new();
    for (l, y) in s.lines().zip(0 ..)
    {
        for (b, x) in l.bytes().zip(0 ..)
        {
            match b
            {
                b'.' => { traces.insert((x, y), NORTH | EAST | SOUTH | WEST); },
                b'|' => { traces.insert((x, y), NORTH | SOUTH);               },
                b'-' => { traces.insert((x, y), EAST  | WEST);                },
                b'L' => { traces.insert((x, y), NORTH | EAST);                },
                b'J' => { traces.insert((x, y), NORTH | WEST);                },
                b'F' => { traces.insert((x, y), SOUTH | EAST);                },
                b'7' => { traces.insert((x, y), SOUTH | WEST);                },
                _    => ()
            }
        }
    }
    traces
}

fn solve(traces : &mut HashMap<Pos, u8>, part_two : bool)
{
    let positions   = traces.keys().copied().collect::<Vec<Pos>>();
    let mut changed = true;
    while std::mem::replace(&mut changed, false)
    {
        for &pos in positions.iter()
        {
            let mut trace = traces[&pos];
            if trace.count_ones() == 2 { continue }

            let mut forced = 0;
            for dir in [NORTH, EAST, SOUTH, WEST]
            {
                if trace & dir == 0 { continue }

                let neighbour = traces.get(&step(pos, dir));
                if neighbour.is_none_or(|t| t & opposite(dir) == 0)
                {
                    trace &= !dir;
                    changed = true;
                }
                else if neighbour.is_some_and(|t| t.count_ones() == 2)
                {
                    forced |= dir;
                }
            }

            if forced.count_ones() == 2
            {
                trace = forced;
                changed = true;
            }

            if part_two && trace.count_ones() != 2 && forced.count_ones() == 1
            {
                let other_end = walk(pos, forced, traces);
                for dir in [NORTH, EAST, SOUTH, WEST]
                {
                    if step(pos, dir) == other_end
                    {
                        trace &= !dir;
                        changed = true;
                        break
                    }
                }
            }
            traces.insert(pos, trace);
        }
    }
}

fn opposite(mask : u8) -> u8
{
    ((mask << 2) | (mask >> 2)) & 0b1111
}

fn step((mut x, mut y) : Pos, trace : u8) -> Pos
{
    if trace & NORTH != 0 { y -= 1 }
    if trace & EAST  != 0 { x += 1 }
    if trace & SOUTH != 0 { y += 1 }
    if trace & WEST  != 0 { x -= 1 }
    (x, y)
}

fn walk(mut pos : Pos, mut dir : u8, traces : &HashMap<Pos, u8>) -> Pos
{
    loop
    {
        pos = step(pos, dir);
        let trace = traces[&pos];
        if trace.count_ones() != 2 { return pos }
        dir = trace ^ opposite(dir);
    }
}

fn print_time((x, y) : Pos, trace : u8) -> u64
{
    const NS : u8 = NORTH | SOUTH;
    const EW : u8 = EAST  | WEST;
    const SE : u8 = SOUTH | EAST;
    const SW : u8 = SOUTH | WEST;
    const NE : u8 = NORTH | EAST;
    const NW : u8 = NORTH | WEST;

    (1 + 1000 * x as u64 + y as u64) *
    match trace
    {
        NS => 2,
        EW => 3,
        SE => 5,
        SW => 7,
        NE => 11,
        NW => 13,
        _  => 0
    }
}
