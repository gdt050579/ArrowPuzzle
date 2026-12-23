//! The drawing surface: shows the level and turns mouse drags into arrows, or, with Ctrl, into
//! changes of the shape of the level.

use crate::level::{cells_between, Arrow, Level, Pos};
use appcui::prelude::*;

/// On screen every cell is two characters wide, so that it looks roughly square.
const CELL_WIDTH: i32 = 2;
/// Position of the first cell; the space before it holds the coordinates and the frame.
const LEFT: i32 = 4;
const TOP: i32 = 3;

const COLORS: [Color; 6] = [
    Color::Aqua,
    Color::Yellow,
    Color::Green,
    Color::Pink,
    Color::White,
    Color::Teal,
];

/// The selected arrow, on the board and in the list.
pub const SELECTED: CharAttribute = CharAttribute {
    foreground: Color::Black,
    background: Color::Silver,
    flags: CharFlags::None,
};

pub fn arrow_color(id: u32) -> Color {
    COLORS[id as usize % COLORS.len()]
}

/// A Ctrl + drag: every cell under the mouse gets the same state.
struct ShapeDrag {
    /// True to clear the cells, false to make them usable again.
    clear: bool,
    /// The previous cell, or None if the mouse was outside the level.
    last: Option<Pos>,
    /// The level before the drag, for Escape.
    before: Level,
}

#[CustomControl(overwrite = OnPaint + OnMouseEvent + OnResize + OnKeyPressed, emit = ArrowAdded + ShapeChanged + SelectionChanged)]
pub struct LevelBoard {
    level: Level,
    /// The arrow that is being drawn (empty when nothing is drawn).
    path: Vec<Pos>,
    shape_drag: Option<ShapeDrag>,
    selected: Option<u32>,
    /// Where the mouse was at the last event of the current drag.
    mouse: (i32, i32),
    /// Drawn inside the control (last row and column), and only if the level does not fit.
    scrollbars: ScrollBars,
    has_scrollbars: bool,
}

impl LevelBoard {
    pub fn new(level: Level, layout: Layout) -> Self {
        let mut board = Self {
            base: ControlBase::new(layout, true),
            level,
            path: Vec::new(),
            shape_drag: None,
            selected: None,
            mouse: (0, 0),
            scrollbars: ScrollBars::new(true),
            has_scrollbars: false,
        };
        // ScrollBars places the bars just outside the control. They are moved one cell up and
        // left (see on_paint and on_mouse_event), so they have to start one cell later.
        board.set_components_toolbar_margins(1, 1);
        board
    }

    pub fn level(&self) -> &Level {
        &self.level
    }

    /// Lets `change` modify the level, then brings the control up to date with it.
    pub fn edit(&mut self, change: impl FnOnce(&mut Level)) {
        self.path.clear();
        self.shape_drag = None;
        change(&mut self.level);
        self.selected = self.selected.filter(|&id| self.level.arrow(id).is_some());
        self.update_scrollbars();
    }

    pub fn selected(&self) -> Option<u32> {
        self.selected
    }

    pub fn select(&mut self, id: Option<u32>) {
        self.selected = id;
    }

    /// Size of the whole drawing, in characters.
    fn content_size(&self) -> (u32, u32) {
        let (w, h) = self.level.size();
        (LEFT as u32 + w * CELL_WIDTH as u32 + 1, TOP as u32 + h + 1)
    }

    fn update_scrollbars(&mut self) {
        let (width, height) = self.content_size();
        let size = self.size();
        self.has_scrollbars = width > size.width || height > size.height;
        // the bars hide one row and one column
        let hidden = self.has_scrollbars as u64;
        self.scrollbars.resize(width as u64 + hidden, height as u64 + hidden, &self.base);
    }

    /// Scrolls just enough to make a cell visible (used while drawing).
    fn scroll_to(&mut self, (x, y): Pos) {
        if !self.has_scrollbars {
            return;
        }
        let size = self.size();
        let (left, top) = (LEFT + x as i32 * CELL_WIDTH, TOP + y as i32);
        let fit = |index: u64, first: i32, last: i32, visible: i32| {
            (index as i32).min(first).max(last + 1 - visible).max(0) as u64
        };
        let h = fit(self.scrollbars.horizontal_index(), left, left + CELL_WIDTH - 1, size.width as i32 - 1);
        let v = fit(self.scrollbars.vertical_index(), top, top, size.height as i32 - 1);
        self.scrollbars.set_indexes(h, v);
    }

    /// Continues the arrow that is being drawn up to the mouse position.
    fn draw_to(&mut self, x: i32, y: i32) {
        // Drawing may scroll the board, so the same point can mean another cell the second time.
        if self.mouse == (x, y) {
            return;
        }
        self.mouse = (x, y);
        let cell = self.nearest_cell(x, y);
        self.level.extend_path(&mut self.path, cell);
        self.scroll_to(cell);
    }

    /// Continues the change of the shape up to the mouse position.
    fn shape_to(&mut self, x: i32, y: i32) {
        if self.mouse == (x, y) {
            return;
        }
        self.mouse = (x, y);
        let cell = self.cell_at(x, y);
        let Some(drag) = self.shape_drag.as_mut() else { return };
        let last = std::mem::replace(&mut drag.last, cell);
        if let Some(cell) = cell {
            // the mouse may skip cells
            for c in cells_between(last.unwrap_or(cell), cell) {
                self.level.set_cleared(c, drag.clear);
            }
            self.scroll_to(cell);
        }
    }

    /// True while the mouse draws an arrow or changes the shape.
    fn is_dragging(&self) -> bool {
        !self.path.is_empty() || self.shape_drag.is_some()
    }

    /// Lets the scrollbars process a mouse event.
    fn scrollbars_event(&mut self, event: &MouseEvent) -> bool {
        // the opposite of the shift from on_paint
        let shift = |data: &MouseEventData| MouseEventData { x: data.x + 1, y: data.y + 1, ..*data };
        let event = match event {
            MouseEvent::Over(p) => MouseEvent::Over(Point::new(p.x + 1, p.y + 1)),
            MouseEvent::Pressed(data) => MouseEvent::Pressed(shift(data)),
            MouseEvent::Released(data) => MouseEvent::Released(shift(data)),
            MouseEvent::DoubleClick(data) => MouseEvent::DoubleClick(shift(data)),
            MouseEvent::Drag(data) => MouseEvent::Drag(shift(data)),
            other => *other,
        };
        self.scrollbars.process_mouse_event(&event) || self.scrollbars.should_repaint()
    }

    /// The cell under a point of the control, or None if the point is outside the level.
    fn cell_at(&self, x: i32, y: i32) -> Option<Pos> {
        let cell = self.nearest_cell(x, y);
        let o = self.scrollbars.offset();
        let left = o.x + LEFT + cell.0 as i32 * CELL_WIDTH;
        let inside = (left..left + CELL_WIDTH).contains(&x) && y == o.y + TOP + cell.1 as i32;
        inside.then_some(cell)
    }

    /// Same as `cell_at`, but points outside the level give the closest cell.
    fn nearest_cell(&self, x: i32, y: i32) -> Pos {
        let o = self.scrollbars.offset();
        let (w, h) = self.level.size();
        let cx = (x - o.x - LEFT).div_euclid(CELL_WIDTH).clamp(0, w as i32 - 1);
        let cy = (y - o.y - TOP).clamp(0, h as i32 - 1);
        (cx as u32, cy as u32)
    }

    fn paint_cells(&self, surface: &mut Surface, cells: &[Pos], attr: CharAttribute) {
        let o = self.scrollbars.offset();
        for (i, &(x, y)) in cells.iter().enumerate() {
            let neighbours = [i.checked_sub(1), Some(i + 1)];
            let (mut up, mut down, mut left, mut right) = (false, false, false, false);
            for &(nx, ny) in neighbours.into_iter().flatten().filter_map(|j| cells.get(j)) {
                up |= ny < y;
                down |= ny > y;
                left |= nx < x;
                right |= nx > x;
            }
            let is_head = i > 0 && i + 1 == cells.len();
            let code = if is_head {
                Arrow { id: 0, cells: cells.to_vec() }.dir().glyph()
            } else {
                match (up, down, left, right) {
                    (true, false, false, false) => '╵',
                    (false, true, false, false) => '╷',
                    (false, false, true, false) => '╴',
                    (false, false, false, true) => '╶',
                    (true, true, _, _) => '│',
                    (_, _, true, true) => '─',
                    (true, _, true, _) => '┘',
                    (true, _, _, true) => '└',
                    (_, true, true, _) => '┐',
                    (_, true, _, true) => '┌',
                    _ => '■',
                }
            };
            let sx = o.x + LEFT + x as i32 * CELL_WIDTH;
            let sy = o.y + TOP + y as i32;
            surface.write_char(sx, sy, Character::with_attributes(code, attr));
            let filler = if right { '─' } else { ' ' };
            surface.write_char(sx + 1, sy, Character::with_attributes(filler, attr));
        }
    }
}

impl OnPaint for LevelBoard {
    fn on_paint(&self, surface: &mut Surface, theme: &Theme) {
        let back = Color::Black;
        let dim = CharAttribute::with_color(Color::Gray, back);
        surface.clear(Character::with_attributes(' ', dim));

        let o = self.scrollbars.offset();
        let (w, h) = self.level.size();
        for x in 0..w as i32 {
            let sx = o.x + LEFT + x * CELL_WIDTH;
            if x >= 10 && x % 10 == 0 {
                surface.write_string(sx, o.y, &(x / 10).to_string(), dim, false);
            }
            surface.write_string(sx, o.y + 1, &(x % 10).to_string(), dim, false);
        }
        for y in 0..h as i32 {
            surface.write_string(o.x, o.y + TOP + y, &format!("{y:>2}"), dim, false);
        }
        let frame = Rect::with_size(
            o.x + LEFT - 1,
            o.y + TOP - 1,
            (w as i32 * CELL_WIDTH + 2) as u16,
            (h + 2) as u16,
        );
        let frame_color = if self.has_focus() { Color::White } else { Color::Gray };
        surface.draw_rect(frame, LineType::Single, CharAttribute::with_color(frame_color, back));
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                if !self.level.is_cleared((x as u32, y as u32)) {
                    let dot = Character::with_attributes('·', dim);
                    surface.write_char(o.x + LEFT + x * CELL_WIDTH, o.y + TOP + y, dot);
                }
            }
        }

        for arrow in self.level.arrows() {
            let attr = if self.selected == Some(arrow.id) {
                SELECTED
            } else {
                CharAttribute::with_color(arrow_color(arrow.id), back)
            };
            self.paint_cells(surface, &arrow.cells, attr);
        }
        self.paint_cells(surface, &self.path, CharAttribute::with_color(Color::Black, Color::Yellow));

        if self.has_scrollbars {
            let size = self.size();
            let (right, bottom) = (size.width as i32 - 1, size.height as i32 - 1);
            let blank = Character::with_attributes(' ', dim);
            surface.fill_vertical_line(right, 0, bottom, blank);
            surface.fill_horizontal_line(0, bottom, right, blank);
            surface.set_origin(-1, -1);
            self.scrollbars.paint(surface, theme, self);
            surface.reset_origin();
        }
    }
}

impl OnMouseEvent for LevelBoard {
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        // the scrollbars must not react to a drag that started on the level
        if self.has_scrollbars && !self.is_dragging() && self.scrollbars_event(event) {
            return EventProcessStatus::Processed;
        }
        match event {
            MouseEvent::Pressed(data) if data.button == MouseButton::Left => {
                let Some(cell) = self.cell_at(data.x, data.y) else {
                    return EventProcessStatus::Ignored;
                };
                if data.modifier.contains(KeyModifier::Ctrl) {
                    if self.level.arrow_at(cell).is_none() {
                        let before = self.level.clone();
                        let clear = !self.level.is_cleared(cell);
                        self.level.set_cleared(cell, clear);
                        self.shape_drag = Some(ShapeDrag { clear, last: Some(cell), before });
                        self.mouse = (data.x, data.y);
                    }
                    return EventProcessStatus::Processed;
                }
                match self.level.arrow_at(cell).map(|a| a.id) {
                    Some(id) => {
                        self.selected = Some(id);
                        self.raise_event(levelboard::Events::SelectionChanged);
                    }
                    None if self.level.is_cleared(cell) => {}
                    None => {
                        self.path = vec![cell];
                        self.mouse = (data.x, data.y);
                    }
                }
                EventProcessStatus::Processed
            }
            MouseEvent::Drag(data) if !self.path.is_empty() => {
                self.draw_to(data.x, data.y);
                EventProcessStatus::Processed
            }
            MouseEvent::Released(data) if !self.path.is_empty() => {
                self.draw_to(data.x, data.y);
                let path = std::mem::take(&mut self.path);
                if let Some(id) = self.level.add(path) {
                    self.selected = Some(id);
                    self.raise_event(levelboard::Events::ArrowAdded);
                }
                EventProcessStatus::Processed
            }
            // Ctrl matters only when the drag starts, it can be released before the mouse button
            MouseEvent::Drag(data) if self.shape_drag.is_some() => {
                self.shape_to(data.x, data.y);
                EventProcessStatus::Processed
            }
            MouseEvent::Released(data) if self.shape_drag.is_some() => {
                self.shape_to(data.x, data.y);
                self.shape_drag = None;
                self.raise_event(levelboard::Events::ShapeChanged);
                EventProcessStatus::Processed
            }
            MouseEvent::Wheel(direction) => {
                let (x, y) = (self.scrollbars.horizontal_index(), self.scrollbars.vertical_index());
                match direction {
                    MouseWheelDirection::Up => self.scrollbars.set_indexes(x, y.saturating_sub(1)),
                    MouseWheelDirection::Down => self.scrollbars.set_indexes(x, y + 1),
                    MouseWheelDirection::Left => self.scrollbars.set_indexes(x.saturating_sub(1), y),
                    MouseWheelDirection::Right => self.scrollbars.set_indexes(x + 1, y),
                }
                EventProcessStatus::Processed
            }
            _ => EventProcessStatus::Ignored,
        }
    }
}

impl OnKeyPressed for LevelBoard {
    fn on_key_pressed(&mut self, key: Key, _character: char) -> EventProcessStatus {
        let (x, y) = (self.scrollbars.horizontal_index(), self.scrollbars.vertical_index());
        match key.value() {
            // cancels what the mouse is doing
            key!("Escape") if self.is_dragging() => {
                self.path.clear();
                if let Some(drag) = self.shape_drag.take() {
                    self.level = drag.before;
                }
            }
            key!("Up") => self.scrollbars.set_indexes(x, y.saturating_sub(1)),
            key!("Down") => self.scrollbars.set_indexes(x, y + 1),
            key!("Left") => self.scrollbars.set_indexes(x.saturating_sub(1), y),
            key!("Right") => self.scrollbars.set_indexes(x + 1, y),
            _ => return EventProcessStatus::Ignored,
        }
        EventProcessStatus::Processed
    }
}

impl OnResize for LevelBoard {
    fn on_resize(&mut self, _old_size: Size, _new_size: Size) {
        self.update_scrollbars();
    }
}
