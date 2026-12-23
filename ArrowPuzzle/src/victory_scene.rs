use crate::common::*;
use crate::{BackgoundArrowAnim, MenuButton};
use appcui::prelude::*;

/// Shown after all the arrows of a level have been removed.
pub struct VictoryScene {
    arr: Vec<BackgoundArrowAnim>,
    next_level: MenuButton,
    main_menu: MenuButton,
    title: Sprite,
}

impl VictoryScene {
    pub fn new() -> Self {
        Self {
            arr: Vec::with_capacity(16),
            next_level: MenuButton::new("Next Level", 10, 10),
            main_menu: MenuButton::new("Main Menu", 10, 12),
            title: Sprite::from_tcif(include_bytes!("assets/level_solved.tcif")).unwrap(),
        }
    }
    fn update_layout(&mut self, size: Size) {
        let x = size.width as i32 / 2;
        let y = size.height as i32 - 2;
        self.next_level.move_position_to(x, y - 2);
        self.main_menu.move_position_to(x, y);
        for anim in self.arr.iter_mut() {
            anim.set_scene_size(size);
        }
    }
}

impl Scene<GameData, Screens> for VictoryScene {
    fn on_paint(&self, ctx: &Ctx, surface: &mut Surface) {
        surface.clear(char!("' ',gray,black"));
        for anim in self.arr.iter() {
            anim.paint(surface, Color::Green);
        }
        surface.draw_sprite(
            (ctx.scene_size().width as i32 - self.title.size().width as i32) / 2,
            2,
            &self.title,
        );
        self.next_level.paint(surface);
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
        self.next_level.update();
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
        if self.next_level.process(*ev).clicked() {
            // there is only one level for now, so this plays it again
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
