use std::collections::VecDeque;
use std::env;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use std::mem;

use hashbrown::HashMap;
use hashbrown::HashSet;

fn get_dist(neighbors: &HashMap<i32, HashSet<i32>>, start: i32) -> HashMap<i32, i32> {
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
    let mut neighbors: HashMap<i32, HashSet<i32>> = HashMap::new();
    for line in reader.lines() {
        let line = line?;
        let (source, targets) = line.split_once('-').unwrap();
        let source: i32 = source.parse().unwrap();
        for target in targets.split(',') {
            let target: i32 = target.parse().unwrap();
            neighbors.entry(source).or_default().insert(target);
            neighbors.entry(target).or_default().insert(source);
        }
    }

    let side = i32::isqrt(neighbors.len() as i32);
    assert_eq!(side * side, neighbors.len() as i32);

    let mut ans1 = None;
    let mut pos: HashMap<i32, (i32, i32)> = HashMap::new();
    let mut corners = None;
    for layer in 0.. {
        if neighbors.len() == 1 {
            let center = neighbors.drain().next().unwrap().0;
            pos.insert(center, (layer, layer));
            ans1 = Some(center);
            break;
        }

        let side = i32::isqrt(neighbors.len() as i32);

        let border = neighbors
            .extract_if(|_, targets| {
                targets
                    .iter()
                    .filter(|&target| !pos.contains_key(target))
                    .count()
                    < 4
            })
            .collect::<HashMap<_, _>>();

        let (a, b, c, d) = corners.unwrap_or_else(|| {
            let mut corners = border
                .iter()
                .filter_map(|(source, targets)| (targets.len() == 2).then_some(*source))
                .collect::<Vec<_>>();
            assert_eq!(corners.len(), 4);
            let start = *corners.first().unwrap();
            let dist = get_dist(&border, start);
            corners.sort_unstable_by_key(|corner| dist[corner]);
            let [a, b, c, d] = corners.try_into().unwrap();
            (a, b, c, d)
        });

        let extract_corner = |x| {
            let next = *border[&x].iter().find(|&y| border.contains_key(y)).unwrap();
            *border[&next]
                .iter()
                .find(|&y| !border.contains_key(y) && !pos.contains_key(y))
                .unwrap()
        };
        corners = Some((
            extract_corner(a),
            extract_corner(b),
            extract_corner(c),
            extract_corner(d),
        ));

        let dist_b = get_dist(&border, b);
        let dist_c = get_dist(&border, c);
        let dist_d = get_dist(&border, d);

        for x in border.into_keys() {
            let profile = (dist_b[&x] < side, dist_c[&x] < side, dist_d[&x] < side);
            match profile {
                (true, _, false) => {
                    pos.insert(x, (layer + side - 1 - dist_b[&x], layer));
                }
                (false, true, false) => {
                    pos.insert(x, (layer, layer + side - 1 - dist_c[&x]));
                }
                (true, false, true) => {
                    pos.insert(x, (layer + side - 1, layer + dist_b[&x]));
                }
                (false, true, true) => {
                    pos.insert(x, (layer + dist_c[&x], layer + side - 1));
                }
                (true, true, true) => {
                    assert_eq!(x, d);
                    pos.insert(x, (layer + side - 1, layer + side - 1));
                }
                _ => panic!("unknown profile {:?}", profile),
            }
        }
    }
    println!("part1 = {}", ans1.unwrap());

    let (target_pos, goal) = if fname == "in.txt" {
        ([(47, 30), (29, 59), (56, 35)], 2026)
    } else {
        ([(11, 20), (10, 22), (12, 20)], 7)
    };

    let mut data = [pos[&1], pos[&2], pos[&3], pos[&goal]];
    let mut ans2 = check(&data, &target_pos);
    let ops = [swap_x, swap_y, swap_x, mirror, swap_x, swap_y, swap_x];
    for op in ops {
        if ans2.is_some() {
            break;
        }
        op(&mut data, side);
        ans2 = check(&data, &target_pos);
    }

    let (x, y) = ans2.unwrap();
    println!("part2 = {},{}", x, y);

    Ok(())
}
