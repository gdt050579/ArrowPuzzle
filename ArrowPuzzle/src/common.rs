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
    "QVIKChMAHDCCwSUiTAATaAHVAjKEYhlAGPglACgBA8GoKDByQPCA",
    "QVIMDB0ABVOGXgxVCEPbE/sDtiAZ0KEHpgkp0NcgAAiCE8DKfD4Np53IxPxyIeMPDhOs",
    "QVIMDCMAALW3jUOkoMUpG0g4sIscWIyRghGJIsDrDWBMyE3gAfzoVohCESDZXrO0GjXg",
    "QVIQEEMAPFRgtSBwjyj1jvz0iGQHDjk8eV8ngIcQ4JHGTCuxIBweBvOvAx8F8lyqyRIpw7Kcca7Hj6woE3k+SUBlqHaJEJSwdp/gFtPGwKDRrk/lX56A0GA=",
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
