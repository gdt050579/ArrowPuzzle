use crate::common::*;
use crate::{Arrow, Direction, MenuButton};
use appcui::prelude::*;
use rand::random;
use tcif;

pub struct MainScene {
    arr: Arrow,
    arr_len: u32,
    cnt: u32,
    arr_dir: Direction,
    levels: MenuButton,
    exit: MenuButton,
    title: Sprite,
}

impl MainScene {
    pub fn new() -> Self {
        Self {
            arr: Arrow::new(Point::new(10, 10)),
            arr_len: Self::rnd(10, 40),
            cnt: 0,
            arr_dir: Direction::Right,
            levels: MenuButton::new("Start Game", 10, 10),
            exit: MenuButton::new("Exit", 10, 12),
            title: Sprite::from_tcif(include_bytes!("assets/title.tcif")).unwrap(),
        }
    }
    fn rnd(min: u32, max: u32) -> u32 {
        random::<u32>() % (max - min + 1) + min
    }
}

impl Scene<GameData, Screens> for MainScene {
    fn on_paint(&self, ctx: &Ctx, surface: &mut Surface) {
        surface.clear(char!("' ', gray, black"));
        self.arr.paint(surface, charattr!("w,black"));
        surface.draw_sprite((ctx.scene_size().width as i32 - self.title.size().width as i32)/2, 2, &self.title);
        self.levels.paint(surface);
        self.exit.paint(surface);
    }

    fn on_update(&mut self, ctx: &mut Context<GameData, Screens>, _ticks: u64) {
        self.levels.update();
        self.exit.update();
        if self.arr.parts_count() < self.arr_len as usize {
            if self.cnt == 0 {
                let new_dir = match Self::rnd(0, 3) {
                    0 => Direction::Right,
                    1 => Direction::Left,
                    2 => Direction::Up,
                    3 => Direction::Down,
                    _ => unreachable!(),
                };
                if new_dir != self.arr_dir.opposite() {
                    self.arr_dir = new_dir;
                }
                self.cnt = Self::rnd(2, 6);
            }
            self.arr.add_part(self.arr_dir);
            self.cnt = self.cnt.saturating_sub(1);
        } else {
            self.arr.move_next();
            if let Some(head) = self.arr.head() {
                let p = head.point();
                let size = ctx.scene_size();
                if p.x < 0 || p.y < 0 || p.x >= size.width as i32 || p.y >= size.height as i32 {
                    let new_x = Self::rnd(0, size.width as u32 - 1);
                    let new_y = Self::rnd(0, size.height as u32 - 1);
                    let arr_dir = match Self::rnd(0, 3) {
                        0 => Direction::Right,
                        1 => Direction::Left,
                        2 => Direction::Up,
                        3 => Direction::Down,
                        _ => unreachable!(),
                    };
                    self.arr.reset(Point::new(new_x as i32, new_y as i32));
                    self.arr_dir = arr_dir;
                    self.cnt = 0;
                }
            }
        }
    }

    fn on_key_pressed(&mut self, _ctx: &mut Context<GameData, Screens>, _key: Key, _ch: char) {}

    fn on_mouse_event(&mut self, ctx: &mut Context<GameData, Screens>, ev: &MouseEvent) {
        if self.levels.process(*ev).clicked() {
            // goto levels scene
        }
        if self.exit.process(*ev).clicked() {
            ctx.close();
        }
    }

    fn on_resize(&mut self, _ctx: &mut Context<GameData, Screens>, size: Size) {
        let x = size.width as i32 / 2;
        let y = size.height as i32 - 2;
        self.levels.move_position_to(x, y - 2);
        self.exit.move_position_to(x, y);
    }
}
