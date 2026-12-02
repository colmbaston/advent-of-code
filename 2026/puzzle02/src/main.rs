use std::cmp::Reverse;

fn main()
{
    let mut input = include_str!("../input.txt").trim_end().bytes().map(parse_colour).collect::<Vec<u8>>();
    println!("{}", run_prog(&input));

    input.sort_unstable_by_key(|&b| Reverse(distance(0, b)));
    println!("{}", run_prog(&input));
}

fn parse_colour(b : u8) -> u8
{
    match b
    {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _    => unreachable!()
    }
}

fn distance(from : u8, to : u8) -> u8
{
    1 + (5 - from + to) % 6
}

fn run_prog(prog : &[u8]) -> u32
{
    prog.iter().fold((0, 0), |(from, d), &to| (to, d + distance(from, to) as u32)).1
}
