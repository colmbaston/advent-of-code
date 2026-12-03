use std::collections::HashSet;

fn main()
{
    let input = parse_grid(include_str!("../input.txt"));

    let mut count = 0;
    for (i, a) in input.iter().enumerate()
    {
        for b in input.iter().skip(i+1)
        {
            if a.0 == b.0
            {
                let (top_left, bot_left) = if a < b { (a, b) } else { (b, a) };
                let dy = bot_left.1 - top_left.1;
                let top_right = (top_left.0 + dy, top_left.1);
                let bot_right = (bot_left.0 + dy, bot_left.1);
                if input.contains(&top_right) && input.contains(&bot_right)
                {
                    count += 1;
                }
            }
        }
    }
    println!("{count}");

    for (i, a) in input.iter().enumerate()
    {
        for b in input.iter().skip(i+1)
        {
            if a.0 < b.0 && a.1 < b.1 || a.0 > b.0 && a.1 > b.1
            {
                let (left, top) = if a < b { (a, b) } else { (b, a) };
                let dx = top.0 - left.0;
                let dy = top.1 - left.1;
                let right = (b.0 + dy, b.1 - dx);
                let bot   = (a.0 + dy, a.1 - dx);
                if input.contains(&right) && input.contains(&bot)
                {
                    count += 1;
                }
            }
        }
    }
    println!("{count}");
}

type Pos = (i32, i32);

fn parse_grid(s : &str) -> HashSet<Pos>
{
    let mut set = HashSet::new();
    for (l, y) in s.lines().zip(0..)
    {
        for (b, x) in l.bytes().zip(0..)
        {
            if b == b'#' { set.insert((x, y)); }
        }
    }
    set
}
