//! The level being edited and the puzzle rules. Nothing in this file depends on the UI.

use std::collections::HashMap;

/// A cell, 0-based from the top-left corner (y grows downwards).
pub type Pos = (u32, u32);

/// Limits for the width and the height of a level.
pub const MIN_SIZE: u32 = 2;
pub const MAX_SIZE: u32 = 99;

/// Same format as in the `arrow_levels` project.
#[derive(Debug, PartialEq)]
pub struct ExportLevel {
    pub size: (u32, u32),
    /// `(x, y, directions)`: the tail cell, then one letter (`l`/`r`/`u`/`d`) per step to the head.
    pub arrows: Vec<(u32, u32, &'static str)>,
    /// Moves needed to solve the level: one per arrow, or 0 if it cannot be solved.
    pub solve_moves: u16,
}

impl ExportLevel {
    /// The level in the smallest binary form:
    ///
    /// ```text
    /// magic        2 bytes  "AR"
    /// width        1 byte
    /// height       1 byte
    /// solve_moves  2 bytes  little endian
    /// cells        bits, from the highest bit of each byte to the lowest
    /// ```
    ///
    /// The cells are visited row by row, skipping those covered by an arrow that was already
    /// written. For each one:
    /// * `0`: no arrow starts here (it is empty, or part of an arrow that starts later)
    /// * `1`: an arrow starts here. Its first direction follows (2 bits: 0 = up, 1 = right,
    ///   2 = down, 3 = left), then 2 bits for each next step: 0 = straight, 1 = turn right,
    ///   3 = turn left, 2 = the arrow ends (an arrow can never go back, so 2 is free).
    ///
    /// The data ends after the last cell; the unused bits of the last byte are 0.
    pub fn as_blt_data(&self) -> Vec<u8> {
        const END: u8 = 2;
        let (width, height) = self.size;
        let byte = |value: u32| u8::try_from(value).expect("a level can have at most 255 x 255 cells");

        let starts: HashMap<(u32, u32), &str> = self.arrows.iter().map(|&(x, y, dirs)| ((x, y), dirs)).collect();
        let mut covered = vec![false; (width * height) as usize];
        let mut bits: Vec<bool> = Vec::new();
        for y in 0..height {
            for x in 0..width {
                if covered[(y * width + x) as usize] {
                    continue;
                }
                let Some(directions) = starts.get(&(x, y)) else {
                    bits.push(false);
                    continue;
                };
                bits.push(true);
                let mut push2 = |value: u8| bits.extend([value & 2 != 0, value & 1 != 0]);
                let (mut cx, mut cy) = (x, y);
                // relative to "up", the first turn is the direction itself
                let mut previous = 0;
                for letter in directions.chars() {
                    let direction = match letter {
                        'u' => 0,
                        'r' => 1,
                        'd' => 2,
                        'l' => 3,
                        other => panic!("unknown direction: {other}"),
                    };
                    push2((direction + 4 - previous) % 4);
                    previous = direction;
                    match direction {
                        0 => cy -= 1,
                        1 => cx += 1,
                        2 => cy += 1,
                        _ => cx -= 1,
                    }
                    covered[(cy * width + cx) as usize] = true;
                }
                push2(END);
            }
        }

        let mut data = vec![b'A', b'R', byte(width), byte(height)];
        data.extend(self.solve_moves.to_le_bytes());
        data.extend(bits.chunks(8).map(|chunk| {
            chunk.iter().enumerate().fold(0u8, |acc, (i, &bit)| acc | (bit as u8) << (7 - i))
        }));
        data
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    /// Direction of the step between two neighbouring cells.
    fn between(from: Pos, to: Pos) -> Dir {
        if to.0 > from.0 {
            Dir::Right
        } else if to.0 < from.0 {
            Dir::Left
        } else if to.1 > from.1 {
            Dir::Down
        } else {
            Dir::Up
        }
    }

    pub fn letter(self) -> char {
        match self {
            Dir::Up => 'u',
            Dir::Down => 'd',
            Dir::Left => 'l',
            Dir::Right => 'r',
        }
    }

    pub fn glyph(self) -> char {
        match self {
            Dir::Up => '▲',
            Dir::Down => '▼',
            Dir::Left => '◀',
            Dir::Right => '▶',
        }
    }

    fn step(self, (x, y): Pos, (width, height): (u32, u32)) -> Option<Pos> {
        let next = match self {
            Dir::Up => (x, y.checked_sub(1)?),
            Dir::Down => (x, y + 1),
            Dir::Left => (x.checked_sub(1)?, y),
            Dir::Right => (x + 1, y),
        };
        (next.0 < width && next.1 < height).then_some(next)
    }
}

/// Neighbouring cells from tail to head; always at least two of them.
#[derive(Clone, Debug, PartialEq)]
pub struct Arrow {
    /// Identifies the arrow for as long as it exists (indexes shift when arrows are deleted).
    pub id: u32,
    pub cells: Vec<Pos>,
}

impl Arrow {
    pub fn head(&self) -> Pos {
        self.cells[self.cells.len() - 1]
    }

    /// The head always points along the last step.
    pub fn dir(&self) -> Dir {
        Dir::between(self.cells[self.cells.len() - 2], self.head())
    }

    pub fn directions(&self) -> String {
        self.cells.windows(2).map(|w| Dir::between(w[0], w[1]).letter()).collect()
    }
}

#[derive(Debug, PartialEq)]
pub enum CheckResult {
    /// There is nothing to solve.
    Empty,
    /// `rounds`: how many times you must remove everything that is free until the board is clear.
    Solvable { rounds: usize },
    /// Ids of the arrows that can never be removed.
    Stuck(Vec<u32>),
}

#[derive(Clone, Debug)]
pub struct Level {
    size: (u32, u32),
    arrows: Vec<Arrow>,
    next_id: u32,
}

impl Level {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            size: (width, height),
            arrows: Vec::new(),
            next_id: 1,
        }
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    pub fn arrows(&self) -> &[Arrow] {
        &self.arrows
    }

    pub fn arrow(&self, id: u32) -> Option<&Arrow> {
        self.arrows.iter().find(|a| a.id == id)
    }

    pub fn arrow_at(&self, pos: Pos) -> Option<&Arrow> {
        self.arrows.iter().find(|a| a.cells.contains(&pos))
    }

    pub fn empty_cells(&self) -> usize {
        let used: usize = self.arrows.iter().map(|a| a.cells.len()).sum();
        (self.size.0 * self.size.1) as usize - used
    }

    /// Adds an arrow and returns its id, or None if it has only one cell (no direction).
    pub fn add(&mut self, cells: Vec<Pos>) -> Option<u32> {
        if cells.len() < 2 {
            return None;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.arrows.push(Arrow { id, cells });
        Some(id)
    }

    pub fn remove(&mut self, ids: &[u32]) {
        self.arrows.retain(|a| !ids.contains(&a.id));
    }

    /// Swaps the head and the tail.
    pub fn reverse(&mut self, id: u32) {
        if let Some(arrow) = self.arrows.iter_mut().find(|a| a.id == id) {
            arrow.cells.reverse();
        }
    }

    /// Ids of the arrows that would not fit in a `width` x `height` level.
    pub fn outside(&self, width: u32, height: u32) -> Vec<u32> {
        self.arrows
            .iter()
            .filter(|a| a.cells.iter().any(|&(x, y)| x >= width || y >= height))
            .map(|a| a.id)
            .collect()
    }

    /// Changes the size and removes the arrows that no longer fit.
    pub fn resize(&mut self, width: u32, height: u32) {
        let outside = self.outside(width, height);
        self.remove(&outside);
        self.size = (width, height);
    }

    /// An arrow can be removed when nothing (not even its own body) stands between its head and
    /// the edge. Removing an arrow never blocks another one, so removing whatever is free, in any
    /// order, clears the board if and only if the puzzle can be solved.
    pub fn check(&self) -> CheckResult {
        if self.arrows.is_empty() {
            return CheckResult::Empty;
        }
        let (width, height) = self.size;
        let index = |(x, y): Pos| (y * width + x) as usize;
        let mut occupied = vec![false; (width * height) as usize];
        for &cell in self.arrows.iter().flat_map(|a| &a.cells) {
            occupied[index(cell)] = true;
        }
        let mut left: Vec<&Arrow> = self.arrows.iter().collect();
        let mut rounds = 0;
        while !left.is_empty() {
            let (free, blocked): (Vec<&Arrow>, Vec<&Arrow>) = left.iter().partition(|a| {
                let mut pos = a.head();
                while let Some(next) = a.dir().step(pos, self.size) {
                    if occupied[index(next)] {
                        return false;
                    }
                    pos = next;
                }
                true
            });
            if free.is_empty() {
                return CheckResult::Stuck(blocked.iter().map(|a| a.id).collect());
            }
            for &cell in free.iter().flat_map(|a| &a.cells) {
                occupied[index(cell)] = false;
            }
            left = blocked;
            rounds += 1;
        }
        CheckResult::Solvable { rounds }
    }

    /// Extends a path that is being drawn up to `target`.
    ///
    /// * Going back over the path shortens it.
    /// * If `target` is not next to the end of the path, the gap is filled with a straight line,
    ///   or with a line that has one corner. The corner that keeps the current direction is tried
    ///   first, then the other one.
    /// * Cells of other arrows are never crossed: a straight line stops in front of them, and
    ///   a line with a corner is not drawn at all if both variants are blocked.
    pub fn extend_path(&self, path: &mut Vec<Pos>, target: Pos) {
        let Some(&end) = path.last() else { return };
        if end == target {
            return;
        }
        if let Some(i) = path.iter().position(|&c| c == target) {
            path.truncate(i + 1);
            return;
        }
        let line = if end.0 == target.0 || end.1 == target.1 {
            let mut line = straight(end, target);
            let free = line.iter().take_while(|&&c| self.arrow_at(c).is_none()).count();
            line.truncate(free);
            line
        } else {
            let via = |corner: Pos| {
                let mut line = straight(end, corner);
                line.extend(straight(corner, target));
                line
            };
            let horizontal_first = via((target.0, end.1));
            let vertical_first = via((end.0, target.1));
            let was_vertical = path.len() > 1 && path[path.len() - 2].0 == end.0;
            let order = if was_vertical {
                [vertical_first, horizontal_first]
            } else {
                [horizontal_first, vertical_first]
            };
            order
                .into_iter()
                .find(|line| line.iter().all(|&c| self.arrow_at(c).is_none()))
                .unwrap_or_default()
        };
        for cell in line {
            // the line may run over the path itself: cut the loop
            match path.iter().position(|&c| c == cell) {
                Some(i) => path.truncate(i + 1),
                None => path.push(cell),
            }
        }
    }

    /// Reads the format written by `ExportLevel::as_blt_data` (described there).
    ///
    /// `solve_moves` is not kept: it is computed again by `export`, for the edited level.
    pub fn from_blt_data(data: &[u8]) -> Result<Level, String> {
        let (header, body) = data.split_at_checked(6).ok_or("The data is too short.")?;
        if &header[..2] != b"AR" {
            return Err("The data does not start with the 'AR' mark.".to_string());
        }
        let size @ (width, height) = (header[2] as u32, header[3] as u32);
        let allowed = MIN_SIZE..=MAX_SIZE;
        if !allowed.contains(&width) || !allowed.contains(&height) {
            return Err(format!("The size is {width} x {height}; the editor needs {MIN_SIZE} to {MAX_SIZE}."));
        }

        let mut position = 0;
        let mut read = |count: usize| {
            let mut value = 0;
            for _ in 0..count {
                let byte = *body.get(position / 8).ok_or("The data ends too early.")?;
                value = value << 1 | (byte >> (7 - position % 8) & 1) as usize;
                position += 1;
            }
            Ok::<usize, String>(value)
        };
        let mut level = Level::new(width, height);
        let mut covered = vec![false; (width * height) as usize];
        let index = |(x, y): Pos| (y * width + x) as usize;
        for start in (0..height).flat_map(|y| (0..width).map(move |x| (x, y))) {
            if covered[index(start)] || read(1)? == 0 {
                continue;
            }
            covered[index(start)] = true;
            let mut cells = vec![start];
            let mut pos = start;
            let mut direction = read(2)?;
            loop {
                pos = [Dir::Up, Dir::Right, Dir::Down, Dir::Left][direction]
                    .step(pos, size)
                    .ok_or_else(|| format!("The arrow from {},{} leaves the level.", start.0, start.1))?;
                if std::mem::replace(&mut covered[index(pos)], true) {
                    return Err(format!("The arrow from {},{} crosses an arrow.", start.0, start.1));
                }
                cells.push(pos);
                match read(2)? {
                    2 => break,
                    turn => direction = (direction + turn) % 4,
                }
            }
            level.add(cells);
        }
        if body.len() != position.div_ceil(8) {
            return Err("There is extra data after the level.".to_string());
        }
        Ok(level)
    }

    /// The directions are leaked because `ExportLevel` uses `&'static str`.
    pub fn export(&self) -> ExportLevel {
        ExportLevel {
            size: self.size,
            arrows: self
                .arrows
                .iter()
                .map(|a| (a.cells[0].0, a.cells[0].1, &*a.directions().leak()))
                .collect(),
            solve_moves: match self.check() {
                CheckResult::Solvable { .. } => self.arrows.len() as u16,
                CheckResult::Empty | CheckResult::Stuck(_) => 0,
            },
        }
    }
}

/// Cells from `from` (excluded) to `to` (included); both must be on the same row or column.
fn straight(from: Pos, to: Pos) -> Vec<Pos> {
    let mut cells = Vec::new();
    let mut pos = from;
    while pos != to {
        pos = match Dir::between(pos, to) {
            Dir::Right => (pos.0 + 1, pos.1),
            Dir::Left => (pos.0 - 1, pos.1),
            Dir::Down => (pos.0, pos.1 + 1),
            Dir::Up => (pos.0, pos.1 - 1),
        };
        cells.push(pos);
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(level: &Level, points: &[Pos]) -> Vec<Pos> {
        let mut path = vec![points[0]];
        for &p in &points[1..] {
            level.extend_path(&mut path, p);
        }
        path
    }

    /// Builds a level from the export format.
    fn level(width: u32, height: u32, arrows: &[(u32, u32, &str)]) -> Level {
        let mut level = Level::new(width, height);
        for &(x, y, directions) in arrows {
            let mut cells = vec![(x, y)];
            for d in directions.chars() {
                let dir = match d {
                    'u' => Dir::Up,
                    'd' => Dir::Down,
                    'l' => Dir::Left,
                    _ => Dir::Right,
                };
                cells.push(dir.step(*cells.last().unwrap(), level.size).unwrap());
            }
            level.add(cells);
        }
        level
    }

    #[test]
    fn exports_the_documented_example() {
        let mut l = Level::new(5, 4);
        l.add(draw(&l, &[(2, 2), (1, 2), (1, 1), (2, 1), (3, 1)]));
        let e = l.export();
        assert_eq!(e.size, (5, 4));
        assert_eq!(e.arrows, vec![(2, 2, "lurr")]);
    }

    #[test]
    fn long_jumps_become_orthogonal_lines() {
        let l = Level::new(8, 8);
        assert_eq!(draw(&l, &[(0, 0), (3, 0)]), [(0, 0), (1, 0), (2, 0), (3, 0)]);
        // keeps going right, then down
        assert_eq!(draw(&l, &[(0, 0), (1, 0), (2, 2)]), [(0, 0), (1, 0), (2, 0), (2, 1), (2, 2)]);
        // keeps going down, then right
        assert_eq!(draw(&l, &[(0, 0), (0, 1), (2, 2)]), [(0, 0), (0, 1), (0, 2), (1, 2), (2, 2)]);
    }

    #[test]
    fn other_arrows_are_not_crossed() {
        let l = level(5, 5, &[(2, 0, "d")]);
        // straight: stops in front of the arrow, and does not continue behind it
        assert_eq!(draw(&l, &[(0, 0), (4, 0)]), [(0, 0), (1, 0)]);
        assert_eq!(draw(&l, &[(0, 0), (4, 0), (4, 0)]), [(0, 0), (1, 0)]);
        // corner: right-then-down is blocked, so it goes down-then-right
        assert_eq!(draw(&l, &[(1, 0), (2, 2)]), [(1, 0), (1, 1), (1, 2), (2, 2)]);
    }

    #[test]
    fn going_back_shortens_the_path() {
        let l = Level::new(5, 5);
        assert_eq!(draw(&l, &[(0, 0), (3, 0), (1, 0)]), [(0, 0), (1, 0)]);
        // a jump over the path itself cuts the loop
        let p = draw(&l, &[(1, 0), (1, 2), (3, 2), (3, 1), (0, 1)]);
        assert_eq!(p, [(1, 0), (1, 1), (0, 1)]);
    }

    #[test]
    fn one_cell_is_not_an_arrow() {
        assert_eq!(Level::new(5, 5).add(vec![(0, 0)]), None);
    }

    #[test]
    fn check_finds_solvable_and_stuck_levels() {
        assert_eq!(Level::new(5, 5).check(), CheckResult::Empty);
        // the MEDIUM level generated by the arrow_levels project (chain depth: 4)
        let medium = [
            (0, 2, "uu"), (1, 0, "dd"), (0, 4, "urrrdru"), (2, 2, "urr"),
            (3, 2, "r"), (2, 4, "l"), (2, 0, "rr"),
        ];
        let mut l = level(5, 5, &medium);
        assert_eq!(l.check(), CheckResult::Solvable { rounds: 4 });
        assert_eq!(l.empty_cells(), 0);
        assert_eq!(l.export().arrows, medium);
        // two arrows facing each other, and one that is free
        l = level(5, 5, &[(0, 0, "r"), (4, 0, "l"), (0, 4, "r")]);
        assert_eq!(l.check(), CheckResult::Stuck(vec![1, 2]));
        l.reverse(2);
        assert_eq!(l.check(), CheckResult::Solvable { rounds: 2 });
        // an arrow that points at its own body
        assert_eq!(level(5, 5, &[(1, 1, "rrdll"), ]).check(), CheckResult::Solvable { rounds: 1 });
        assert_eq!(level(5, 5, &[(0, 0, "rrrddllu")]).check(), CheckResult::Stuck(vec![1]));
    }

    /// Reads a level back and exports it again.
    fn decode(data: &[u8]) -> ExportLevel {
        Level::from_blt_data(data).unwrap().export()
    }

    #[test]
    fn blt_data_of_a_known_level() {
        let medium = [
            (0, 2, "uu"), (1, 0, "dd"), (0, 4, "urrrdru"), (2, 2, "urr"),
            (3, 2, "r"), (2, 4, "l"), (2, 0, "rr"),
        ];
        let data = level(5, 5, &medium).export().as_blt_data();
        assert_eq!(data, [0x41, 0x52, 0x05, 0x05, 0x07, 0x00, 0x62, 0xA4, 0x10, 0xA2, 0x56, 0x04, 0x41, 0xF9, 0xE0]);
    }

    #[test]
    fn blt_data_can_be_read_back() {
        let mut random = 12345u32;
        let mut below = |n: u32| {
            random = random.wrapping_mul(1664525).wrapping_add(1013904223);
            (random >> 8) % n
        };
        for i in 0..500 {
            // random drawings, from almost empty to almost full
            let (width, height) = (2 + below(20), 2 + below(20));
            let mut l = Level::new(width, height);
            for _ in 0..below(80) {
                let start = (below(width), below(height));
                if l.arrow_at(start).is_some() {
                    continue;
                }
                let mut path = vec![start];
                for _ in 0..1 + below(6) {
                    l.extend_path(&mut path, (below(width), below(height)));
                }
                l.add(path);
            }
            let mut expected = l.export();
            // the arrows come back sorted by their first cell
            expected.arrows.sort_by_key(|&(x, y, _)| (y, x));
            assert_eq!(decode(&expected.as_blt_data()), expected, "level {i}");
        }
        // the largest level, and an arrow with more than 255 directions
        let mut l = Level::new(99, 99);
        let mut path = vec![(0, 0)];
        for y in 0..99 {
            let (from, to) = if y % 2 == 0 { (0, 98) } else { (98, 0) };
            l.extend_path(&mut path, (from, y));
            l.extend_path(&mut path, (to, y));
        }
        assert_eq!(path.len(), 99 * 99);
        l.add(path);
        assert_eq!(decode(&l.export().as_blt_data()), l.export());
    }

    #[test]
    fn invalid_blt_data_is_rejected() {
        let error = |data: &[u8]| Level::from_blt_data(data).unwrap_err();
        let good = level(5, 5, &[(0, 0, "rrd"), (4, 4, "ul")]).export().as_blt_data();
        assert!(Level::from_blt_data(&good).is_ok());
        for length in 0..good.len() {
            assert!(Level::from_blt_data(&good[..length]).is_err(), "cut to {length} bytes");
        }
        assert!(error(&[good.as_slice(), &[0]].concat()).contains("extra data"));
        assert!(error(b"XR\x05\x05\0\0\0\0\0\0").contains("'AR'"));
        assert!(error(b"AR\x05\x00\0\0").contains("5 x 0"));
        assert!(error(b"AR\x64\x05\0\0").contains("100 x 5"));
        // start, up
        assert!(error(&[b'A', b'R', 5, 5, 0, 0, 0b1000_0000]).contains("leaves the level"));
        // start, right, then turn right three times: back to the first cell
        assert!(error(&[b'A', b'R', 5, 5, 0, 0, 0b1010_1010, 0b1000_0000]).contains("crosses"));
        // whatever the data is, there is an answer and not a panic
        let mut random = 99u32;
        for _ in 0..20_000 {
            let mut data = b"AR\x05\x05\0\0".to_vec();
            for _ in 0..12 {
                random = random.wrapping_mul(1664525).wrapping_add(1013904223);
                data.push((random >> 16) as u8);
            }
            let _ = Level::from_blt_data(&data);
        }
    }

    #[test]
    fn solve_moves_is_zero_for_stuck_levels() {
        assert_eq!(level(5, 5, &[(0, 0, "r"), (4, 0, "l")]).export().solve_moves, 0);
        assert_eq!(level(5, 5, &[(0, 0, "r"), (4, 1, "l")]).export().solve_moves, 2);
        assert_eq!(Level::new(5, 5).export().solve_moves, 0);
    }

    #[test]
    fn reverse_swaps_head_and_tail() {
        let mut l = level(5, 5, &[(2, 2, "lurr")]);
        l.reverse(1);
        assert_eq!(l.export().arrows, vec![(3, 1, "lldr")]);
    }

    #[test]
    fn resize_removes_only_what_no_longer_fits() {
        let mut l = level(5, 5, &[(0, 0, "r"), (3, 3, "r")]);
        assert_eq!(l.outside(4, 5), [2]);
        l.resize(4, 5);
        assert_eq!(l.export(), ExportLevel { size: (4, 5), arrows: vec![(0, 0, "r")], solve_moves: 1 });
    }
}
