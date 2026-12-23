use crate::HitMatrix;
use crate::arrow::Arrow;
use crate::common::*;
use appcui::prelude::*;
use level_data::ExportLevel;

/// How many hearts the player has when a level starts.
const MAX_HEARTS: u32 = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Hit,
    Move,
    Error,
}

pub struct GameScene {
    state: State,
    level_size: Size,
    arrows: Vec<Option<Arrow>>,
    hit_matrix: HitMatrix,
    origin_point: Point,
    selected_arrow: Option<usize>,
    hearts: u32,
}
impl GameScene {
    pub fn new() -> Self {
        Self {
            state: State::Hit,
            level_size: Size::ZERO,
            arrows: Vec::with_capacity(16),
            hit_matrix: HitMatrix::new(),
            origin_point: Point::ORIGIN,
            selected_arrow: None,
            hearts: MAX_HEARTS,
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
    fn enter_hit_state(&mut self) {
        self.state = State::Hit;
        self.selected_arrow = None;
    }
    fn update_move(&mut self) {
        let Some(index) = self.selected_arrow else {
            return self.enter_hit_state();
        };
        let Some(arrow) = &mut self.arrows[index] else {
            return self.enter_hit_state();
        };
        arrow.move_next();
        if let Some(head) = arrow.head() {
            let p = head.point();
            if self.hit_matrix.contains(p.x, p.y) && !self.hit_matrix.is_empty(p.x as u32, p.y as u32) {
                self.state = State::Error;
                self.hearts = self.hearts.saturating_sub(1);
                return;
            }
        }
        // the parts before `start` are only the trail
        let has_left = arrow.parts[arrow.start..].iter().all(|part| {
            let p = part.point();
            !self.hit_matrix.contains(p.x, p.y)
        });
        if has_left {
            // the arrow kept its cells in the hit matrix until now
            for part in &arrow.parts {
                let p = part.point();
                if self.hit_matrix.contains(p.x, p.y) {
                    self.hit_matrix.clear_cell(p.x as u32, p.y as u32);
                }
            }
            self.arrows[index] = None;
            self.enter_hit_state();
        }
    }
    fn update_error(&mut self) {
        let arrow = self.selected_arrow.and_then(|index| self.arrows[index].as_mut());
        let is_moving = arrow.is_some_and(|arrow| arrow.move_back());
        if !is_moving {
            self.enter_hit_state();
        }
    }
    /// The hearts are centered at the top of the screen; the lost ones are gray.
    fn paint_hearts(&self, ctx: &Ctx, surface: &mut Surface) {
        // one character for each heart and one space between them
        let left = (ctx.scene_size().width as i32 - (MAX_HEARTS as i32 * 2 - 1)) / 2;
        for i in 0..MAX_HEARTS {
            let attr = if i < self.hearts {
                charattr!("red,black")
            } else {
                charattr!("gray,black")
            };
            surface.write_char(left + i as i32 * 2, 1, Character::with_attributes('♥', attr));
        }
    }
}
impl Scene<GameData, Screens> for GameScene {
    fn on_paint(&self, ctx: &Ctx, surface: &mut Surface) {
        surface.clear(char!("' ',w,black"));

        // paint the arrows
        let selected = self.selected_arrow.unwrap_or(usize::MAX);
        let attr = match self.state {
            State::Hit => charattr!("w,black"),
            State::Move | State::Error => charattr!("gray,black"),
        };
        for (index, arrow) in self.arrows.iter().enumerate() {
            if let Some(arrow) = arrow
                && index != selected
            {
                arrow.paint(surface, attr, charattr!("black,black"), self.origin_point);
            }
        }
        // the selected arrow is painted last, so that it is on top of the others when it moves
        if let Some(Some(arrow)) = self.arrows.get(selected) {
            let attr = match self.state {
                State::Hit | State::Move => charattr!("aqua,black"),
                State::Error => charattr!("red,black"),
            };
            arrow.paint(surface, attr, charattr!("black,black"), self.origin_point);
        }
        self.paint_hearts(ctx, surface);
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
        self.hearts = MAX_HEARTS;
        self.enter_hit_state();
    }

    fn on_exit(&mut self, _ctx: &mut Ctx) {}

    fn on_close(&mut self, _ctx: &mut Ctx) {}

    fn on_update(&mut self, ctx: &mut Ctx, _ticks: u64) {
        match self.state {
            State::Hit => {}
            State::Move => {
                self.update_move();
                // only a move can remove the last arrow
                if self.arrows.iter().all(|arrow| arrow.is_none()) {
                    ctx.goto_scene(Screens::Victory);
                }
            }
            State::Error => {
                self.update_error();
                // wait until the arrow is back in its place, so that the last hit can be seen
                if self.state == State::Hit && self.hearts == 0 {
                    ctx.goto_scene(Screens::Lose);
                }
            }
        }
    }

    fn on_key_pressed(&mut self, _ctx: &mut Ctx, _key: Key, _ch: char) {}

    fn on_mouse_event(&mut self, _ctx: &mut Ctx, ev: &MouseEvent) {
        // the mouse is ignored while an arrow moves
        if self.state != State::Hit {
            return;
        }
        match ev {
            MouseEvent::Enter |
            MouseEvent::Leave => self.selected_arrow = None,
            MouseEvent::Over(point) => self.update_selected_arrow(point.x, point.y),
            // the second of two quick clicks is reported as a double click
            MouseEvent::Pressed(med) | MouseEvent::DoubleClick(med) => {
                self.update_selected_arrow(med.x, med.y);
                if self.selected_arrow.is_some() {
                    self.state = State::Move;
                }
            }
            _ => {}
        }

    }

    fn on_resize(&mut self, _ctx: &mut Ctx, _size: Size) {}
}
