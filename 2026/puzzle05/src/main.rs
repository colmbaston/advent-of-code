use std::collections::HashSet;

fn main()
{
    let input = include_str!("../input.txt").split_whitespace().map(Button::parse).collect::<Vec<Button>>();

    let mut reachable = HashSet::new();
    reachable.insert(0);
    for _ in 0 .. 3
    {
        for r in reachable.iter().copied().collect::<Vec<u32>>().into_iter()
        {
            for b in input.iter()
            {
                reachable.insert(b.press(r));
            }
        }
    }
    println!("{}", reachable.iter().sum::<u32>());

    reachable.clear();
    reachable.insert(0);
    let mut size = 1;
    loop
    {
        for r in reachable.iter().copied().collect::<Vec<u32>>().into_iter()
        {
            for b in input.iter()
            {
                let out = b.press(r);
                if out <= 9999 { reachable.insert(out); }
            }
        }
        if reachable.len() == size { break }
        size = reachable.len();
    }
    println!("{}", reachable.iter().sum::<u32>());
}

#[derive(Copy, Clone, Debug)]
enum Button
{
    Append(u32),
    Mult(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
}

impl Button
{
    fn parse(s : &str) -> Button
    {
        let s = s.strip_prefix("[").unwrap();
        let s = s.strip_suffix("]").unwrap();
        if let Some(s) = s.strip_prefix("*")
        {
            Button::Mult(s.parse().unwrap())
        }
        else if let Some(s) = s.strip_prefix("/")
        {
            Button::Div(s.parse().unwrap())
        }
        else if let Some((a, b)) = s.split_once("->")
        {
            Button::Replace(a.parse().unwrap(), b.parse().unwrap())
        }
        else
        {
            match s
            {
                "oct"  => Button::Oct,
                "bksp" => Button::Div(10),
                _      => Button::Append(s.parse().unwrap())
            }
        }
    }

    fn press(self, value : u32) -> u32
    {
        match self
        {
            Button::Append(a)     => value * 10_u32.pow(a.ilog10()+1) + a,
            Button::Mult(a)       => value * a,
            Button::Div(a)        => value / a,
            Button::Replace(a, b) =>
            {
                let mut digits = to_digits(value, 10);
                for d in digits.iter_mut()
                {
                    if *d == a { *d = b }
                }
                from_digits(&digits, 10)
            },
            Button::Oct => from_digits(&to_digits(value, 8), 10)
        }
    }
}

fn to_digits(mut value : u32, base : u32) -> Vec<u32>
{
    if value == 0 { return vec![0] }

    let mut digits = Vec::new();
    while value > 0
    {
        digits.push(value % base);
        value /= base;
    }
    digits.reverse();
    digits
}

fn from_digits(digits : &[u32], base : u32) -> u32
{
    digits.iter().fold(0, |a, d| a * base + d)
}
