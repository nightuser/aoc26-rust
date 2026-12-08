use std::collections::VecDeque;
use std::env;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use std::mem;

use hashbrown::HashMap;
use hashbrown::HashSet;

fn get_dist(neighbors: &HashMap<i32, Vec<i32>>, start: i32) -> HashMap<i32, i32> {
    let mut dist: HashMap<i32, i32> = HashMap::new();
    let mut queue = VecDeque::new();
    queue.push_back(start);
    dist.insert(start, 0);
    while let Some(source) = queue.pop_front() {
        let new_dist = dist[&source] + 1;
        for &target in neighbors[&source].iter() {
            if !neighbors.contains_key(&target) {
                continue;
            }
            dist.entry(target).or_insert_with(|| {
                queue.push_back(target);
                new_dist
            });
        }
    }
    dist
}

fn swap_x(data: &mut [(i32, i32)], side: i32) {
    for (x, _y) in data {
        *x = side - *x - 1;
    }
}

fn swap_y(data: &mut [(i32, i32)], side: i32) {
    for (_x, y) in data {
        *y = side - *y - 1;
    }
}

fn mirror(data: &mut [(i32, i32)], _side: i32) {
    for (x, y) in data {
        mem::swap(x, y);
    }
}

fn check(data: &[(i32, i32)], target_pos: &[(i32, i32)]) -> Option<(i32, i32)> {
    let dx = target_pos[0].0 - data[0].0;
    let dy = target_pos[0].1 - data[0].1;
    let goal = data.last()?;
    data.iter()
        .zip(target_pos)
        .all(|(&(x1, y1), &(x2, y2))| x1 + dx == x2 && y1 + dy == y2)
        .then_some((goal.0 + dx, goal.1 + dy))
}

fn main() -> anyhow::Result<()> {
    let args = env::args().collect::<Vec<_>>();
    let fname = &args[1];
    let file = File::open(fname)?;
    let reader = BufReader::new(file);
    let mut neighbors: HashMap<i32, Vec<i32>> = HashMap::new();
    for line in reader.lines() {
        let line = line?;
        let (source, targets) = line.split_once('-').unwrap();
        let source: i32 = source.parse().unwrap();
        for target in targets.split(',') {
            let target: i32 = target.parse().unwrap();
            neighbors.entry(source).or_default().push(target);
            neighbors.entry(target).or_default().push(source);
        }
    }

    let side = i32::isqrt(neighbors.len() as i32);
    assert_eq!(side * side, neighbors.len() as i32);
    let center_pos = (side - 1) / 2;

    let mut pos: HashMap<i32, (i32, i32)> = HashMap::new();

    let mut border = neighbors
        .iter()
        .filter_map(|(source, targets)| (targets.len() < 4).then_some(*source))
        .collect::<HashSet<_>>();
    let mut corners = border
        .iter()
        .filter(|&x| neighbors[x].len() == 2)
        .copied()
        .collect::<Vec<_>>();
    let start = *corners.first().unwrap();
    let dist_d = get_dist(&neighbors, start);
    corners.sort_unstable_by_key(|corner| dist_d[corner]);
    corners.reverse();
    let [_a, b, c, _d] = corners.try_into().unwrap();
    let dist_b = get_dist(&neighbors, b);
    let dist_c = get_dist(&neighbors, c);

    let mut next_border: HashSet<i32> = HashSet::new();
    for layer in 0..center_pos {
        for &x in border.iter() {
            for y in neighbors[&x].iter() {
                if !pos.contains_key(y) && !border.contains(y) {
                    next_border.insert(*y);
                }
            }

            let profile = (dist_b[&x] < side, dist_c[&x] < side, dist_d[&x] < side);
            match profile {
                (true, _, false) => {
                    pos.insert(x, (layer + side - 1 - dist_b[&x], layer));
                }
                (false, true, false) => {
                    pos.insert(x, (layer, layer + side - 1 - dist_c[&x]));
                }
                (true, false, true) => {
                    pos.insert(x, (side - layer - 1, dist_b[&x] - layer));
                }
                (false, true, true) => {
                    pos.insert(x, (dist_c[&x] - layer, side - layer - 1));
                }
                (true, true, true) => {
                    pos.insert(x, (side - layer - 1, side - layer - 1));
                }
                _ => panic!("unknown profile {:?}", profile),
            }
        }

        mem::swap(&mut border, &mut next_border);
        next_border.clear();
    }

    assert_eq!(border.len(), 1);
    let center = border.drain().next().unwrap();
    pos.insert(center, (center_pos, center_pos));
    println!("part1 = {}", center);

    let (target_pos, goal) = if fname.ends_with("in.txt") {
        ([(47, 30), (29, 59), (56, 35)], 2026)
    } else {
        ([(11, 20), (10, 22), (12, 20)], 7)
    };

    let mut data = [pos[&1], pos[&2], pos[&3], pos[&goal]];
    let mut goal_pos = check(&data, &target_pos);
    let ops = [swap_x, swap_y, swap_x, mirror, swap_x, swap_y, swap_x];
    for op in ops {
        if goal_pos.is_some() {
            break;
        }
        op(&mut data, side);
        goal_pos = check(&data, &target_pos);
    }

    let (goal_x, goal_y) = goal_pos.unwrap();
    println!("part2 = {},{}", goal_x, goal_y);

    Ok(())
}
