use std::env;
use std::fmt;
use std::fmt::Write;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use hashbrown::HashMap;
use hashbrown::HashSet;

#[derive(PartialEq, Eq, Clone, Copy, Hash)]
enum Cell {
    Unknown,
    Wall,
    Vert,
    Hor,
    TypeF,
    Type7,
    TypeL,
    TypeJ,
}

impl Cell {
    fn from_bytes(bytes: &[u8]) -> Vec<Self> {
        bytes.iter().map(|&b| b.try_into().unwrap()).collect()
    }

    fn weight(&self) -> usize {
        match self {
            Cell::Vert => 2,
            Cell::Hor => 3,
            Cell::TypeF => 5,
            Cell::Type7 => 7,
            Cell::TypeL => 11,
            Cell::TypeJ => 13,
            _ => 0,
        }
    }

    fn print_row(row: &[Cell]) -> String {
        let mut result = String::new();
        for c in row {
            result.push_str(&format!("{}", c));
        }
        result
    }
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_char(match self {
            Cell::Unknown => '×',
            Cell::Wall => '■',
            Cell::Vert => '│',
            Cell::Hor => '─',
            Cell::TypeF => '┌',
            Cell::Type7 => '┐',
            Cell::TypeL => '└',
            Cell::TypeJ => '┘',
        })
    }
}

impl fmt::Debug for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        <Self as fmt::Display>::fmt(self, f)
    }
}

impl TryFrom<u8> for Cell {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            b'.' => Ok(Self::Unknown),
            b'#' => Ok(Self::Wall),
            b'|' => Ok(Self::Vert),
            b'-' => Ok(Self::Hor),
            b'F' => Ok(Self::TypeF),
            b'7' => Ok(Self::Type7),
            b'L' => Ok(Self::TypeL),
            b'J' => Ok(Self::TypeJ),
            _ => Err(()),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
enum NeighborType {
    Connection,
    Obstruction,
    Unknown,
}

impl NeighborType {
    fn from_allowed(c: Option<Cell>, allowed: &[u8]) -> Self {
        let Some(c) = c else { return Self::Obstruction };
        if c == Cell::Unknown {
            Self::Unknown
        } else if Cell::from_bytes(allowed).contains(&c) {
            Self::Connection
        } else {
            Self::Obstruction
        }
    }
}

struct Board {
    board: Vec<Cell>,
    width: usize,
    height: usize,
    forbidden: HashMap<(usize, usize), HashSet<Cell>>,
}

impl Board {
    fn new() -> Self {
        Self {
            board: Default::default(),
            width: 0,
            height: 0,
            forbidden: Default::default(),
        }
    }

    fn add_row(&mut self, row: Vec<u8>) {
        if self.board.is_empty() {
            self.width = row.len();
        } else {
            assert_eq!(self.width, row.len());
        }
        self.height += 1;
        self.board
            .extend(row.iter().map(|&b| Cell::try_from(b).unwrap()));
    }

    fn get_unchecked(&self, x: usize, y: usize) -> Cell {
        self.board[self.height * y + x]
    }

    fn get(&self, x: usize, y: usize) -> Option<Cell> {
        if (0..self.width).contains(&x) && (0..self.height).contains(&y) {
            Some(self.get_unchecked(x, y))
        } else {
            None
        }
    }

    fn set_unchecked(&mut self, x: usize, y: usize, value: Cell) {
        self.board[self.height * y + x] = value;
    }

    fn profile_unchecked(
        &self,
        x: usize,
        y: usize,
    ) -> (NeighborType, NeighborType, NeighborType, NeighborType) {
        let (up, down, left, right) = (
            y.checked_sub(1).and_then(|new_y| self.get(x, new_y)),
            y.checked_add(1).and_then(|new_y| self.get(x, new_y)),
            x.checked_sub(1).and_then(|new_x| self.get(new_x, y)),
            x.checked_add(1).and_then(|new_x| self.get(new_x, y)),
        );
        let up = NeighborType::from_allowed(up, b"|F7");
        let down = NeighborType::from_allowed(down, b"|LJ");
        let left = NeighborType::from_allowed(left, b"-FL");
        let right = NeighborType::from_allowed(right, b"-7J");
        (up, down, left, right)
    }

    fn try_decide(&self, x: usize, y: usize) -> Option<Cell> {
        let value = self.get(x, y)?;
        if value != Cell::Unknown {
            return None;
        }
        let (up, down, left, right) = self.profile_unchecked(x, y);
        use NeighborType::*;

        let mut possibilities: HashSet<Cell> = HashSet::from([
            Cell::Vert,
            Cell::Hor,
            Cell::TypeF,
            Cell::Type7,
            Cell::TypeL,
            Cell::TypeJ,
        ]); // |-F7LJ

        if up == Connection {
            Cell::from_bytes(b"-F7").into_iter().for_each(|p| {
                possibilities.remove(&p);
            });
        } else if up == Obstruction {
            Cell::from_bytes(b"|LJ").into_iter().for_each(|p| {
                possibilities.remove(&p);
            });
        }

        if down == Connection {
            Cell::from_bytes(b"-LJ").into_iter().for_each(|p| {
                possibilities.remove(&p);
            });
        } else if down == Obstruction {
            Cell::from_bytes(b"|F7").into_iter().for_each(|p| {
                possibilities.remove(&p);
            });
        }

        if left == Connection {
            Cell::from_bytes(b"|FL").into_iter().for_each(|p| {
                possibilities.remove(&p);
            });
        } else if left == Obstruction {
            Cell::from_bytes(b"-7J").into_iter().for_each(|p| {
                possibilities.remove(&p);
            });
        }

        if right == Connection {
            Cell::from_bytes(b"|7J").into_iter().for_each(|p| {
                possibilities.remove(&p);
            });
        } else if right == Obstruction {
            Cell::from_bytes(b"-FL").into_iter().for_each(|p| {
                possibilities.remove(&p);
            });
        }

        if let Some(forbidden) = self.forbidden.get(&(x, y)) {
            forbidden.iter().for_each(|p| {
                possibilities.remove(p);
            });
        }

        assert!(!possibilities.is_empty());
        (possibilities.len() == 1).then(|| possibilities.into_iter().next().unwrap())
    }

    fn print(&self) {
        for y in 0..self.height {
            let start = y * self.width;
            println!(
                "{}",
                Cell::print_row(&self.board[start..start + self.width])
            )
        }
    }

    fn weight(&self) -> usize {
        let mut total = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                let base_time = self.get_unchecked(x, y).weight();
                let position_factor = 1 + y + 1000 * x;
                total += position_factor * base_time;
            }
        }
        total
    }

    fn phase1(&mut self) {
        loop {
            let mut changes = 0;
            for y in 0..self.height {
                for x in 0..self.width {
                    let decision = self.try_decide(x, y);
                    if let Some(decision) = decision {
                        self.set_unchecked(x, y, decision);
                        changes += 1;
                    }
                }
            }
            if changes == 0 {
                break;
            }
        }
    }

    fn forbid(&mut self, x: usize, y: usize, c: Cell) {
        let forbidden = self.forbidden.entry((x, y)).or_default();
        forbidden.insert(c);
    }

    fn go_unchecked(&self, mut x: usize, mut y: usize, mut dir: Dir) -> (usize, usize) {
        loop {
            let c = self.get_unchecked(x, y);
            if c == Cell::Unknown {
                return (x, y);
            }
            match c {
                Cell::Unknown => panic!("must be known"),
                Cell::Wall => panic!("run into a wall"),
                Cell::Vert => match dir {
                    Dir::Up => {
                        y -= 1;
                    }
                    Dir::Down => {
                        y += 1;
                    }
                    _ => panic!("impossible"),
                },
                Cell::Hor => match dir {
                    Dir::Left => {
                        x -= 1;
                    }
                    Dir::Right => {
                        x += 1;
                    }
                    _ => panic!("impossible"),
                },
                Cell::TypeF => match dir {
                    Dir::Up => {
                        dir = Dir::Right;
                        x += 1;
                    }
                    Dir::Left => {
                        dir = Dir::Down;
                        y += 1;
                    }
                    _ => panic!("impossible"),
                },
                Cell::Type7 => match dir {
                    Dir::Up => {
                        dir = Dir::Left;
                        x -= 1;
                    }
                    Dir::Right => {
                        dir = Dir::Down;
                        y += 1;
                    }
                    _ => panic!("impossible"),
                },
                Cell::TypeL => match dir {
                    Dir::Down => {
                        dir = Dir::Right;
                        x += 1;
                    }
                    Dir::Left => {
                        dir = Dir::Up;
                        y -= 1;
                    }
                    _ => panic!("impossible"),
                },
                Cell::TypeJ => match dir {
                    Dir::Down => {
                        dir = Dir::Left;
                        x -= 1;
                    }
                    Dir::Right => {
                        dir = Dir::Up;
                        y -= 1;
                    }
                    _ => panic!("impossible"),
                },
            }
        }
    }

    fn phase2(&mut self) -> bool {
        let mut changes = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                let c = self.get_unchecked(x, y);
                if c != Cell::Unknown {
                    continue;
                }
                let (up, down, left, right) = self.profile_unchecked(x, y);

                if up == NeighborType::Connection {
                    let (next_x, next_y) = self.go_unchecked(x, y - 1, Dir::Up);
                    if x + 1 == next_x && y == next_y {
                        // right
                        self.forbid(x, y, Cell::TypeL);
                        changes += 1;
                    } else if x == next_x + 1 && y == next_y {
                        // left
                        self.forbid(x, y, Cell::TypeJ);
                        changes += 1;
                    } else if x == next_x && y + 1 == next_y {
                        // down
                        self.forbid(x, y, Cell::Vert);
                        changes += 1;
                    }
                }

                if down == NeighborType::Connection {
                    let (next_x, next_y) = self.go_unchecked(x, y + 1, Dir::Down);
                    if x + 1 == next_x && y == next_y {
                        // right
                        self.forbid(x, y, Cell::TypeF);
                        changes += 1;
                    } else if x == next_x + 1 && y == next_y {
                        // left
                        self.forbid(x, y, Cell::Type7);
                        changes += 1;
                    } else if x == next_x && y == next_y + 1 {
                        // up
                        self.forbid(x, y, Cell::Vert);
                        changes += 1;
                    }
                }

                if left == NeighborType::Connection {
                    let (next_x, next_y) = self.go_unchecked(x - 1, y, Dir::Left);
                    if x + 1 == next_x && y == next_y {
                        // right
                        self.forbid(x, y, Cell::Hor);
                        changes += 1;
                    } else if x == next_x && y + 1 == next_y {
                        // down
                        self.forbid(x, y, Cell::Type7);
                        changes += 1;
                    } else if x == next_x && y == next_y + 1 {
                        // up
                        self.forbid(x, y, Cell::TypeJ);
                        changes += 1;
                    }
                }

                if right == NeighborType::Connection {
                    let (next_x, next_y) = self.go_unchecked(x + 1, y, Dir::Right);
                    if x == next_x + 1 && y == next_y {
                        // left
                        self.forbid(x, y, Cell::Hor);
                        changes += 1;
                    } else if x == next_x && y + 1 == next_y {
                        // down
                        self.forbid(x, y, Cell::TypeF);
                        changes += 1;
                    } else if x == next_x && y == next_y + 1 {
                        // up
                        self.forbid(x, y, Cell::TypeL);
                        changes += 1;
                    }
                }
            }
        }
        changes != 0
    }
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

fn main() -> anyhow::Result<()> {
    let args: Vec<_> = env::args().collect();
    let fname = &args[1];
    let file = File::open(fname)?;
    let reader = BufReader::new(file);

    let mut board = Board::new();

    for line in reader.lines() {
        let line = line?;
        board.add_row(line.into_bytes());
    }

    board.phase1();
    let ans1 = board.weight();

    for run in 0.. {
        println!("run #{run}");
        if board.phase2() {
            board.phase1();
        } else {
            break;
        }
    }
    let ans2 = board.weight();

    board.print();

    println!("part1 = {ans1}");
    println!("part2 = {ans2}");

    Ok(())
}
