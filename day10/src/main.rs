use std::collections::VecDeque;
use std::env;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use std::mem;
use std::ops::Index;

use hashbrown::HashMap;
use hashbrown::HashSet;

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

struct Region {
    width: usize,
    height: usize,
    data: Vec<u8>,
}

impl Region {
    fn new() -> Self {
        Self {
            width: 0,
            height: 0,
            data: Vec::new(),
        }
    }

    fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    fn add_row(&mut self, row: &[u8]) {
        if self.width == 0 {
            self.width = row.len();
        } else {
            assert_eq!(self.width, row.len());
        }
        self.height += 1;
        self.data.extend_from_slice(row);
    }

    fn shelters(&self) -> Vec<(usize, usize)> {
        let mut result = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                if self[(x, y)] == b'S' {
                    result.push((x, y))
                }
            }
        }
        result
    }

    fn make_move(&self, mut x: usize, mut y: usize, path: &[Dir]) -> (usize, usize) {
        for dir in path.iter() {
            match dir {
                Dir::Up => {
                    if y > 0 && self[(x, y - 1)] != b'#' {
                        y -= 1;
                    }
                }
                Dir::Down => {
                    if y < self.height - 1 && self[(x, y + 1)] != b'#' {
                        y += 1;
                    }
                }
                Dir::Left => {
                    if x > 0 && self[(x - 1, y)] != b'#' {
                        x -= 1;
                    }
                }
                Dir::Right => {
                    if x < self.width - 1 && self[(x + 1, y)] != b'#' {
                        x += 1;
                    }
                }
            }
        }
        (x, y)
    }
}

impl Default for Region {
    fn default() -> Self {
        Self::new()
    }
}

impl Index<(usize, usize)> for Region {
    type Output = u8;

    fn index(&self, (x, y): (usize, usize)) -> &Self::Output {
        assert!(x < self.width && y < self.height);
        &self.data[self.width * y + x]
    }
}

fn main() -> anyhow::Result<()> {
    let args: Vec<_> = env::args().collect();
    let fname = &args[1];
    let file = File::open(fname)?;
    let reader = BufReader::new(file);
    let mut regions = Vec::new();
    let mut region = Region::new();
    for line in reader.lines() {
        let line = line?;
        if line.is_empty() {
            let complete_region = mem::take(&mut region);
            regions.push(complete_region);
        } else {
            region.add_row(line.as_bytes());
        }
    }
    if !region.is_empty() {
        regions.push(region);
    }

    let mut ans1 = 1i64;
    let mut ans2 = 1i64;
    for (region_id, region) in regions.iter().enumerate() {
        println!("region #{region_id}");
        let shelters = region.shelters();
        let mut robots = vec![(0usize, 0usize); shelters.len()];
        let mut distance = HashMap::new();
        let mut locations = Vec::from_fn(robots.len(), |_| Vec::new());

        let mut upper = 0i64;
        {
            let mut queue = VecDeque::new();
            for (i, &shelter) in shelters.iter().enumerate() {
                queue.push_back((i, shelter));
                distance.insert(shelter, 0);
                locations[i].push(shelter);
            }

            let mut try_insert =
                |queue: &mut VecDeque<_>, distance: &mut HashMap<_, _>, i: usize, x, y, dist| {
                    if region[(x, y)] != b'#' && !distance.contains_key(&(x, y)) {
                        queue.push_back((i, (x, y)));
                        distance.insert((x, y), dist + 1);
                        locations[i].push((x, y));
                    }
                };

            while let Some((i, pos)) = queue.pop_front() {
                let dist = distance[&pos];
                if region[pos] == b'@' {
                    robots[i] = pos;
                    upper += dist;
                }
                let (x, y) = pos;
                if y > 0 {
                    try_insert(&mut queue, &mut distance, i, x, y - 1, dist);
                }
                if y < region.height - 1 {
                    try_insert(&mut queue, &mut distance, i, x, y + 1, dist);
                }
                if x > 0 {
                    try_insert(&mut queue, &mut distance, i, x - 1, y, dist);
                }
                if x < region.width - 1 {
                    try_insert(&mut queue, &mut distance, i, x + 1, y, dist);
                }
            }
            ans1 *= upper;
        }

        let upper_bound = {
            let mut queue = VecDeque::new();
            let mut visited = HashSet::new();
            queue.push_back((robots.clone(), 0));
            visited.insert(robots.clone());

            let mut try_insert = |queue: &mut VecDeque<_>, new_robots: Vec<_>, dist| {
                if !visited.contains(&new_robots) {
                    queue.push_back((new_robots.clone(), dist + 2));
                    visited.insert(new_robots);
                }
            };

            let mut total = 0i64;
            while let Some((robots, dist)) = queue.pop_front() {
                if robots == shelters {
                    total = dist;
                    break;
                }
                let new_robots_up: Vec<_> = robots
                    .iter()
                    .map(|&(x, y)| region.make_move(x, y, &[Dir::Up, Dir::Up]))
                    .collect();
                try_insert(&mut queue, new_robots_up, dist);
                let new_robots_down: Vec<_> = robots
                    .iter()
                    .map(|&(x, y)| region.make_move(x, y, &[Dir::Down, Dir::Down]))
                    .collect();
                try_insert(&mut queue, new_robots_down, dist);
                let new_robots_left: Vec<_> = robots
                    .iter()
                    .map(|&(x, y)| region.make_move(x, y, &[Dir::Left, Dir::Left]))
                    .collect();
                try_insert(&mut queue, new_robots_left, dist);
                let new_robots_right: Vec<_> = robots
                    .iter()
                    .map(|&(x, y)| region.make_move(x, y, &[Dir::Right, Dir::Right]))
                    .collect();
                try_insert(&mut queue, new_robots_right, dist);
            }
            total
        };
        println!("upper bound = {upper_bound}");
        {
            let mut queue = VecDeque::new();
            let mut visited = HashSet::new();
            queue.push_back((robots.clone(), 0));
            visited.insert(robots.clone());

            let mut try_insert = |queue: &mut VecDeque<_>, new_robots: Vec<_>, dist| {
                if dist + 1 + new_robots.iter().map(|pos| distance[pos]).max().unwrap()
                    >= upper_bound
                {
                    return;
                }

                if !visited.contains(&new_robots) {
                    queue.push_back((new_robots.clone(), dist + 1));
                    visited.insert(new_robots);
                }
            };

            let mut total = upper_bound;
            while let Some((robots, dist)) = queue.pop_front() {
                if robots == shelters {
                    total = dist;
                    break;
                }
                let new_robots_up: Vec<_> = robots
                    .iter()
                    .map(|&(x, y)| region.make_move(x, y, &[Dir::Up]))
                    .collect();
                try_insert(&mut queue, new_robots_up, dist);
                let new_robots_down: Vec<_> = robots
                    .iter()
                    .map(|&(x, y)| region.make_move(x, y, &[Dir::Down]))
                    .collect();
                try_insert(&mut queue, new_robots_down, dist);
                let new_robots_left: Vec<_> = robots
                    .iter()
                    .map(|&(x, y)| region.make_move(x, y, &[Dir::Left]))
                    .collect();
                try_insert(&mut queue, new_robots_left, dist);
                let new_robots_right: Vec<_> = robots
                    .iter()
                    .map(|&(x, y)| region.make_move(x, y, &[Dir::Right]))
                    .collect();
                try_insert(&mut queue, new_robots_right, dist);
            }
            ans2 *= total;
        }
    }

    println!("part1 = {ans1}");
    println!("part2 = {ans2}");

    Ok(())
}
