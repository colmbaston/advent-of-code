fn main()
{
    let input = include_str!("../input.txt").lines().collect::<Vec<&str>>();
    println!("{}", input.iter().map(|s| shortest_period(s.as_bytes())).sum::<usize>());
    println!("{}", shortest_period(input.join("").as_bytes()));
}

fn shortest_period(s : &[u8]) -> usize
{
    'outer: for i in 1 .. s.len()
    {
        for j in 0 .. i
        {
            let mut group = (j .. s.len()).step_by(i).map(|k| s[k]).filter(|&b| b != b'?');
            if let Some(b) = group.next()
            && group.any(|c| c != b) { continue 'outer  }
        }
        return i
    }
    s.len()
}
