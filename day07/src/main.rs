use std::env;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use good_lp::Solution;
use good_lp::SolverModel;
use good_lp::Variable;
use good_lp::constraint;
use good_lp::highs;
use good_lp::variable;
use good_lp::variables;
use hashbrown::HashMap;

type Id = (Variable, Variable);

fn main() -> anyhow::Result<()> {
    let args = env::args().collect::<Vec<_>>();
    let fname = &args[1];
    let file = File::open(fname)?;
    let reader = BufReader::new(file);

    let mut ids = HashMap::new();
    let mut vars_pool = variables![];
    let mut get_id = |label: &str| -> Id {
        *ids.entry(label.to_owned()).or_insert_with(|| {
            (
                vars_pool.add(variable().integer()),
                vars_pool.add(variable().integer()),
            )
        })
    };

    let mut constraints = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let (label, cmd) = line.split_once(" is ").unwrap();

        let id = get_id(label);

        let parts = cmd.split_ascii_whitespace().collect::<Vec<_>>();
        if parts[0] == "at" {
            let (x, y) = parts[1].split_once(',').unwrap();
            let x: i32 = x.parse().unwrap();
            let y: i32 = y.parse().unwrap();
            constraints.push(constraint![id.0 == x]);
            constraints.push(constraint![id.1 == y]);
        } else if parts[0] == "between" {
            let lhs_id = get_id(parts[1]);
            let rhs_id = get_id(parts[3]);
            constraints.push(constraint![2 * id.0 - lhs_id.0 - rhs_id.0 == 0]);
            constraints.push(constraint![2 * id.1 - lhs_id.1 - rhs_id.1 == 0]);
        } else {
            let other_id = get_id(parts[2]);
            let (dx, dy) = parts[0].split_once(',').unwrap();
            let dx: i32 = dx.parse().unwrap();
            let dy: i32 = dy.parse().unwrap();
            constraints.push(constraint![id.0 - other_id.0 == dx]);
            constraints.push(constraint![id.1 - other_id.1 == dy]);
        };
    }

    let problem = vars_pool.minimise(0).using(highs);
    let solution = problem.with_all(constraints).solve().unwrap();
    let extract_answer = |label: &str| -> (i32, i32) {
        let id = ids[label];
        let x = solution.value(id.0);
        let y = solution.value(id.1);
        (x as i32, y as i32)
    };

    let ans1 = extract_answer("SHOVEL");
    println!("part1 = {},{}", ans1.0, ans1.1);

    let ans2 = extract_answer("X");
    println!("part2 = {},{}", ans2.0, ans2.1);

    Ok(())
}
