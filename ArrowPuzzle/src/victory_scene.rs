use crate::common::*;
use appcui::prelude::*;

/// Shown after all the arrows of a level have been removed.
pub struct VictoryScene {}

impl VictoryScene {
    pub fn new() -> Self {
        Self {}
    }
}

impl Scene<GameData, Screens> for VictoryScene {
    fn on_paint(&self, _: &Ctx, surface: &mut Surface) {
        surface.clear(char!("' ',w,black"));
    }
}
