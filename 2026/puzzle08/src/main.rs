fn main()
{
    let (seed, start, length) = parse(include_str!("../input.txt"));
    for start in [start, start+100_000_000_000_000]
    {
        for i in start .. start+length
        {
            print!("{}", triangulate(seed, i));
        }
        println!();
    }
}

fn parse(s : &str) -> (&str, usize, usize)
{
    let mut ls = s.lines();
    let seed   = ls.next().unwrap().strip_prefix("Seed: ").unwrap();
    let start  = ls.next().unwrap().strip_prefix("Password start: ").unwrap().parse().unwrap();
    let length = ls.next().unwrap().strip_prefix("Password length: ").unwrap().parse().unwrap();
    (seed, start, length)
}

fn triangulate(seed : &str, mut target : usize) -> char
{
    while target > seed.len()
    {
        target -= seed.len();
        let chunk = ((((8 * target + 1) as f64).sqrt() - 1.0) / 2.0).ceil() as usize;
        target = (chunk+2) * (chunk+1) / 2 - target - 1;
    }
    seed.as_bytes()[target-1] as char
}
