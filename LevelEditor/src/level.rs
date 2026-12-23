//! The level being edited and the puzzle rules. Nothing in this file depends on the UI.

use level_data::ExportLevel;
use std::collections::HashSet;

/// A cell, 0-based from the top-left corner (y grows downwards).
pub type Pos = (u32, u32);

/// Limits of the editor for the width and the height of a level.
pub const MIN_SIZE: u32 = 2;
pub const MAX_SIZE: u32 = 99;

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

    fn from_letter(letter: char) -> Option<Dir> {
        [Dir::Up, Dir::Down, Dir::Left, Dir::Right].into_iter().find(|d| d.letter() == letter)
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
    /// Cells outside the shape of the level: no arrow can start there or go through them.
    /// They exist only in the editor, `ExportLevel` does not store them.
    cleared: HashSet<Pos>,
}

impl Level {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            size: (width, height),
            arrows: Vec::new(),
            next_id: 1,
            cleared: HashSet::new(),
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
        self.usable_cells() - used
    }

    /// The cells that are not cleared, with or without an arrow.
    pub fn usable_cells(&self) -> usize {
        (self.size.0 * self.size.1) as usize - self.cleared.len()
    }

    pub fn is_cleared(&self, pos: Pos) -> bool {
        self.cleared.contains(&pos)
    }

    pub fn has_cleared_cells(&self) -> bool {
        !self.cleared.is_empty()
    }

    /// Clears a cell, or makes it usable again. A cell that belongs to an arrow does not change.
    pub fn set_cleared(&mut self, pos: Pos, cleared: bool) {
        if !cleared {
            self.cleared.remove(&pos);
        } else if self.arrow_at(pos).is_none() {
            self.cleared.insert(pos);
        }
    }

    /// True if an arrow can be drawn over the cell.
    fn is_free(&self, pos: Pos) -> bool {
        !self.is_cleared(pos) && self.arrow_at(pos).is_none()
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

    /// Replaces all the arrows; the size and the cleared cells stay the same.
    pub fn set_arrows(&mut self, arrows: Vec<Vec<Pos>>) {
        self.arrows.clear();
        self.next_id = 1;
        for cells in arrows {
            self.add(cells);
        }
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
        self.cleared.retain(|&(x, y)| x < width && y < height);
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
    /// * Other arrows and cleared cells are never crossed: a straight line stops in front of them,
    ///   and a line with a corner is not drawn at all if both variants are blocked.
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
            let free = line.iter().take_while(|&&c| self.is_free(c)).count();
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
                .find(|line| line.iter().all(|&c| self.is_free(c)))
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

    /// The opposite of `import`.
    pub fn export(&self) -> ExportLevel {
        ExportLevel {
            size: self.size,
            arrows: self.arrows.iter().map(|a| (a.cells[0].0, a.cells[0].1, a.directions())).collect(),
            solve_moves: match self.check() {
                CheckResult::Solvable { .. } => self.arrows.len() as u16,
                CheckResult::Empty | CheckResult::Stuck(_) => 0,
            },
        }
    }

    /// `solve_moves` is not kept: `export` computes it again, for the edited level.
    pub fn import(data: &ExportLevel) -> Result<Level, String> {
        let (width, height) = data.size;
        let allowed = MIN_SIZE..=MAX_SIZE;
        if !allowed.contains(&width) || !allowed.contains(&height) {
            return Err(format!("The size is {width} x {height}; the editor needs {MIN_SIZE} to {MAX_SIZE}."));
        }
        let mut level = Level::new(width, height);
        for (x, y, directions) in &data.arrows {
            let mut cells = vec![(*x, *y)];
            for letter in directions.chars() {
                let next = Dir::from_letter(letter).and_then(|dir| dir.step(cells[cells.len() - 1], data.size));
                cells.push(next.ok_or_else(|| format!("The arrow from {x},{y} is not valid."))?);
            }
            level.add(cells);
        }
        Ok(level)
    }
}

/// All the cells between two cells, both included, in any direction (not only orthogonal).
pub fn cells_between(from: Pos, to: Pos) -> Vec<Pos> {
    let (dx, dy) = (to.0 as i32 - from.0 as i32, to.1 as i32 - from.1 as i32);
    let steps = dx.abs().max(dy.abs());
    let at = |start: u32, delta: i32, step: i32| {
        // rounded to the nearest cell
        start.wrapping_add_signed((2 * delta * step + steps).div_euclid(2 * steps.max(1)))
    };
    (0..=steps).map(|step| (at(from.0, dx, step), at(from.1, dy, step))).collect()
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
        let arrows = arrows.iter().map(|&(x, y, d)| (x, y, d.to_string())).collect();
        Level::import(&ExportLevel { size: (width, height), arrows, solve_moves: 0 }).unwrap()
    }

    #[test]
    fn exports_the_documented_example() {
        let mut l = Level::new(5, 4);
        l.add(draw(&l, &[(2, 2), (1, 2), (1, 1), (2, 1), (3, 1)]));
        let e = l.export();
        assert_eq!(e.size, (5, 4));
        assert_eq!(e.arrows, vec![(2, 2, "lurr".to_string())]);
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
    fn cleared_cells_are_not_crossed() {
        let mut l = Level::new(5, 5);
        for y in 0..4 {
            l.set_cleared((2, y), true);
        }
        assert_eq!(l.empty_cells(), 21);
        // straight: stops in front of the cleared cell
        assert_eq!(draw(&l, &[(0, 0), (4, 0)]), [(0, 0), (1, 0)]);
        // corner: right-then-down is blocked, so it goes down-then-right
        assert_eq!(draw(&l, &[(1, 3), (3, 4)]), [(1, 3), (1, 4), (2, 4), (3, 4)]);
        l.set_cleared((2, 0), false);
        assert_eq!(draw(&l, &[(1, 0), (3, 0)]), [(1, 0), (2, 0), (3, 0)]);
    }

    #[test]
    fn cells_of_arrows_cannot_be_cleared() {
        let mut l = level(5, 5, &[(0, 0, "r")]);
        l.set_cleared((1, 0), true);
        assert!(!l.is_cleared((1, 0)));
        assert_eq!(l.empty_cells(), 23);
    }

    #[test]
    fn resize_forgets_the_cleared_cells_outside() {
        let mut l = Level::new(5, 5);
        l.set_cleared((4, 4), true);
        l.set_cleared((1, 1), true);
        l.resize(4, 4);
        l.resize(5, 5);
        assert!(l.is_cleared((1, 1)) && !l.is_cleared((4, 4)));
        assert_eq!(l.empty_cells(), 24);
    }

    #[test]
    fn lines_of_cells() {
        assert_eq!(cells_between((2, 2), (2, 2)), [(2, 2)]);
        assert_eq!(cells_between((3, 1), (0, 1)), [(3, 1), (2, 1), (1, 1), (0, 1)]);
        assert_eq!(cells_between((0, 3), (3, 0)), [(0, 3), (1, 2), (2, 1), (3, 0)]);
        assert_eq!(cells_between((0, 0), (4, 2)).len(), 5);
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
        assert_eq!(l.export(), level(5, 5, &medium).export());
        // two arrows facing each other, and one that is free
        l = level(5, 5, &[(0, 0, "r"), (4, 0, "l"), (0, 4, "r")]);
        assert_eq!(l.check(), CheckResult::Stuck(vec![1, 2]));
        l.reverse(2);
        assert_eq!(l.check(), CheckResult::Solvable { rounds: 2 });
        // an arrow that points at its own body
        assert_eq!(level(5, 5, &[(1, 1, "rrdll"), ]).check(), CheckResult::Solvable { rounds: 1 });
        assert_eq!(level(5, 5, &[(0, 0, "rrrddllu")]).check(), CheckResult::Stuck(vec![1]));
    }

    #[test]
    fn import_checks_the_size_and_the_arrows() {
        let import = |size, x, y, d: &str| {
            Level::import(&ExportLevel { size, arrows: vec![(x, y, d.to_string())], solve_moves: 0 })
        };
        assert!(import((99, 2), 0, 0, "r").is_ok());
        assert!(import((100, 5), 0, 0, "r").unwrap_err().contains("100 x 5"));
        assert!(import((5, 1), 0, 0, "r").unwrap_err().contains("5 x 1"));
        assert!(import((5, 5), 0, 0, "ru").is_err());
        assert!(import((5, 5), 0, 0, "rx").is_err());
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
        assert_eq!(l.export().arrows, vec![(3, 1, "lldr".to_string())]);
    }

    #[test]
    fn resize_removes_only_what_no_longer_fits() {
        let mut l = level(5, 5, &[(0, 0, "r"), (3, 3, "r")]);
        assert_eq!(l.outside(4, 5), [2]);
        l.resize(4, 5);
        assert_eq!(l.export(), level(4, 5, &[(0, 0, "r")]).export());
    }
}
