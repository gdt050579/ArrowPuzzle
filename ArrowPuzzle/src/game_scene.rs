use crate::HitMatrix;
use crate::arrow::Arrow;
use crate::common::*;
use appcui::prelude::*;
use level_data::ExportLevel;
pub struct GameScene {
    level_size: Size,
    arrows: Vec<Option<Arrow>>,
    hit_matrix: HitMatrix,
    origin_point: Point,
    selected_arrow: Option<usize>,
}
impl GameScene {
    pub fn new() -> Self {
        Self {
            level_size: Size::ZERO,
            arrows: Vec::with_capacity(16),
            hit_matrix: HitMatrix::new(),
            origin_point: Point::ORIGIN,
            selected_arrow: None,
        }
    }
    fn update_selected_arrow(&mut self, x: i32, y: i32) {
        let x = x - self.origin_point.x;
        let y = y - self.origin_point.y;
        if x < 0 || y < 0 {
            self.selected_arrow = None;
        } else {
            self.selected_arrow = self.hit_matrix.get(x as u32, y as u32);
        }        
    }
}
impl Scene<GameData, Screens> for GameScene {
    fn on_paint(&self, _: &Ctx, surface: &mut Surface) {
        surface.clear(char!("' ',w,black"));

        // paint the arrows
        let hovered = self.selected_arrow.unwrap_or(usize::MAX);
        for (index,arrow) in self.arrows.iter().enumerate() {
            let attr = if index == hovered {
                charattr!("aqua,black")
            } else {
                charattr!("w,black")
            };
            if let Some(arrow) = arrow {
                arrow.paint(surface, attr, self.origin_point);
            }
        }
    }

    fn on_enter(&mut self, ctx: &mut Ctx) {
        // this is where the scene will be initialized - in this case with a level
        let level_base_64 = "QVIKChMAHDCCwSUiTAATaAHVAjKEYhlAGPglACgBA8GoKDByQPCA";
        let level = ExportLevel::from_base64(level_base_64).unwrap();
        // A character is about twice as tall as it is wide, so the level is made twice as wide:
        // the x positions, the steps to the left or right, and the hit matrix.
        self.level_size = Size::new(level.size.0 * 2, level.size.1);
        self.arrows.clear();
        self.hit_matrix.reset(self.level_size);
        for (index, (x, y, directions)) in level.arrows.iter().enumerate() {
            let directions = directions.replace('l', "ll").replace('r', "rr");
            let arrow = Arrow::from_directions(Point::new(*x as i32 * 2, *y as i32), &directions);
            // every cell of the arrow leads to its index in self.arrows
            for part in &arrow.parts {
                let cell = part.point();
                self.hit_matrix
                    .set(cell.x as u32, cell.y as u32, index as u32);
            }
            self.arrows.push(Some(arrow));
        }
        self.origin_point = Point::new(
            ((ctx.scene_size().width as i32) - (self.level_size.width as i32)) / 2,
            ((ctx.scene_size().height as i32) - (self.level_size.height as i32)) / 2,
        );
        self.selected_arrow = None;
    }

    fn on_exit(&mut self, _ctx: &mut Ctx) {}

    fn on_close(&mut self, _ctx: &mut Ctx) {}

    fn on_update(&mut self, _ctx: &mut Ctx, _ticks: u64) {}

    fn on_key_pressed(&mut self, _ctx: &mut Ctx, _key: Key, _ch: char) {}

    fn on_mouse_event(&mut self, _ctx: &mut Ctx, ev: &MouseEvent) {
        match ev {
            MouseEvent::Enter |
            MouseEvent::Leave => self.selected_arrow = None,
            MouseEvent::Over(point) => self.update_selected_arrow(point.x, point.y),
            MouseEvent::Pressed(med) => self.update_selected_arrow(med.x, med.y),
            _ => {}
        }

    }

    fn on_resize(&mut self, _ctx: &mut Ctx, _size: Size) {}
}
