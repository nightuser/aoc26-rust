use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::Read;

const ORDER: &str = "roygbv";

fn dist(data: &[usize]) -> usize {
    let mut cur = 0;
    let mut total_dist = 0;
    for &nxt in data.iter() {
        let dist = if nxt > cur {
            nxt - cur
        } else {
            ORDER.len() + nxt - cur
        };
        total_dist += dist;
        cur = nxt;
    }
    total_dist
}

fn main() -> anyhow::Result<()> {
    let args = env::args().collect::<Vec<_>>();
    let fname = &args[1];
    let data = {
        let mut file = File::open(fname)?;
        let mut buf = String::new();
        file.read_to_string(&mut buf)?;
        buf.trim_ascii().to_owned()
    };
    let data = data
        .chars()
        .map(|c| ORDER.find(c).unwrap())
        .collect::<Vec<_>>();

    println!("part1 = {}", dist(&data));

    let mut cnts = HashMap::<usize, usize>::new();
    for &x in data.iter() {
        *cnts.entry(x).or_default() += 1;
    }

    let mut cur = 0;
    let mut new_data = Vec::<usize>::new();
    for _round in 0..data.len() {
        let mut nxt: Option<usize> = None;
        let mut best_dist = 0usize;
        for (&y, &cnt) in cnts.iter() {
            if cnt == 0 {
                continue;
            }
            let dist = if y > cur {
                y - cur
            } else {
                ORDER.len() + y - cur
            };
            if dist > best_dist {
                best_dist = dist;
                nxt = Some(y);
            }
        }
        let nxt = nxt.unwrap();
        *cnts.get_mut(&nxt).unwrap() -= 1;
        new_data.push(nxt);
        cur = nxt;
        // if
    }
    println!("part2 = {}", dist(&new_data));
    // let mut xs = Vec::new();
    // for line in reader.lines() {
    //     let line = line?;
    //     let x = line.parse::<i32>()?;
    //     xs.push(x);
    // }
    // xs.sort_unstable();
    // let mut counts = Vec::<(i32, usize)>::new();
    // for x in xs.into_iter() {
    //     if let Some((y, cnt)) = counts.last_mut()
    //         && x == *y
    //     {
    //         *cnt += 1;
    //     } else {
    //         counts.push((x, 1));
    //     }
    // }
    // counts.sort_unstable_by_key(|(_y, cnt)| *cnt);
    // let ans1 = solve(counts.iter().rev());
    // let ans2 = solve(counts.iter());
    // println!("part1 = {ans1}");
    // println!("part1 = {ans2}");
    Ok(())
}
