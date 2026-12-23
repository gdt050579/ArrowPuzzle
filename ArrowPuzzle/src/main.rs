mod common;
mod menu_button;
mod main_scene;
mod arrow;
mod backgound_arrow_anim;

use appcui::prelude::*;
use common::*;
use main_scene::MainScene;
use menu_button::MenuButton;        
use backgound_arrow_anim::BackgoundArrowAnim;

fn main() -> Result<(), appcui::system::Error> {
    App::scene_app(GameData::new())
        .fps(30)
        .scene(Screens::Main, MainScene::new())
        .start_scene(Screens::Main)
        .run()
}