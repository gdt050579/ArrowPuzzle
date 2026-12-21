use std::ops::{Deref, DerefMut};

use appcui::immediate::{Painter, State};
use appcui::prelude::*;

pub struct MenuButtonPainter {
    text: String,
    cnt: u32,
}

impl Painter for MenuButtonPainter {
    fn paint(&self, surface: &mut Surface, size: Size, state: State) {
        let back = match () {
            _ if state.hovered() || state.pressed() => Color::DarkRed,
            _ => Color::Black,
        };
        surface.fill_rect(
            Rect::with_point_and_size(Point::ORIGIN, size),
            Character::new(' ', Color::White, back, CharFlags::None),
        );
        if state.hovered() || state.pressed() {
            surface.write_char(0, 0, char!("'>',white"));
        }
        surface.write_string(6, 0, &self.text, charattr!("w,black"), false);
        if state.hovered() || state.pressed() {
            let r = size.width as i32 - 1;
            surface.write_char(r, 0, char!("'<',white"));
        }

    }
}

pub struct MenuButton {
    inner: appcui::immediate::Button<MenuButtonPainter>,
}

impl MenuButton {
    pub fn new(text: &str, x: i32, y: i32) -> Self {
        let l = text.len() as i32 + 12;
        let r = Rect::new(x - l/2, y, x+l/2, y);
        let p = MenuButtonPainter { text: text.to_string(), cnt: 0 };
        Self {
            inner: appcui::immediate::Button::new(r,p),
        }
    }
    pub fn move_position_to(&mut self, x: i32, y: i32) {
        let l = self.text.len() as i32 + 12;
        let r = Rect::new(x - l/2, y, x+l/2, y);
        self.inner.set_rect(r);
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
