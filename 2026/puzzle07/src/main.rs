#![feature(complex_numbers)]
mod linear;
use std::num::Complex;
use std::collections::HashMap;

fn main()
{
    let input = include_str!("../input.txt").lines().map(Location::parse).collect::<Vec<(&str, Location)>>();

    let mut vars = HashMap::new();
    let mut new_var = |v|
    {
        let ix = vars.len();
        vars.entry(v).or_insert(ix);
    };
    for &(v1, loc) in input.iter()
    {
        match loc
        {
            Location::Absolute(_, _)     =>   new_var(v1),
            Location::Relative(_, _, v2) => { new_var(v1); new_var(v2) },
            Location::Between(v2, v3)    => { new_var(v1); new_var(v2); new_var(v3) }
        }
    }

    let mut matrix = Vec::new();
    for &(s, loc) in input.iter()
    {
        let mut row = vec![Complex::new(0.0, 0.0) ; vars.len()];
        row[vars[s]] = Complex::new(1.0, 0.0);
        match loc
        {
            Location::Absolute(x, y) =>
            {
                row.push(Complex::new(x as f64, y as f64))
            },
            Location::Relative(dx, dy, a) =>
            {
                row.push(Complex::new(dx as f64, dy as f64));
                row[vars[a]] = Complex::new(-1.0, 0.0);
            },
            Location::Between(a, b) =>
            {
                row.push(Complex::new(0.0, 0.0));
                row[vars[a]] = Complex::new(-0.5, 0.0);
                row[vars[b]] = Complex::new(-0.5, 0.0);
            }
        }
        matrix.push(row);
    }

    let (pivots, _) = linear::echelon_form(&mut matrix);
    let mut solution = vec![Complex::new(0.0, 0.0) ; vars.len()];
    linear::back_substitute(&matrix, &pivots, &mut solution);
    let shovel = &solution[vars["SHOVEL"]];
    println!("{},{}", shovel.re, shovel.im);
    let x = &solution[vars["X"]];
    println!("{},{}", x.re, x.im);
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
