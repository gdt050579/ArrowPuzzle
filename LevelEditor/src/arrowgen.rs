//! Generates the arrows of a level, for a given shape and difficulty.
//!
//! This is the generator of the `arrow_levels` project, with the same results for the same seed,
//! but much faster on large levels (see `Limits`).
//!
//! Rules:
//!  * The shape (the usable cells) is completely filled with arrows.
//!  * An arrow is a path of at least two cells (tail..head); the head points along the last step.
//!  * An arrow can be removed if the straight ray from its head to the edge of the grid hits no
//!    other remaining arrow. The ray goes over cells that are not part of the shape.
//!
//! Removing an arrow never blocks another one, so a puzzle can be solved if and only if removing
//! whatever is free, in any order, clears the board. The generator builds levels in reverse
//! removal order, so that every level can be solved by construction.

use std::time::{Duration, Instant};

/// The search stops after this time and gives the best level found so far...
const TIME_LIMIT: Duration = Duration::from_millis(1500);
/// ... or gives up after this time, if it has not found any.
const GIVE_UP: Duration = Duration::from_secs(10);

/// Tiny seedable xorshift64* RNG: same seed => same level (use level number as seed).
#[derive(Clone)]
struct Rng(u64);
impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
    fn chance(&mut self, p: f32) -> bool {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32 <= p
    }
    fn range(&mut self, lo: usize, hi: usize) -> usize {
        lo + self.below(hi - lo + 1)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}
impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];
    fn delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }
}

type Pos = (i32, i32);

/// Which cells of the (w x h) grid are part of the level.
#[derive(Clone)]
struct Shape {
    w: usize,
    h: usize,
    cells: Vec<bool>,
}
impl Shape {
    fn new((w, h): (u32, u32), is_usable: impl Fn((u32, u32)) -> bool) -> Shape {
        let cells = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(is_usable).collect();
        Shape { w: w as usize, h: h as usize, cells }
    }
    fn contains(&self, p: Pos) -> bool {
        p.0 >= 0 && p.1 >= 0 && (p.0 as usize) < self.w && (p.1 as usize) < self.h
            && self.cells[p.1 as usize * self.w + p.0 as usize]
    }
    fn in_bounds(&self, p: Pos) -> bool {
        p.0 >= 0 && p.1 >= 0 && (p.0 as usize) < self.w && (p.1 as usize) < self.h
    }
    fn count(&self) -> usize {
        self.cells.iter().filter(|c| **c).count()
    }
    fn idx(&self, p: Pos) -> usize {
        p.1 as usize * self.w + p.0 as usize
    }
}

/// `cells` runs tail -> head. The head points in `dir`.
#[derive(Clone)]
struct Arrow {
    cells: Vec<Pos>,
    dir: Dir,
}
impl Arrow {
    fn head(&self) -> Pos {
        *self.cells.last().unwrap()
    }
}

#[derive(Clone)]
struct Level {
    shape: Shape,
    arrows: Vec<Arrow>,
}

struct Analysis {
    solvable: bool,
    /// 0.0 (trivial) .. ~1.0 (hard)
    score: f32,
}

impl Level {
    fn owner_grid(&self) -> Vec<Option<usize>> {
        let mut g = vec![None; self.shape.w * self.shape.h];
        for (i, a) in self.arrows.iter().enumerate() {
            for &c in &a.cells {
                g[self.shape.idx(c)] = Some(i);
            }
        }
        g
    }

    /// Distinct arrows (incl. itself if it self-blocks) standing in arrow `i`'s ray.
    fn blockers(&self, i: usize, owner: &[Option<usize>]) -> Vec<usize> {
        let a = &self.arrows[i];
        let (dx, dy) = a.dir.delta();
        let mut p = a.head();
        let mut out = Vec::new();
        loop {
            p = (p.0 + dx, p.1 + dy);
            if !self.shape.in_bounds(p) {
                break;
            }
            if let Some(o) = owner[self.shape.idx(p)] {
                if !out.contains(&o) {
                    out.push(o);
                }
            }
        }
        out
    }

    /// Greedy solve (complete, because removals are monotone) + difficulty metrics.
    fn analyse(&self) -> Analysis {
        let owner = self.owner_grid();
        let n = self.arrows.len();
        let deps: Vec<Vec<usize>> = (0..n).map(|i| self.blockers(i, &owner)).collect();
        let mut removed = vec![false; n];
        let (mut left, mut depth, mut free0) = (n, 0, 0);
        while left > 0 {
            let layer: Vec<usize> = (0..n)
                .filter(|&i| !removed[i] && deps[i].iter().all(|&d| removed[d] && d != i))
                .collect();
            if layer.is_empty() {
                break; // deadlock => unsolvable
            }
            if depth == 0 {
                free0 = layer.len();
            }
            for i in &layer {
                removed[*i] = true;
            }
            left -= layer.len();
            depth += 1;
        }
        let avg_blockers = deps.iter().map(|d| d.len()).sum::<usize>() as f32 / n.max(1) as f32;
        // Heuristic score in 0..1 (normalised from measured ranges, tune for your boards):
        // few free moves, many blockers per ray and tall dependency chains = hard.
        let nn = n.max(1) as f32;
        let free_n = ((0.8 - free0 as f32 / nn) / 0.6).clamp(0.0, 1.0);
        let block_n = (avg_blockers / 3.0).clamp(0.0, 1.0);
        let depth_n = ((depth as f32 / nn.sqrt() - 0.4) / 0.9).clamp(0.0, 1.0);
        let score = 0.4 * free_n + 0.3 * block_n + 0.3 * depth_n;
        Analysis { solvable: left == 0, score }
    }

}

struct Params {
    min_len: usize,
    max_len: usize,
    /// Probability that the body turns at each step (0 = straight lines).
    turn_prob: f32,
    /// -1 = heads prefer the nearest edge (short rays, easy) .. +1 = prefer the longest ray
    /// (long rays cross many arrows => deep dependency chains, hard).
    ray_bias: f32,
}
impl Params {
    /// difficulty in 0..=1
    fn from_difficulty(d: f32) -> Params {
        let d = d.clamp(0.0, 1.0);
        Params {
            min_len: 2,
            max_len: 12 - (d * 7.0) as usize,
            turn_prob: 0.10 + 0.40 * d,
            ray_bias: -1.0 + 2.0 * d,
        }
    }
}

const NONE: usize = usize::MAX;

/// How many cells are tried for the next arrow, starting with the most constrained ones.
const CELLS_TO_TRY: usize = 60;
/// How many times an attempt can go back before it is abandoned.
const MAX_UNDOS: usize = 300;

/// The first and the last covered cell of every row and column. They tell at once if anything
/// stands between a free cell and an edge, without walking over all the cells in between.
#[derive(Clone)]
struct Limits {
    rows: Vec<(i32, i32)>,
    columns: Vec<(i32, i32)>,
}
impl Limits {
    const EMPTY: (i32, i32) = (i32::MAX, i32::MIN);

    fn new(shape: &Shape) -> Self {
        Limits { rows: vec![Self::EMPTY; shape.h], columns: vec![Self::EMPTY; shape.w] }
    }
    fn cover(&mut self, cells: &[Pos]) {
        for &(x, y) in cells {
            let row = &mut self.rows[y as usize];
            *row = (row.0.min(x), row.1.max(x));
            let column = &mut self.columns[x as usize];
            *column = (column.0.min(y), column.1.max(y));
        }
    }
    /// `(x, y)` must be free.
    fn is_ray_clear(&self, (x, y): Pos, d: Dir) -> bool {
        match d {
            Dir::Up => y < self.columns[x as usize].0,
            Dir::Down => y > self.columns[x as usize].1,
            Dir::Left => x < self.rows[y as usize].0,
            Dir::Right => x > self.rows[y as usize].1,
        }
    }
}

struct Builder<'a> {
    shape: &'a Shape,
    owner: Vec<usize>,
    limits: Limits,
    arrows: Vec<Arrow>,
    uncovered: usize,
    undos_left: usize,
}

impl<'a> Builder<'a> {
    fn ray_clear(&self, head: Pos, d: Dir) -> bool {
        self.limits.is_ray_clear(head, d)
    }

    /// Directions a head at `p` may point: those with a clear ray.
    fn valid_dirs(&self, p: Pos) -> Vec<Dir> {
        Dir::ALL.iter().copied().filter(|&d| self.ray_clear(p, d)).collect()
    }

    fn ray_len(&self, head: Pos, d: Dir) -> usize {
        let (dx, dy) = d.delta();
        let mut p = head;
        let mut n = 0;
        loop {
            p = (p.0 + dx, p.1 + dy);
            if !self.shape.in_bounds(p) {
                return n;
            }
            n += 1;
        }
    }

    fn free(&self, p: Pos) -> bool {
        self.shape.contains(p) && self.owner[self.shape.idx(p)] == NONE
    }

    fn place(&mut self, a: Arrow) {
        let id = self.arrows.len();
        for &c in &a.cells {
            self.owner[self.shape.idx(c)] = id;
            self.uncovered -= 1;
        }
        self.limits.cover(&a.cells);
        self.arrows.push(a);
    }

    /// Way out of a dead end: removes a few of the last arrows, to continue differently. The other
    /// arrows are not affected, because each one was placed without knowing about the later ones.
    fn undo(&mut self, rng: &mut Rng) -> bool {
        if self.undos_left == 0 || self.arrows.is_empty() {
            return false;
        }
        self.undos_left -= 1;
        let count = rng.range(1, 10).min(self.arrows.len());
        for a in self.arrows.split_off(self.arrows.len() - count) {
            for c in a.cells {
                self.owner[self.shape.idx(c)] = NONE;
                self.uncovered += 1;
            }
        }
        self.limits = Limits::new(self.shape);
        for a in &self.arrows {
            self.limits.cover(&a.cells);
        }
        true
    }

    /// Uncovered cells ranked most-constrained first (fewest clear directions), random among ties.
    /// Err(cell) if some cell has no clear direction at all.
    fn ranked_cells(&self, rng: &mut Rng) -> Result<Vec<(Pos, Vec<Dir>)>, Pos> {
        let mut all: Vec<(u64, Pos, Vec<Dir>)> = Vec::new();
        for y in 0..self.shape.h as i32 {
            for x in 0..self.shape.w as i32 {
                if !self.free((x, y)) {
                    continue;
                }
                let dirs = self.valid_dirs((x, y));
                if dirs.is_empty() {
                    return Err((x, y));
                }
                all.push((rng.next_u64(), (x, y), dirs));
            }
        }
        all.sort_by_key(|(r, _, d)| (d.len(), *r));
        Ok(all.into_iter().map(|(_, p, d)| (p, d)).collect())
    }

    /// Find an arrow that covers `cell` (as its tail) without stranding any other cell.
    fn arrow_for(&self, cell: Pos, dirs: &[Dir], p: &Params, rng: &mut Rng) -> Option<Arrow> {
        for a in self.grow_tail(cell, p, rng).into_iter().take(40) {
            if self.viable(&a) {
                return Some(a);
            }
        }
        // 1-cell arrow (merged into a neighbour afterwards)
        for &d in dirs {
            let a = Arrow { cells: vec![cell], dir: d };
            if self.viable(&a) {
                return Some(a);
            }
        }
        None
    }

    /// Does the ray from `head` in direction `d` run into the arrow's own body?
    fn ray_hits_body(&self, body: &[Pos], head: Pos, d: Dir) -> bool {
        let (dx, dy) = d.delta();
        let mut p = head;
        loop {
            p = (p.0 + dx, p.1 + dy);
            if !self.shape.in_bounds(p) {
                return false;
            }
            if body.contains(&p) {
                return true;
            }
        }
    }

    /// Grow an arrow whose TAIL is `c`: random self-avoiding walks over free cells. Every prefix
    /// (length >= 2) whose head, pointing along the last step, has a clear ray is a candidate.
    /// Candidates are picked by closeness to a random target length and by the ray bias.
    fn grow_tail(&self, c: Pos, p: &Params, rng: &mut Rng) -> Vec<Arrow> {
        let target = rng.range(p.min_len.max(2), p.max_len.max(2));
        let mut cands: Vec<(Arrow, f32)> = Vec::new();
        for _ in 0..24 {
            let mut cells = vec![c];
            let mut heading: Option<Dir> = None;
            while cells.len() < p.max_len.max(2) {
                let end = *cells.last().unwrap();
                let step = |d: Dir| (end.0 + d.delta().0, end.1 + d.delta().1);
                let opts: Vec<Dir> = Dir::ALL
                    .iter()
                    .copied()
                    .filter(|&d| self.free(step(d)) && !cells.contains(&step(d)))
                    .collect();
                if opts.is_empty() {
                    break;
                }
                let d = match heading {
                    Some(h) if opts.contains(&h) && !rng.chance(p.turn_prob) => h,
                    _ => opts[rng.below(opts.len())],
                };
                heading = Some(d);
                cells.push(step(d));
                let head = *cells.last().unwrap();
                if self.ray_clear(head, d) && !self.ray_hits_body(&cells, head, d) {
                    let closeness = 1.0 / (1.0 + (cells.len() as f32 - target as f32).abs());
                    let bias = (self.ray_len(head, d) as f32 + 1.0).powf(p.ray_bias * 4.0);
                    cands.push((Arrow { cells: cells.clone(), dir: d }, closeness * bias));
                }
            }
        }
        // weighted random ordering (Efraimidis-Spirakis): best candidates first, but randomised
        let mut keyed: Vec<(f32, Arrow)> = cands
            .into_iter()
            .map(|(a, w)| {
                let u = ((rng.next_u64() >> 40) as f32 + 1.0) / ((1u64 << 24) as f32 + 1.0);
                (u.powf(1.0 / w.max(1e-6)), a)
            })
            .collect();
        keyed.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());
        keyed.into_iter().map(|(_, a)| a).collect()
    }

    /// Lookahead: would placing `a` leave a cell without any clear direction? Such a cell could
    /// never be covered.
    fn viable(&self, a: &Arrow) -> bool {
        let mut limits = self.limits.clone();
        limits.cover(&a.cells);
        (0..self.shape.h as i32).flat_map(|y| (0..self.shape.w as i32).map(move |x| (x, y))).all(|p| {
            !self.free(p) || Dir::ALL.iter().any(|&d| limits.is_ray_clear(p, d)) || a.cells.contains(&p)
        })
    }

    /// Repair: glue an orphan cell onto the tail of an adjacent arrow, keep only if still solvable.
    fn try_attach(&mut self, c: Pos) -> bool {
        for i in 0..self.arrows.len() {
            let tail = self.arrows[i].cells[0];
            let adj = (tail.0 - c.0).abs() + (tail.1 - c.1).abs() == 1;
            if !adj {
                continue;
            }
            let dir = self.arrows[i].dir;
            if self.arrows[i].cells.len() == 1 {
                // the head must point along the only step
                self.arrows[i].dir = dir_between(c, tail);
            }
            self.arrows[i].cells.insert(0, c);
            self.owner[self.shape.idx(c)] = i;
            let lvl = Level { shape: self.shape.clone(), arrows: self.arrows.clone() };
            if lvl.analyse().solvable {
                self.uncovered -= 1;
                self.limits.cover(&[c]);
                return true;
            }
            self.arrows[i].cells.remove(0);
            self.arrows[i].dir = dir;
            self.owner[self.shape.idx(c)] = NONE;
        }
        false
    }
}

fn adjacent(a: Pos, b: Pos) -> bool {
    (a.0 - b.0).abs() + (a.1 - b.1).abs() == 1
}
fn dir_between(from: Pos, to: Pos) -> Dir {
    match (to.0 - from.0, to.1 - from.1) {
        (0, -1) => Dir::Up,
        (0, 1) => Dir::Down,
        (-1, 0) => Dir::Left,
        _ => Dir::Right,
    }
}

/// Every arrow must have a head and at least one tail cell. Fix 1-cell arrows by
/// (A) extending a neighbour's tail over them, (B) taking a neighbour's tail cell,
/// (C) pairing two adjacent singles, or (D) extending a neighbour's head. A fix is kept only if the level stays solvable.
fn merge_singletons(level: &mut Level) -> bool {
    loop {
        let Some(si) = level.arrows.iter().position(|a| a.cells.len() == 1) else {
            return true;
        };
        let c = level.arrows[si].cells[0];
        let base = level.arrows.clone();
        let mut cands: Vec<Vec<Arrow>> = Vec::new();

        // (A) shortest neighbours first, so arrows don't snowball
        let mut order: Vec<usize> = (0..base.len())
            .filter(|&i| i != si && base[i].cells.len() > 1 && adjacent(base[i].cells[0], c))
            .collect();
        order.sort_by_key(|&i| base[i].cells.len());
        for i in order {
            let mut v = base.clone();
            v[i].cells.insert(0, c);
            v[si].cells.clear();
            cands.push(v);
        }
        // (B) steal a tail cell from a longer neighbour; the single becomes [stolen, c]
        for i in 0..base.len() {
            if i != si && base[i].cells.len() >= 3 && adjacent(base[i].cells[0], c) {
                let mut v = base.clone();
                let t = v[i].cells.remove(0);
                v[si] = Arrow { cells: vec![t, c], dir: dir_between(t, c) };
                cands.push(v);
            }
        }
        // (D) extend a neighbour's head over the single; the head now points along the new segment
        for i in 0..base.len() {
            if i != si && base[i].cells.len() > 1 && adjacent(base[i].head(), c) {
                let mut v = base.clone();
                let d = dir_between(base[i].head(), c);
                v[i].cells.push(c);
                v[i].dir = d;
                v[si].cells.clear();
                cands.push(v);
            }
        }
        // (C) pair with another single, either orientation
        for j in 0..base.len() {
            if j != si && base[j].cells.len() == 1 && adjacent(base[j].cells[0], c) {
                let d = base[j].cells[0];
                for (tail, head) in [(c, d), (d, c)] {
                    let mut v = base.clone();
                    v[j].cells.clear();
                    v[si] = Arrow { cells: vec![tail, head], dir: dir_between(tail, head) };
                    cands.push(v);
                }
            }
        }

        let mut fixed = false;
        for mut v in cands {
            v.retain(|a| !a.cells.is_empty());
            let trial = Level { shape: level.shape.clone(), arrows: v };
            if trial.analyse().solvable {
                *level = trial;
                fixed = true;
                break;
            }
        }
        if !fixed {
            return false;
        }
    }
}

/// One construction attempt. Arrows are placed in REVERSE removal order: every new arrow's
/// ray must be clear of everything already placed, later arrows may block it freely.
fn attempt(shape: &Shape, p: &Params, rng: &mut Rng, give_up: Instant) -> Option<Level> {
    let mut b = Builder {
        shape,
        owner: vec![NONE; shape.w * shape.h],
        limits: Limits::new(shape),
        arrows: Vec::new(),
        uncovered: shape.count(),
        undos_left: MAX_UNDOS,
    };
    while b.uncovered > 0 {
        if Instant::now() > give_up {
            return None;
        }
        match b.ranked_cells(rng) {
            Ok(cells) => {
                // Usually the most constrained cell works. If not (e.g. another cell's only ray
                // passes through it, so that cell must be placed first), try the next ones.
                let mut placed = false;
                for (cell, dirs) in cells.into_iter().take(CELLS_TO_TRY) {
                    if let Some(arrow) = b.arrow_for(cell, &dirs, p, rng) {
                        b.place(arrow);
                        placed = true;
                        break;
                    }
                }
                if !placed && !b.undo(rng) {
                    return None;
                }
            }
            Err(orphan) => {
                if !b.try_attach(orphan) && !b.undo(rng) {
                    return None;
                }
            }
        }
    }
    let mut level = Level { shape: shape.clone(), arrows: b.arrows };
    if merge_singletons(&mut level) {
        Some(level)
    } else {
        None
    }
}

/// Fills the usable cells of a level with arrows; the result is a list of paths, from the tail to
/// the head. `difficulty` is between 0 and 1. The same `seed` gives the same arrows, unless the
/// level is so large that the time limit is reached.
///
/// Several levels are generated, and the one whose measured difficulty is the closest is kept.
pub fn generate(
    size: (u32, u32),
    is_usable: impl Fn((u32, u32)) -> bool,
    difficulty: f32,
    seed: u64,
) -> Result<Vec<Vec<(u32, u32)>>, String> {
    let shape = Shape::new(size, is_usable);
    if shape.count() == 0 {
        return Err("There are no points to draw on.".to_string());
    }
    let all = (0..shape.h as i32).flat_map(|y| (0..shape.w as i32).map(move |x| (x, y)));
    let alone = all.filter(|&p| shape.contains(p)).find(|&(x, y)| {
        !Dir::ALL.iter().any(|d| shape.contains((x + d.delta().0, y + d.delta().1)))
    });
    if let Some((x, y)) = alone {
        return Err(format!("The point {x},{y} has no neighbour, and an arrow needs two cells."));
    }

    let start = Instant::now();
    let params = Params::from_difficulty(difficulty);
    let mut rng = Rng::new(seed);
    let mut best: Option<(f32, Level)> = None;
    let (mut tries, mut found) = (0, 0);
    while tries < 400 && found < 12 {
        let limit = if best.is_some() { TIME_LIMIT } else { GIVE_UP };
        if start.elapsed() > limit {
            break;
        }
        tries += 1;
        if let Some(l) = attempt(&shape, &params, &mut rng, start + limit) {
            found += 1;
            let err = (l.analyse().score - difficulty).abs();
            if best.as_ref().is_none_or(|(e, _)| err < *e) {
                best = Some((err, l));
            }
        }
    }
    let (_, level) = best.ok_or("No level was found for this shape. You can try again,\nor change the narrow parts, which are hard to fill.")?;
    let to_cells = |a: Arrow| a.cells.into_iter().map(|(x, y)| (x as u32, y as u32)).collect();
    Ok(level.arrows.into_iter().map(to_cells).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{CheckResult, Level};

    fn fill(level: &Level, difficulty: f32, seed: u64) -> Level {
        let arrows = generate(level.size(), |p| !level.is_cleared(p), difficulty, seed).unwrap();
        let mut level = level.clone();
        level.set_arrows(arrows);
        level
    }

    /// A level where only the '#' cells are usable.
    fn shape(rows: &[&str]) -> Level {
        let mut level = Level::new(rows[0].len() as u32, rows.len() as u32);
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                level.set_cleared((x as u32, y as u32), c != '#');
            }
        }
        level
    }

    #[test]
    fn same_result_as_the_arrow_levels_project() {
        let level = fill(&Level::new(5, 5), 0.5, 42);
        assert_eq!(level.export().as_base64(), "QVIFBQcAYqQQolYEQfng");
    }

    #[test]
    fn shapes_are_filled_and_can_be_solved() {
        let shapes = [
            Level::new(2, 2),
            Level::new(9, 4),
            Level::new(12, 12),
            shape(&["##.##", "#####", "#####", ".###.", "..#.."]),
            shape(&["######", "#....#", "#.##.#", "#.##.#", "#....#", "######"]),
            // two separate parts
            shape(&["##..", "##..", "..##", "..##"]),
        ];
        for (i, empty) in shapes.iter().enumerate() {
            for difficulty in [0.0, 0.3, 0.7, 1.0] {
                for seed in 0..10 {
                    let level = fill(empty, difficulty, seed);
                    let name = format!("shape {i}, difficulty {difficulty}, seed {seed}");
                    assert!(matches!(level.check(), CheckResult::Solvable { .. }), "{name}");
                    let cells: Vec<_> = level.arrows().iter().flat_map(|a| a.cells.clone()).collect();
                    let unique: std::collections::HashSet<_> = cells.iter().collect();
                    assert_eq!(cells.len(), unique.len(), "{name}");
                    assert!(cells.iter().all(|&c| !level.is_cleared(c)), "{name}");
                    assert_eq!(level.empty_cells(), 0, "{name}");
                    for a in level.arrows() {
                        assert!(a.cells.windows(2).all(|w| w[0].0.abs_diff(w[1].0) + w[0].1.abs_diff(w[1].1) == 1));
                    }
                }
            }
        }
    }

    #[test]
    fn harder_levels_need_more_rounds() {
        let rounds = |difficulty| -> usize {
            (0..10)
                .map(|seed| match fill(&Level::new(10, 10), difficulty, seed).check() {
                    CheckResult::Solvable { rounds } => rounds,
                    other => panic!("{other:?}"),
                })
                .sum()
        };
        let (easy, medium, hard) = (rounds(0.0), rounds(0.5), rounds(1.0));
        assert!(easy < medium && medium < hard, "{easy} {medium} {hard}");
    }

    #[test]
    fn impossible_shapes() {
        let error = |level: Level| generate(level.size(), |p| !level.is_cleared(p), 0.5, 1).unwrap_err();
        assert!(error(shape(&["..", ".."])).contains("no points"));
        assert!(error(shape(&["##.", "...", "..#"])).contains("2,2 has no neighbour"));
        // every arm needs the middle cell
        assert!(error(shape(&[".#.", "###", ".#."])).contains("No level was found"));
    }
}
