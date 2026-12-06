use std::env;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use itertools::Itertools;

fn solve(data: &[u8]) -> i32 {
    let total = data.len() as i32;
    'outer: for k in 1..total {
        let mut pattern = vec![b'?'; k as usize];
        let chunks = data.iter().chunks(k as usize);
        for chunk in chunks.into_iter() {
            for (x, y) in pattern.iter_mut().zip(chunk) {
                if *y == b'?' {
                    continue;
                }
                if *x == b'?' {
                    *x = *y;
                } else if x != y {
                    continue 'outer;
                }
            }
        }
        return k;
    }
    total
}

fn main() -> anyhow::Result<()> {
    let args = env::args().collect::<Vec<_>>();
    let fname = &args[1];
    let file = File::open(fname)?;
    let reader = BufReader::new(file);
    let mut ans1 = 0;
    let mut long_barcode = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let mut data = line.into_bytes();
        ans1 += solve(&data);
        long_barcode.append(&mut data);
    }
    let ans2 = solve(&long_barcode);
    println!("part1 = {}", ans1);
    println!("part2 = {}", ans2);
    Ok(())
}
