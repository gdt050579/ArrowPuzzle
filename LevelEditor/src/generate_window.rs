//! Asks for a difficulty and fills the shape of the level with arrows.

use crate::arrowgen;
use crate::level::{Level, Pos};
use appcui::prelude::*;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_DIFFICULTY: u32 = 10;

pub struct Generated {
    /// Cells of every arrow, from the tail to the head.
    pub arrows: Vec<Vec<Pos>>,
    /// From 1 to `MAX_DIFFICULTY`.
    pub difficulty: u32,
}

#[ModalWindow(events = ButtonEvents, response = Generated)]
pub struct GenerateWindow {
    /// Only the size and the cleared cells are used.
    level: Level,
    difficulty: Handle<HSlider<u32>>,
    generate: Handle<Button>,
    cancel: Handle<Button>,
}

impl GenerateWindow {
    pub fn new(level: &Level, difficulty: u32) -> Self {
        let mut win = Self {
            base: ModalWindow::new("Generate", layout!("a:c,w:60,h:12"), window::Flags::None),
            level: level.clone(),
            difficulty: Handle::None,
            generate: Handle::None,
            cancel: Handle::None,
        };
        let (width, height) = level.size();
        let shape = format!("Shape: {width} x {height}, {} points to fill", level.usable_cells());
        win.add(Label::new(&shape, layout!("l:1,t:1,r:1,h:1")));
        let note = match (level.arrows().len(), level.usable_cells()) {
            (0, 0..=900) => String::new(),
            (0, _) => "Large levels can take up to 10 seconds.".to_string(),
            (n, 0..=900) => format!("The current arrows ({n}) will be replaced."),
            (n, _) => format!("The current arrows ({n}) will be replaced. May take 10 seconds."),
        };
        win.add(Label::new(&note, layout!("l:1,t:2,r:1,h:1")));
        win.add(label!("'&Difficulty:',l:1,t:4,w:11,h:1"));
        win.add(label!("easy,l:13,t:5,w:4,h:1"));
        win.add(label!("hard,l:47,t:5,w:4,h:1"));
        win.generate = win.add(button!("'&Generate',x:14,y:8,w:13"));
        win.cancel = win.add(button!("'&Cancel',x:31,y:8,w:13"));
        // Added last, so it has the focus: the arrow keys change the difficulty.
        let mut slider = hslider!("u32,1,10,1,l:13,t:4,w:42,h:1,flags:ShowValue");
        slider.set_value(difficulty);
        win.difficulty = win.add(slider);
        win
    }

    fn generate(&mut self) {
        let difficulty = self.control(self.difficulty).map_or(1, |s| s.value());
        let scale = (difficulty - 1) as f32 / (MAX_DIFFICULTY - 1) as f32;
        // a different level every time
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
        match arrowgen::generate(self.level.size(), |pos| !self.level.is_cleared(pos), scale, seed) {
            Ok(arrows) => self.exit_with(Generated { arrows, difficulty }),
            Err(error) => dialogs::error("Generate", &error),
        }
    }
}

impl ButtonEvents for GenerateWindow {
    fn on_pressed(&mut self, handle: Handle<Button>) -> EventProcessStatus {
        if handle == self.generate {
            self.generate();
        } else if handle == self.cancel {
            self.exit();
        }
        EventProcessStatus::Processed
    }
}
