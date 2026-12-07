mod linear;
use num::{ Complex, BigRational };
use std::collections::{ HashMap, HashSet };

fn main()
{
    let input  = include_str!("../input.txt").lines().map(Location::parse).collect::<Vec<(&str, Location)>>();

    let mut vars = HashSet::new();
    for (v1, loc) in input.iter()
    {
        match loc
        {
            Location::Absolute(_, _)     => vars.extend([v1]),
            Location::Relative(_, _, v2) => vars.extend([v1, v2]),
            Location::Between(v2, v3)    => vars.extend([v1, v2, v3])
        }
    }
    let vars = vars.into_iter().zip(0..).collect::<HashMap<&str, usize>>();

    let mut matrix = Vec::new();
    for &(s, loc) in input.iter()
    {
        let mut row = vec![complex(0, 0) ; vars.len()];
        row[vars[s]] = complex(1, 0);
        match loc
        {
            Location::Absolute(x, y) =>
            {
                row.push(complex(x, y))
            },
            Location::Relative(dx, dy, a) =>
            {
                row.push(complex(dx, dy));
                row[vars[a]] = complex(-1, 0);
            },
            Location::Between(a, b) =>
            {
                row.push(complex(0, 0));
                row[vars[a]] = complex(-1, 0) / complex(2, 0);
                row[vars[b]] = complex(-1, 0) / complex(2, 0);
            }
        }
        matrix.push(row);
    }

    let (pivots, _) = linear::echelon_form(&mut matrix);
    let mut solution = vec![complex(0, 0) ; vars.len()];
    linear::back_substitute(&matrix, &pivots, &mut solution);
    let shovel = &solution[vars["SHOVEL"]];
    println!("{},{}", shovel.re.numer(), shovel.im.numer());
    let x = &solution[vars["X"]];
    println!("{},{}", x.re.numer(), x.im.numer());
}

fn complex(real : i32, imag : i32) -> Complex<BigRational>
{
    Complex::new(BigRational::from_integer(real.into()),
                 BigRational::from_integer(imag.into()))
}

#[derive(Copy, Clone)]
enum Location<'a>
{
    Absolute(i32, i32),
    Relative(i32, i32, &'a str),
    Between(&'a str, &'a str)
}

impl Location<'_>
{
    fn parse(s : &str) -> (&str, Location<'_>)
    {
        let (a, s) = s.split_once(" ").unwrap();
        let loc = if let Some(s) = s.strip_prefix("is at ")
        {
            let (x, y) = s.split_once(",").unwrap();
            Location::Absolute(x.parse().unwrap(), y.parse().unwrap())
        }
        else if let Some(s) = s.strip_prefix("is between ")
        {
            let (b, c) = s.split_once(" and ").unwrap();
            Location::Between(b, c)
        }
        else
        {
            let s = s.strip_prefix("is ").unwrap();
            let (b, c) = s.split_once(" from ").unwrap();
            let (x, y) = b.split_once(",").unwrap();
            Location::Relative(x.parse().unwrap(), y.parse().unwrap(), c)
        };

        (a, loc)
    }
}
