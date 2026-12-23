use crate::arrow::{Arrow, Direction};
use appcui::graphics::{CharAttribute, Color, Point, Size, Surface};
use rand::random;

pub struct BackgoundArrowAnim {
    pub arrow: Arrow,
    pub arrow_len: u32,
    pub arrow_dir: Direction,
    pub cnt: u32,
    pub scene_size: Size,
}

impl BackgoundArrowAnim {
    pub fn new(scene_size: Size) -> Self {
        let mut anim = Self {
            arrow: Arrow::new(Point::ORIGIN),
            arrow_len: 10,
            arrow_dir: Direction::Right,
            cnt: 0,
            scene_size,
        };
        anim.reset();
        anim
    }
    fn rnd(min: u32, max: u32) -> u32 {
        random::<u32>() % (max - min + 1) + min
    }
    pub fn reset(&mut self) {
        let new_x = Self::rnd(0, self.scene_size.width.saturating_sub(1));
        let new_y = Self::rnd(0, self.scene_size.height.saturating_sub(1));
        let arr_dir = match Self::rnd(0, 3) {
            0 => Direction::Right,
            1 => Direction::Left,
            2 => Direction::Up,
            3 => Direction::Down,
            _ => unreachable!(),
        };
        self.arrow.reset(Point::new(new_x as i32, new_y as i32));
        self.arrow_dir = arr_dir;
        self.cnt = 0;
    }
    pub fn update(&mut self) {
        if self.arrow.parts_count() < self.arrow_len as usize {
            if self.cnt == 0 {
                let new_dir = match Self::rnd(0, 3) {
                    0 => Direction::Right,
                    1 => Direction::Left,
                    2 => Direction::Up,
                    3 => Direction::Down,
                    _ => unreachable!(),
                };
                if new_dir != self.arrow_dir.opposite() {
                    self.arrow_dir = new_dir;
                }
                self.cnt = Self::rnd(2, 6);
            }
            self.arrow.add_part(self.arrow_dir);
            self.cnt = self.cnt.saturating_sub(1);
        } else {
            self.arrow.move_next();
            if let Some(head) = self.arrow.head() {
                let p = head.point();
                let size = self.scene_size;
                if p.x < 0 || p.y < 0 || p.x >= size.width as i32 || p.y >= size.height as i32 {
                    self.reset();
                }
            }
        }
    }
    pub fn set_scene_size(&mut self, size: Size) {
        self.scene_size = size;
        self.reset();
    }
    pub fn paint(&self, surface: &mut Surface, arr_color: Color) {
        self.arrow.paint(
            surface,
            CharAttribute::with_color(arr_color, Color::Black),
            CharAttribute::with_color(Color::Gray, Color::Black),
            Point::ORIGIN,
        );
    }
}
