use appcui::prelude::*;

static LEVELS: &[&str] = &[
    "QVIEBAIAoQATYA==",
    "QVIFBQgAYCYghQoWjnPA",
    "QVIFBQMAoCAgQ4ZhHIA=",
    "QVIGBgcAZqKTBYwIcKhKEA==",
    "QVIGBgcAYAmhJlIAgQnkiwA=",
    "QVIICAkAYNeMBLBgA4ACQBlAAmiAEhoBAA==",
    "QVIICA0AxPgQLoFQsYBBwLBBwKiIVCeLDgsA",
    "QVIICAwAPAFgvWlfeUqClAY55YF4CMAA",
];

#[derive(SharedData)]
pub struct GameData {
    pub levels: &'static [&'static str],
    pub current_level: usize,
}
impl GameData {
    pub fn new() -> Self {
        Self {
            levels: LEVELS,
            current_level: 0,
        }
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
