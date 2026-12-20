use appcui::prelude::*;
use crate::common::*;
use crate::Arrow;

pub struct MainScene {
    arr: Arrow
}

impl MainScene {
    pub fn new() -> Self {
        Self {
            arr: Arrow::from_string_repr(Point::new(10, 10), "rrruurrrddddllldrrrrrrrrrrrrrrrrrruulllluurrrdddddddrrruurrruuurrddddlldrr"),
        }
    }
}


impl Scene<GameData, Screens> for MainScene {
    fn on_paint(&self, ctx: &Ctx, surface: &mut Surface) {
        surface.clear(char!("' ', gray, black"));
        self.arr.paint(surface, charattr!("w,black"));
    }
    
    fn on_enter(&mut self, _ctx: &mut Context<GameData, Screens>) {}
        
    fn on_update(&mut self, _ctx: &mut Context<GameData, Screens>, _ticks: u64) {
        self.arr.move_next();
    }
    
    fn on_key_pressed(&mut self, _ctx: &mut Context<GameData, Screens>, _key: Key, _ch: char) {}
    
    fn on_mouse_event(&mut self, _ctx: &mut Context<GameData, Screens>, _ev: &MouseEvent) {}
    
    fn on_resize(&mut self, _ctx: &mut Context<GameData, Screens>, _size: Size) {}
    
}