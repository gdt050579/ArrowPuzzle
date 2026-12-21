use std::ops::{Deref, DerefMut};

use appcui::immediate::{Painter, State};
use appcui::prelude::*;

pub struct MenuButtonPainter {
    text: String,
    cnt: u32,
    delay: u32,
}

impl Painter for MenuButtonPainter {
    fn paint(&self, surface: &mut Surface, size: Size, state: State) {
        let attr = match () {
            _ if state.pressed() => charattr!("w,db"),
            _ if state.hovered() => charattr!("y,black"),
            _ => charattr!("silver,black"),
        };
        surface.fill_rect(
            Rect::with_point_and_size(Point::ORIGIN, size),
            Character::with_attributes(' ', attr),
        );
        if state.hovered() || state.pressed() {
            let mut c = Character::with_attributes('>', attr);
            let (c1, c2, c3) = match self.cnt {
                0 => (Color::White, c.background, c.background),
                1 => (Color::Silver, Color::White, c.background),
                2 => (Color::Gray, Color::Silver, Color::White),
                _ => unreachable!(),
            };
            c.foreground = c1;
            surface.write_char(0, 0, c);
            c.foreground = c2;
            surface.write_char(2, 0, c);
            c.foreground = c3;
            surface.write_char(4, 0, c);
        }
        surface.write_string(7, 0, &self.text, attr, false);
        if state.hovered() || state.pressed() {
            let r = size.width as i32 - 1;
            let mut c = Character::with_attributes('<', attr);
            let (c1, c2, c3) = match self.cnt {
                0 => (Color::White, c.background, c.background),
                1 => (Color::Silver, Color::White, c.background),
                2 => (Color::Gray, Color::Silver, Color::White),
                _ => unreachable!(),
            };
            c.foreground = c1;
            surface.write_char(r, 0, c);
            c.foreground = c2;
            surface.write_char(r - 2, 0, c);
            c.foreground = c3;
            surface.write_char(r - 4, 0, c);
        }
    }
}

pub struct MenuButton {
    inner: appcui::immediate::Button<MenuButtonPainter>,
}

impl MenuButton {
    pub fn new(text: &str, x: i32, y: i32) -> Self {
        let l = text.len() as i32 + 14;
        let r = Rect::new(x - l / 2, y, x + l / 2, y);
        let p = MenuButtonPainter {
            text: text.to_string(),
            cnt: 0,
            delay: 0,
        };
        Self {
            inner: appcui::immediate::Button::new(r, p),
        }
    }
    pub fn move_position_to(&mut self, x: i32, y: i32) {
        let l = self.text.len() as i32 + 14;
        let r = Rect::new(x - l / 2, y, x + l / 2, y);
        self.inner.set_rect(r);
    }
    pub fn update(&mut self) {
        self.inner.delay += 1;
        if self.inner.delay > 7 {
            self.inner.delay = 0;
            self.inner.cnt = (self.inner.cnt + 1) % 3;
        }
    }
}
impl Deref for MenuButton {
    type Target = appcui::immediate::Button<MenuButtonPainter>;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
impl DerefMut for MenuButton {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}
