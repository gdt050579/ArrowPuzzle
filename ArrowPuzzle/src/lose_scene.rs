use crate::common::*;
use crate::{BackgoundArrowAnim, MenuButton};
use appcui::prelude::*;

/// Shown when the player has no hearts left.
pub struct LoseScene {
    arr: Vec<BackgoundArrowAnim>,
    try_again: MenuButton,
    main_menu: MenuButton,
    title: Sprite,
}

impl LoseScene {
    pub fn new() -> Self {
        Self {
            arr: Vec::with_capacity(16),
            try_again: MenuButton::new("Try Again", 10, 10),
            main_menu: MenuButton::new("Main Menu", 10, 12),
            // todo: replace with the picture for a lost level
            title: Sprite::from_tcif(include_bytes!("assets/level_failed.tcif")).unwrap(),
        }
    }
    fn update_layout(&mut self, size: Size) {
        let x = size.width as i32 / 2;
        let y = size.height as i32 - 2;
        self.try_again.move_position_to(x, y - 2);
        self.main_menu.move_position_to(x, y);
        for anim in self.arr.iter_mut() {
            anim.set_scene_size(size);
        }
    }
}

impl Scene<GameData, Screens> for LoseScene {
    fn on_paint(&self, ctx: &Ctx, surface: &mut Surface) {
        surface.clear(char!("' ',gray,black"));
        for anim in self.arr.iter() {
            anim.paint(surface, Color::Red);
        }
        surface.draw_sprite(
            (ctx.scene_size().width as i32 - self.title.size().width as i32) / 2,
            2,
            &self.title,
        );
        self.try_again.paint(surface);
        self.main_menu.paint(surface);
    }

    fn on_init(&mut self, ctx: &mut Ctx) {
        for _ in 0..7 {
            self.arr.push(BackgoundArrowAnim::new(ctx.scene_size()));
        }
    }

    fn on_enter(&mut self, ctx: &mut Ctx) {
        self.update_layout(ctx.scene_size());
    }

    fn on_update(&mut self, _: &mut Ctx, _ticks: u64) {
        self.try_again.update();
        self.main_menu.update();
        for anim in self.arr.iter_mut() {
            anim.update();
        }
    }

    fn on_key_pressed(&mut self, ctx: &mut Ctx, key: Key, _ch: char) {
        if key.code == KeyCode::Enter {
            ctx.goto_scene(Screens::Game);
        }
    }

    fn on_mouse_event(&mut self, ctx: &mut Ctx, ev: &MouseEvent) {
        if self.try_again.process(*ev).clicked() {
            ctx.goto_scene(Screens::Game);
        }
        if self.main_menu.process(*ev).clicked() {
            ctx.goto_scene(Screens::Main);
        }
    }

    fn on_resize(&mut self, _ctx: &mut Ctx, size: Size) {
        self.update_layout(size);
    }
}
