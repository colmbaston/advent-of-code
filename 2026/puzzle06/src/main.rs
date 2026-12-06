use std::collections::{ HashSet, HashMap, hash_map::Entry, VecDeque };

fn main()
{
    let input = parse_lights(include_str!("../input.txt"));

    let mut corners = input.iter()
                           .filter(|(_, cs)| cs.len() == 2)
                           .take(3)
                           .map(|(l, _)| (*l, HashMap::new()))
                           .collect::<Vec<(u32, HashMap<u32, i32>)>>();

    for (corner, dists) in corners.iter_mut()
    {
        let mut queue = VecDeque::new();
        queue.push_back((*corner, 0));
        while let Some((light, dist)) = queue.pop_front()
        {
            if let Entry::Vacant(entry) = dists.entry(light)
            {
                entry.insert(dist);
                queue.extend(input[&light].iter().copied().map(|light| (light, dist+1)))
            }
        }
    }

    let (first, rest) = corners.split_at_mut(1);
    rest.sort_unstable_by_key(|(c, _)| first[0].1[c]);
    if let [top_left, top_right, ..] = corners.as_slice()
    {
        let side_length = (input.len() as f64).sqrt() as i32 - 1;
        println!("{}", input.iter()
                            .find(|(l, _)| top_left.1[l]  == side_length
                                        && top_right.1[l] == side_length)
                            .unwrap().0);

        let mut coords = HashMap::new();
        for x in 0 ..= side_length
        {
            for y in 0 ..= side_length
            {
                let light = input.iter()
                                 .find(|(light, _)| top_left.1[light]  == x+y
                                                 && top_right.1[light] == side_length-x+y)
                                 .unwrap().0;

                coords.insert(light, (x, y));
            }
        }

        let l1_actual = coords[&1];
        let l1_target = (47, 30);
        let l2_actual = coords[&2];
        let l2_target = (29, 59);
        let l3_actual = coords[&3];
        let l3_target = (56, 35);
        for bits in 0_u8 ..= 0b111
        {
            let transform = |(mut x, mut y)|
            {
                if bits & 0b001 != 0 { x = -x }
                if bits & 0b010 != 0 { y = -y }
                if bits & 0b100 != 0 { std::mem::swap(&mut x, &mut y) }
                (x, y)
            };

            let l1_transform = transform(l1_actual);
            let dx = l1_target.0 - l1_transform.0;
            let dy = l1_target.1 - l1_transform.1;

            let l2_transform = transform(l2_actual);
            let l3_transform = transform(l3_actual);
            if (l2_transform.0+dx, l2_transform.1+dy) == l2_target
            && (l3_transform.0+dx, l3_transform.1+dy) == l3_target
            {
                let (x, y) = transform(coords[&2026]);
                println!("{},{}", x+dx, y+dy);
                break
            }
        }
    }
}

fn parse_lights(s : &str) -> HashMap<u32, HashSet<u32>>
{
    let mut lights = HashMap::new();
    for l in s.lines()
    {
        let (a, b) = l.split_once("-").unwrap();
        let la = a.parse().unwrap();
        for lb in b.split(",").map(|c| c.parse().unwrap())
        {
            lights.entry(la).or_insert_with(HashSet::new).insert(lb);
            lights.entry(lb).or_insert_with(HashSet::new).insert(la);
        }
    }
    lights
}
