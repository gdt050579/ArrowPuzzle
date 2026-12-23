use crate::common::*;
use crate::arrow::Arrow;
use crate::HitMatrix;
use appcui::prelude::*;
use level_data::ExportLevel;
pub struct GameScene {
    level_size: Size,
    arrows: Vec<Option<Arrow>>,
    hit_matrix: HitMatrix,
}
impl GameScene {
    pub fn new() -> Self {
        Self {
            level_size: Size::ZERO,
            arrows: Vec::with_capacity(16),
            hit_matrix: HitMatrix::new(),
        }
    }
}
impl Scene<GameData, Screens> for GameScene {
    fn on_paint(&self, ctx: &Context<GameData, Screens>, surface: &mut Surface) {
        todo!()
    }

    fn on_enter(&mut self, _ctx: &mut Context<GameData, Screens>) {
        // this is where the scene will be initialized - in this case with a level
        let level_base_64 = "QVIKChMAHDCCwSUiTAATaAHVAjKEYhlAGPglACgBA8GoKDByQPCA";
        let level = ExportLevel::from_base64(level_base_64).unwrap();
        self.level_size = Size::new(level.size.0, level.size.1);
        self.arrows.clear();
        self.hit_matrix.reset(self.level_size);
        for (x, y, directions) in &level.arrows {
            self.arrows.push(Some(Arrow::from_directions(Point::new(*x as i32, *y as i32), directions)));
        }
        // todo --> now for every arrow part - populate the hit matrix with the arrows index in the self.arrows
    }

    fn on_exit(&mut self, _ctx: &mut Context<GameData, Screens>) {}

    fn on_close(&mut self, _ctx: &mut Context<GameData, Screens>) {}

    fn on_update(&mut self, _ctx: &mut Context<GameData, Screens>, _ticks: u64) {}

    fn on_key_pressed(&mut self, _ctx: &mut Context<GameData, Screens>, _key: Key, _ch: char) {}

    fn on_mouse_event(&mut self, _ctx: &mut Context<GameData, Screens>, _ev: &MouseEvent) {}

    fn on_resize(&mut self, _ctx: &mut Context<GameData, Screens>, _size: Size) {}
}
