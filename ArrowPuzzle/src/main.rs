mod common;
mod menu_button;
mod main_scene;
mod game_scene;
mod arrow;
mod backgound_arrow_anim;

use appcui::prelude::*;
use common::*;
use main_scene::MainScene;
use menu_button::MenuButton;        
use backgound_arrow_anim::BackgoundArrowAnim;
use game_scene::GameScene;

fn main() -> Result<(), appcui::system::Error> {
    App::scene_app(GameData::new())
        .fps(30)
        .scene(Screens::Main, MainScene::new())
        .scene(Screens::Game, GameScene::new())
        .start_scene(Screens::Main)
        .run()
}