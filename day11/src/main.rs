use std::env;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use std::io::Write;
use std::mem;
use std::process::Command;

use hashbrown::HashMap;

fn main() -> anyhow::Result<()> {
    let args: Vec<_> = env::args().collect();
    let fname = &args[1];
    let file = File::open(fname)?;
    let reader = BufReader::new(file);
    let mut cmds = Vec::new();
    for line in reader.lines() {
        let line = line?;
        cmds.push(line);
    }

    let mut py_file = tempfile::NamedTempFile::new()?;
    writeln!(py_file, "acc = 2026")?;
    for cmd in cmds.iter() {
        let cmd = cmd.replace("+ -", "- ");
        if cmd.contains(" if ") {
            writeln!(py_file, "{} else acc", cmd)?;
        } else {
            writeln!(py_file, "{}", cmd)?;
        }
    }
    writeln!(py_file, "print(acc)")?;
    py_file.flush()?;
    let py_path = py_file.path().to_str().unwrap();
    let output = Command::new("python3").arg(py_path).output()?;
    let ans1 = str::from_utf8(&output.stdout).unwrap();
    println!("part1 = {}", ans1.trim());

    cmds.push("acc = acc - 10000 if acc < 2026".to_owned());
    cmds.push("acc = acc + 10000 if acc > 2026".to_owned());

    let mut current: HashMap<(Option<i64>, Option<i64>), i64> = HashMap::new();
    current.insert((None, None), 1);
    let mut next = HashMap::new();
    for cmd in cmds.iter() {
        let parts: Vec<_> = cmd.split_ascii_whitespace().collect();
        for ((lb, ub), cnt) in current.drain() {
            if parts.len() == 5 {
                // simple
                if parts[2] == "acc" {
                    // new = x + y
                    // lb <= x <= ub
                    // lb + y <= new <= ub + y
                    let y: i64 = parts[4].parse().unwrap();
                    *next
                        .entry((lb.map(|x| x + y), ub.map(|x| x + y)))
                        .or_default() += cnt;
                } else {
                    // new = y - x
                    // lb <= x <= ub
                    // y - ub <= new <= y - lb
                    let y: i64 = parts[2].parse().unwrap();
                    *next
                        .entry((ub.map(|x| y - x), lb.map(|x| y - x)))
                        .or_default() += cnt;
                }
            } else {
                // conditional
                let op = parts[7];
                let z: i64 = parts[8].parse().unwrap();
                if parts[2] == "acc" {
                    // new = x + y IF
                    let y: i64 = parts[4].parse().unwrap();
                    if op == "<" {
                        // new = x + y IF x < z
                        if let Some(ub) = ub
                            && ub < z
                        {
                            // lb <= x <= ub < z => new = x + y
                            *next.entry((lb.map(|x| x + y), Some(ub + y))).or_default() += cnt;
                        } else if let Some(lb) = lb
                            && lb >= z
                        {
                            // z <= lb <= x <= ub => new = x
                            *next.entry((Some(lb), ub)).or_default() += cnt;
                        } else {
                            // z splits [lb, ub] -> [lb, z-1] \cup [z, ub]
                            *next
                                .entry((lb.map(|x| x + y), Some(z - 1 + y)))
                                .or_default() += cnt;
                            *next.entry((Some(z), ub)).or_default() += cnt;
                        }
                    } else {
                        // new = x + y IF x > z
                        if let Some(lb) = lb
                            && lb > z
                        {
                            // z < lb <= x <= ub
                            *next.entry((Some(lb + y), ub.map(|x| x + y))).or_default() += cnt;
                        } else if let Some(ub) = ub
                            && ub <= z
                        {
                            *next.entry((lb, Some(ub))).or_default() += cnt;
                        } else {
                            // z splits [lb, ub] -> [lb, z] \cup [z+1, ub]
                            *next.entry((lb, Some(z))).or_default() += cnt;
                            *next
                                .entry((Some(z + 1 + y), ub.map(|x| x + y)))
                                .or_default() += cnt;
                        }
                    }
                } else {
                    // x = y - nxt IF
                    let y: i64 = parts[2].parse().unwrap();
                    if op == "<" {
                        // new = y - x IF x < z
                        if let Some(ub) = ub
                            && ub < z
                        {
                            // lb <= x <= ub < z => new = y - x
                            *next.entry((Some(y - ub), lb.map(|x| y - x))).or_default() += cnt;
                        } else if let Some(lb) = lb
                            && lb >= z
                        {
                            // z <= lb <= x <= ub => new = x
                            *next.entry((Some(lb), ub)).or_default() += cnt;
                        } else {
                            // z splits [lb, ub] -> [lb, z-1] \cup [z, ub]
                            *next
                                .entry((Some(y - (z - 1)), lb.map(|x| y - x)))
                                .or_default() += cnt;
                            *next.entry((Some(z), ub)).or_default() += cnt;
                        }
                    } else {
                        // new = y - x IF x > z
                        if let Some(lb) = lb
                            && lb > z
                        {
                            // z < lb <= x <= ub
                            *next.entry((ub.map(|x| y - x), Some(y - lb))).or_default() += cnt;
                        } else if let Some(ub) = ub
                            && ub <= z
                        {
                            *next.entry((lb, Some(ub))).or_default() += cnt;
                        } else {
                            // z splits [lb, ub] -> [lb, z] \cup [z+1, ub]
                            *next.entry((lb, Some(z))).or_default() += cnt;
                            *next
                                .entry((ub.map(|x| y - x), Some(y - (z + 1))))
                                .or_default() += cnt;
                        }
                    }
                }
            }
        }
        mem::swap(&mut current, &mut next);
    }

    let ans2 = current[&(Some(2026), Some(2026))];
    println!("part2 = {ans2}");

    Ok(())
}
