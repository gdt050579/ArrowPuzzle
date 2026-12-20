use appcui::prelude::*;
use crate::common::*;

pub struct MainScene;

impl MainScene {
    pub fn new() -> Self {
        Self {}
    }
}


impl Scene<GameData, Screens> for MainScene {
    fn on_paint(&self, ctx: &Ctx, surface: &mut Surface) {
        surface.clear(char!("'.', gray, black"));
    }
    
    fn on_enter(&mut self, _ctx: &mut Context<GameData, Screens>) {}
        
    fn on_update(&mut self, _ctx: &mut Context<GameData, Screens>, _ticks: u64) {}
    
    fn on_key_pressed(&mut self, _ctx: &mut Context<GameData, Screens>, _key: Key, _ch: char) {}
    
    fn on_mouse_event(&mut self, _ctx: &mut Context<GameData, Screens>, _ev: &MouseEvent) {}
    
    fn on_resize(&mut self, _ctx: &mut Context<GameData, Screens>, _size: Size) {}
    
}