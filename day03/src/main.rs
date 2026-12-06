use itertools::Itertools;
use std::collections::HashSet;
use std::env;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

fn main() -> anyhow::Result<()> {
    let args = env::args().collect::<Vec<_>>();
    let fname = &args[1];
    let file = File::open(fname)?;
    let reader = BufReader::new(file);
    let mut points = HashSet::new();
    for (y, line) in reader.lines().enumerate() {
        let line = line?;
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                points.insert((x as i32, y as i32));
            }
        }
    }

    let mut ans1 = 0;
    for mut pairs in points.iter().combinations(2) {
        pairs.sort();
        let [&(x1, y1), &(x2, y2)] = pairs.try_into().unwrap();
        if y1 != y2 {
            continue;
        }
        let side = x2 - x1;
        if !points.contains(&(x1, y1 + side)) || !points.contains(&(x2, y2 + side)) {
            continue;
        }
        ans1 += 1;
    }
    println!("part1 = {}", ans1);

    let mut ans2 = 0;
    for mut pairs in points.iter().combinations(2) {
        pairs.sort();
        let [&(x1, y1), &(x2, y2)] = pairs.try_into().unwrap();
        let dx = x2 - x1;
        let dy = y2 - y1;
        if dx == 0 || dy < 0 {
            continue;
        }
        if !points.contains(&(x1 - dy, y1 + dx)) || !points.contains(&(x2 - dy, y2 + dx)) {
            continue;
        }
        ans2 += 1;
    }
    println!("part2 = {}", ans2);
    Ok(())
}
