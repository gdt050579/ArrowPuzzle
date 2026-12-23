use appcui::prelude::*;

#[derive(SharedData)]
pub struct GameData {}
impl GameData {
    pub fn new() -> Self {
        Self {}
    }
}

#[derive(SceneType, Copy, Clone)]
pub enum Screens {
    Main,
    Game,
    Victory,
    Lose,
}

pub type Ctx = Context<GameData, Screens>;
