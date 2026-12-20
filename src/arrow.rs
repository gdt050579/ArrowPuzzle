use appcui::prelude::*;



pub struct Arrow {
    pub pos: Point,
    pub parts: Vec<Direction>,
}

impl Arrow {
    pub fn from_string_repr(point: Point, repr: &str) -> Self {
        let mut parts = Vec::new();
        for c in repr.chars() {
            match c {
                'U' | 'u' => parts.push(Direction::Up),
                'D' | 'd' => parts.push(Direction::Down),
                'L' | 'l' => parts.push(Direction::Left),
                'R' | 'r' => parts.push(Direction::Right),
                _ => panic!("Invalid direction: {}", c),
            }
        }
        Self { pos: point, parts }
    }
    pub fn move_next(&mut self) {
        if let Some(first) = self.parts.first() {
            self.pos = first.next_pos(self.pos);
        }
        if let Some(last) = self.parts.last() {
            self.parts.push(*last);
            self.parts.remove(0);
        }
    }
    pub fn paint(&self, surface: &mut Surface, attr: CharAttribute) {
        if self.parts.is_empty() {
            return;
        }

        let mut pos = self.pos;
        for (i, dir) in self.parts.iter().enumerate() {
            let glyph = if i + 1 == self.parts.len() {
                dir.triangle()
            } else if i == 0 {
                dir.line()
            } else {
                Direction::line_between(self.parts[i - 1].opposite(), *dir)
            };
            surface.write_char(pos.x, pos.y, Character::with_attributes(glyph, attr));
            pos = dir.next_pos(pos);
        }
    }
}

#[derive(Clone, Copy)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}


impl Direction {
    fn next_pos(&self, pos: Point) -> Point {
        match self {
            Direction::Up => Point::new(pos.x, pos.y - 1),
            Direction::Down => Point::new(pos.x, pos.y + 1),
            Direction::Left => Point::new(pos.x - 1, pos.y),
            Direction::Right => Point::new(pos.x + 1, pos.y),
        }
    }
    fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    fn line(self) -> SpecialChar {
        match self {
            Direction::Left | Direction::Right => SpecialChar::BoxHorizontalSingleLine,
            Direction::Up | Direction::Down => SpecialChar::BoxVerticalSingleLine,
        }
    }

    fn triangle(self) -> SpecialChar {
        match self {
            Direction::Up => SpecialChar::ArrowUp,
            Direction::Down => SpecialChar::ArrowDown,
            Direction::Left => SpecialChar::ArrowLeft,
            Direction::Right => SpecialChar::ArrowRight,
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


