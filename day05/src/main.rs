use std::env;
use std::fs::File;
use std::io::Read;
use std::mem;

use hashbrown::HashSet;

fn to_oct(x: i32) -> i32 {
    let oct = format!("{:o}", x);
    oct.parse().unwrap()
}

fn bksp(x: i32) -> i32 {
    x / 10
}

fn main() -> anyhow::Result<()> {
    let args = env::args().collect::<Vec<_>>();
    let fname = &args[1];
    let mut file = File::open(fname)?;
    let mut data = String::new();
    file.read_to_string(&mut data)?;
    let data = data.trim_ascii();
    let mut ops: Vec<Box<dyn Fn(i32) -> i32>> = Vec::new();
    for button_raw in data.split_ascii_whitespace() {
        let button_raw = button_raw.trim_matches(['[', ']']);
        if button_raw == "oct" {
            ops.push(Box::new(to_oct));
        } else if button_raw == "bksp" {
            ops.push(Box::new(bksp));
        } else if button_raw.starts_with('*') {
            let value: i32 = button_raw.trim_prefix('*').parse().unwrap();
            ops.push(Box::new(move |x| x * value));
        } else if button_raw.starts_with('/') {
            let value: i32 = button_raw.trim_prefix('/').parse().unwrap();
            ops.push(Box::new(move |x| x / value));
        } else if button_raw.contains("->") {
            let (from, to) = button_raw.split_once("->").unwrap();
            ops.push(Box::new(move |x| {
                x.to_string().replace(from, to).parse().unwrap()
            }));
        } else {
            let value: i32 = button_raw.parse().unwrap();
            ops.push(Box::new(move |x| x * 10 + value));
        }
    }

    {
        let mut current = HashSet::new();
        current.insert(0);
        let mut next = HashSet::new();
        let mut total = current.clone();
        for _round in 0..3 {
            for x in current.drain() {
                for op in ops.iter() {
                    let new = op(x);
                    if !total.contains(&new) {
                        next.insert(op(x));
                    }
                }
            }
            mem::swap(&mut current, &mut next);
            total.extend(&current);
        }
        let ans1: i32 = total.iter().sum();
        println!("part1 = {}", ans1);
    }

    {
        let mut current = HashSet::new();
        current.insert(0);
        let mut next = HashSet::new();
        let mut total = current.clone();
        loop {
            for x in current.drain() {
                for op in ops.iter() {
                    let new = op(x);
                    if new < 10000 && !total.contains(&new) {
                        next.insert(new);
                    }
                }
            }
            mem::swap(&mut current, &mut next);
            if current.is_empty() {
                break;
            }
            total.extend(&current);
        }
        let ans2: i32 = total.iter().sum();
        println!("part2 = {}", ans2);
    }

    Ok(())
}
