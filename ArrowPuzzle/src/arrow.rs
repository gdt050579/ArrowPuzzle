use appcui::prelude::*;

pub struct Arrow {
    pub pos: Point,
    pub parts: Vec<ArrowPart>,
    pub start: usize,
}

impl Arrow {
    pub fn new(point: Point) -> Self {
        Self {
            pos: point,
            parts: Vec::new(),
            start: 0,
        }
    }
    /// Creates an arrow from the format used by `ExportLevel`: the position of the tail and one
    /// letter (`l`, `r`, `u` or `d`) for each step from the tail to the head.
    pub fn from_directions(point: Point, directions: &str) -> Self {
        let mut arrow = Self::new(point);
        // A part is a cell and the direction in which the arrow leaves it. There is one more cell
        // than steps: the head, which points in the direction of the last step.
        let last = directions.chars().last();
        for dir in directions
            .chars()
            .chain(last)
            .filter_map(Direction::from_letter)
        {
            arrow.add_part(dir);
        }
        arrow
    }
    #[inline(always)]
    pub fn head(&self) -> Option<&ArrowPart> {
        self.parts.last()
    }
    pub fn reset(&mut self, point: Point) {
        self.pos = point;
        self.parts.clear();
        self.start = 0;
    }
    pub fn parts_count(&self) -> usize {
        self.parts.len().saturating_sub(self.start)
    }
    pub fn add_part(&mut self, dr: Direction) {
        self.parts.push(ArrowPart::new(dr));
        self.update_parts();
    }
    pub fn move_next(&mut self) {
        if let Some(last) = self.parts.last() {
            self.parts.push(*last);
            self.start += 1;
            self.update_parts();
        }
    }
    pub fn move_back(&mut self) -> bool {
        if self.start > 0 {
            self.start -= 1;
            self.parts.pop();
            self.update_parts();
            true
        } else {
            false
        }
    }
    pub fn paint(&self, surface: &mut Surface, attr: CharAttribute, attr_trail: CharAttribute, origin: Point) {
        if self.parts.is_empty() {
            return;
        }
        for (i, part) in self.parts.iter().enumerate() {
            let a = if i < self.start {
                attr_trail
            } else {
                attr
            };
            surface.write_char(
                part.x as i32 + origin.x as i32,
                part.y as i32 + origin.y as i32,
                Character::with_attributes(part.glyph, a),
            );
        }
    }
    fn update_parts(&mut self) {
        if self.parts.is_empty() {
            return;
        }
        let mut prev_part = self.parts[0];
        let len = self.parts.len();
        for i in 0..len {
            let mut part = self.parts[i];
            if i == 0 {
                part.x = self.pos.x as i16;
                part.y = self.pos.y as i16;
            } else {
                let pos = prev_part.next_pos();
                part.x = pos.x as i16;
                part.y = pos.y as i16;
            }
            part.glyph = if i + 1 == len {
                part.dir.triangle().into()
            } else if i == 0 {
                part.dir.tail()
            } else {
                Direction::line_between(part.dir, prev_part.dir.opposite()).into()
            };
            self.parts[i] = part;
            prev_part = part;
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn from_letter(letter: char) -> Option<Self> {
        match letter {
            'u' => Some(Direction::Up),
            'd' => Some(Direction::Down),
            'l' => Some(Direction::Left),
            'r' => Some(Direction::Right),
            _ => None,
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    /// Half of a line, from the middle of the cell towards the next one. With a full line, two
    /// arrows whose tails are next to each other would look like a single one.
    fn tail(self) -> char {
        match self {
            Direction::Up => '╵',
            Direction::Down => '╷',
            Direction::Left => '╴',
            Direction::Right => '╶',
        }
    }

    pub fn triangle(self) -> SpecialChar {
        match self {
            Direction::Up => SpecialChar::TriangleUp,
            Direction::Down => SpecialChar::TriangleDown,
            Direction::Left => SpecialChar::TriangleLeft,
            Direction::Right => SpecialChar::TriangleRight,
        }
    }
    fn line_between(from: Direction, to: Direction) -> SpecialChar {
        match (from, to) {
            (Direction::Left, Direction::Right) | (Direction::Right, Direction::Left) => {
                SpecialChar::BoxHorizontalSingleLine
            }
            (Direction::Up, Direction::Down) | (Direction::Down, Direction::Up) => {
                SpecialChar::BoxVerticalSingleLine
            }
            (Direction::Down, Direction::Right) | (Direction::Right, Direction::Down) => {
                SpecialChar::BoxTopLeftCornerSingleLine
            }
            (Direction::Down, Direction::Left) | (Direction::Left, Direction::Down) => {
                SpecialChar::BoxTopRightCornerSingleLine
            }
            (Direction::Up, Direction::Right) | (Direction::Right, Direction::Up) => {
                SpecialChar::BoxBottomLeftCornerSingleLine
            }
            (Direction::Up, Direction::Left) | (Direction::Left, Direction::Up) => {
                SpecialChar::BoxBottomRightCornerSingleLine
            }
            (Direction::Left, Direction::Left) | (Direction::Right, Direction::Right) => {
                SpecialChar::BoxHorizontalSingleLine
            }
            (Direction::Up, Direction::Up) | (Direction::Down, Direction::Down) => {
                SpecialChar::BoxVerticalSingleLine
            }
        }
    }
}

#[derive(Clone, Copy)]
pub struct ArrowPart {
    dir: Direction,
    x: i16,
    y: i16,
    glyph: char,
}

impl ArrowPart {
    pub fn new(dir: Direction) -> Self {
        Self {
            dir,
            x: 0,
            y: 0,
            glyph: ' ',
        }
    }
    pub fn point(&self) -> Point {
        Point::new(self.x as i32, self.y as i32)
    }
    fn next_pos(&self) -> Point {
        match self.dir {
            Direction::Up => Point::new(self.x as i32, self.y as i32 - 1),
            Direction::Down => Point::new(self.x as i32, self.y as i32 + 1),
            Direction::Left => Point::new(self.x as i32 - 1, self.y as i32),
            Direction::Right => Point::new(self.x as i32 + 1, self.y as i32),
        }
    }
}
