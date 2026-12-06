use std::env;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

fn solve<'a>(iter: impl Iterator<Item = &'a (i32, usize)>) -> i32 {
    iter.take(3).fold(1, |acc, (y, _cnt)| acc * y)
}

fn main() -> anyhow::Result<()> {
    let args = env::args().collect::<Vec<_>>();
    let fname = &args[1];
    let file = File::open(fname)?;
    let reader = BufReader::new(file);
    let mut xs = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let x = line.parse::<i32>()?;
        xs.push(x);
    }
    xs.sort_unstable();
    let mut counts = Vec::<(i32, usize)>::new();
    for x in xs.into_iter() {
        if let Some((y, cnt)) = counts.last_mut()
            && x == *y
        {
            *cnt += 1;
        } else {
            counts.push((x, 1));
        }
    }
    counts.sort_unstable_by_key(|(_y, cnt)| *cnt);
    let ans1 = solve(counts.iter().rev());
    let ans2 = solve(counts.iter());
    println!("part1 = {ans1}");
    println!("part1 = {ans2}");
    Ok(())
}
