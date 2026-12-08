use std::collections::VecDeque;
use std::env;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

fn main() -> anyhow::Result<()> {
    let args = env::args().collect::<Vec<_>>();
    let fname = &args[1];
    let file = File::open(fname)?;
    let mut reader = BufReader::new(file);
    let mut seed_line = String::new();
    reader.read_line(&mut seed_line)?;
    let seed = seed_line
        .trim_ascii_end()
        .strip_prefix("Seed: ")
        .unwrap()
        .as_bytes()
        .to_owned();
    let mut start_line = String::new();
    reader.read_line(&mut start_line)?;
    let start = start_line
        .trim_ascii_end()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse::<usize>()
        .unwrap()
        - 1;
    let mut len_line = String::new();
    reader.read_line(&mut len_line)?;
    let len = len_line
        .trim_ascii_end()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse::<usize>()
        .unwrap();

    {
        let mut password = seed.clone();
        let goal = start + len;
        let mut pos = 0usize;
        while password.len() < goal {
            let mut chunk = password[pos..pos + pos + 1].to_owned();
            chunk.reverse();
            password.append(&mut chunk);
            pos += 1;
        }
        let ans1 = str::from_utf8(&password[start..goal]).unwrap();
        println!("part1 = {ans1}");
    }

    {
        let mut ans2 = vec![0; len];
        let mut positions = (100000000000000 + start..100000000000000 + start + len)
            .enumerate()
            .collect::<VecDeque<_>>();
        while let Some((i, pos)) = positions.pop_front() {
            if pos < seed.len() {
                ans2[i] = seed[pos];
                continue;
            }
            let k = (1 + 8 * (pos - seed.len())).isqrt().div_ceil(2);
            let total = seed.len() + k * (k + 1) / 2;
            assert!(pos < total);
            assert!(pos >= total - k);
            let offset = pos + k - total;
            let new_pos = 2 * (k - 1) - offset;
            positions.push_back((i, new_pos));
        }

        let ans2 = str::from_utf8(&ans2).unwrap();
        println!("part2 = {ans2}");
    }

    Ok(())
}
