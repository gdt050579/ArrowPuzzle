use crate::common::*;
use crate::{MenuButton, BackgoundArrowAnim};
use appcui::prelude::*;

pub struct MainScene {
    arr: Vec<BackgoundArrowAnim>,
    levels: MenuButton,
    exit: MenuButton,
    title: Sprite,
}

impl MainScene {
    pub fn new() -> Self {
        Self {
            arr: Vec::with_capacity(16),
            levels: MenuButton::new("Start Game", 10, 10),
            exit: MenuButton::new("Exit", 10, 12),
            title: Sprite::from_tcif(include_bytes!("assets/title.tcif")).unwrap(),
        }
    }
    fn update_layout(&mut self, size: Size) {
        let x = size.width as i32 / 2;
        let y = size.height as i32 - 2;
        self.levels.move_position_to(x, y - 2);
        self.exit.move_position_to(x, y);
        for anim in self.arr.iter_mut() {
            anim.set_scene_size(size);
        }
    }
}

impl Scene<GameData, Screens> for MainScene {
    fn on_paint(&self, ctx: &Ctx, surface: &mut Surface) {
        surface.clear(char!("' ', gray, black"));
        for anim in self.arr.iter() {
            anim.paint(surface, Color::Aqua);
        }
        surface.draw_sprite((ctx.scene_size().width as i32 - self.title.size().width as i32)/2, 2, &self.title);
        self.levels.paint(surface);
        self.exit.paint(surface);
    }

    fn on_update(&mut self, _: &mut Ctx, _ticks: u64) {
        self.levels.update();
        self.exit.update();
        for anim in self.arr.iter_mut() {
            anim.update();
        }
    }

    fn on_key_pressed(&mut self, ctx: &mut Ctx, key: Key, _ch: char) {
        if key.code == KeyCode::Escape {
            ctx.close();
        }
        if key.code == KeyCode::Enter {
            // goto game scene
            ctx.goto_scene(Screens::Game);
        }
    }

    fn on_mouse_event(&mut self, ctx: &mut Ctx, ev: &MouseEvent) {
        if self.levels.process(*ev).clicked() {
            // goto game scene
            ctx.goto_scene(Screens::Game);
        }
        if self.exit.process(*ev).clicked() {
            ctx.close();
        }
    }

    // on_resize is called only for the current scene, so the size may have changed in another one
    fn on_enter(&mut self, ctx: &mut Ctx) {
        self.update_layout(ctx.scene_size());
    }

    fn on_resize(&mut self, _ctx: &mut Ctx, size: Size) {
        self.update_layout(size);
    }
    fn on_init(&mut self, ctx: &mut Ctx) {
        for _ in 0..7 {
            self.arr.push(BackgoundArrowAnim::new(ctx.scene_size()));
        }
    }
}
