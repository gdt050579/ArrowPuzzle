use crate::arrow::Direction;
use appcui::prelude::*;

/// Rows at the top of the screen that are kept for the hearts.
const HEADER_HEIGHT: i32 = 2;
/// Size of the bars: the ones on the sides are wider, because a character is tall and narrow.
const SIDE_BAR_WIDTH: i32 = 3;
const TOP_BAR_HEIGHT: i32 = 1;
/// How long the mouse has to stay on a bar before the level starts to scroll (in frames).
const START_DELAY: u32 = 5;
/// The level scrolls once every `STEP_FRAMES` frames.
const STEP_FRAMES: u32 = 3;

/// The part of the screen where the level is shown, and the four bars around it that scroll the
/// level while the mouse is over them. A bar is visible only if there is something to scroll to.
pub struct ScrollView {
    level: Size,
    /// The level is painted only here, and only here it can be clicked.
    area: Rect,
    /// The first visible column and row of the level.
    scroll: Point,
    /// The largest values for `scroll`; 0 if the level fits.
    max_scroll: Point,
    /// The bar under the mouse, and for how many frames.
    hovered: Option<Direction>,
    frames: u32,
}

impl ScrollView {
    pub fn new() -> Self {
        Self {
            level: Size::ZERO,
            area: Rect::with_size(0, 0, 1, 1),
            scroll: Point::ORIGIN,
            max_scroll: Point::ORIGIN,
            hovered: None,
            frames: 0,
        }
    }

    /// Prepares the view for a new level, that starts from its top-left corner.
    pub fn reset(&mut self, level: Size, scene: Size) {
        self.level = level;
        self.scroll = Point::ORIGIN;
        self.hovered = None;
        self.resize(scene);
    }

    pub fn resize(&mut self, scene: Size) {
        let (mut left, mut top) = (0, HEADER_HEIGHT);
        let (mut width, mut height) = (scene.width as i32, scene.height as i32 - HEADER_HEIGHT);
        // the space for the bars is needed only in the directions where the level does not fit
        if self.level.width as i32 > width {
            left += SIDE_BAR_WIDTH;
            width -= 2 * SIDE_BAR_WIDTH;
        }
        if self.level.height as i32 > height {
            top += TOP_BAR_HEIGHT;
            height -= 2 * TOP_BAR_HEIGHT;
        }
        let (width, height) = (width.max(1), height.max(1));
        self.area = Rect::with_size(left, top, width as u16, height as u16);
        self.max_scroll = Point::new(
            (self.level.width as i32 - width).max(0),
            (self.level.height as i32 - height).max(0),
        );
        self.scroll_by(0, 0);
    }

    pub fn area(&self) -> Rect {
        self.area
    }

    /// Where the top-left corner of the level is on the screen (it can be outside of it).
    pub fn origin(&self, scene: Size) -> Point {
        let x = if self.max_scroll.x > 0 {
            self.area.left() - self.scroll.x
        } else {
            (scene.width as i32 - self.level.width as i32) / 2
        };
        let y = if self.max_scroll.y > 0 {
            self.area.top() - self.scroll.y
        } else {
            ((scene.height as i32 - self.level.height as i32) / 2).max(HEADER_HEIGHT)
        };
        Point::new(x, y)
    }

    /// Returns true if the position has changed.
    fn scroll_by(&mut self, x: i32, y: i32) -> bool {
        let old = self.scroll;
        self.scroll = Point::new(
            (old.x + x).clamp(0, self.max_scroll.x),
            (old.y + y).clamp(0, self.max_scroll.y),
        );
        self.scroll != old
    }

    /// Scrolls with one step: a row, or two columns (that is one cell of the level).
    pub fn scroll_step(&mut self, dir: Direction) -> bool {
        match dir {
            Direction::Up => self.scroll_by(0, -1),
            Direction::Down => self.scroll_by(0, 1),
            Direction::Left => self.scroll_by(-2, 0),
            Direction::Right => self.scroll_by(2, 0),
        }
    }

    fn can_scroll(&self, dir: Direction) -> bool {
        match dir {
            Direction::Up => self.scroll.y > 0,
            Direction::Down => self.scroll.y < self.max_scroll.y,
            Direction::Left => self.scroll.x > 0,
            Direction::Right => self.scroll.x < self.max_scroll.x,
        }
    }

    fn bar(&self, dir: Direction) -> Rect {
        let a = self.area;
        match dir {
            Direction::Up => Rect::new(a.left(), a.top() - TOP_BAR_HEIGHT, a.right(), a.top() - 1),
            Direction::Down => Rect::new(a.left(), a.bottom() + 1, a.right(), a.bottom() + TOP_BAR_HEIGHT),
            Direction::Left => Rect::new(a.left() - SIDE_BAR_WIDTH, a.top(), a.left() - 1, a.bottom()),
            Direction::Right => Rect::new(a.right() + 1, a.top(), a.right() + SIDE_BAR_WIDTH, a.bottom()),
        }
    }

    fn visible_bars(&self) -> impl Iterator<Item = Direction> {
        [Direction::Up, Direction::Down, Direction::Left, Direction::Right]
            .into_iter()
            .filter(|dir| self.can_scroll(*dir))
    }

    /// Must be called every time the mouse moves; `None` means that it left the screen.
    pub fn set_mouse(&mut self, mouse: Option<Point>) {
        let hovered = mouse.and_then(|p| self.visible_bars().find(|dir| self.bar(*dir).contains(p)));
        if hovered != self.hovered {
            self.hovered = hovered;
            self.frames = 0;
        }
    }

    /// Must be called for every frame. Scrolls the level if the mouse is over a bar.
    pub fn update(&mut self) {
        let Some(dir) = self.hovered else { return };
        self.frames += 1;
        if self.frames >= START_DELAY && (self.frames - START_DELAY).is_multiple_of(STEP_FRAMES) {
            self.scroll_step(dir);
        }
    }

    pub fn paint_bars(&self, surface: &mut Surface) {
        for dir in self.visible_bars() {
            let attr = if self.hovered == Some(dir) {
                charattr!("white,black")
            } else {
                charattr!("gray,black")
            };
            let bar = self.bar(dir);
            surface.fill_rect(bar, Character::with_attributes('░', attr));
            let (x, y) = ((bar.left() + bar.right()) / 2, (bar.top() + bar.bottom()) / 2);
            // three arrows, along the bar
            for i in -1..=1 {
                let (x, y) = match dir {
                    Direction::Up | Direction::Down => (x + i * 2, y),
                    Direction::Left | Direction::Right => (x, y + i),
                };
                if bar.contains(Point::new(x, y)) {
                    surface.write_char(x, y, Character::with_attributes(dir.triangle(), attr));
                }
            }
        }
    }
}
