use std::collections::HashMap;

fn main()
{
    let input = include_str!("../input.txt").lines().map(|s| s.parse().unwrap()).collect::<Vec<u32>>();

    let mut hist = HashMap::<u32, u32>::new();
    for n in input
    {
        *hist.entry(n).or_insert(0) += 1
    }
    let mut sorted = hist.into_iter().collect::<Vec<(u32, u32)>>();
    sorted.sort_unstable_by_key(|(_, b)| *b);

    println!("{}", sorted[sorted.len()-3 ..].iter().map(|(a, _)| a).product::<u32>());
    println!("{}", sorted[.. 3].iter().map(|(a, _)| a).product::<u32>());
}
