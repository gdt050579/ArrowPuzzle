mod common;
mod menu_button;
mod main_scene;
mod arrow;

use appcui::prelude::*;
use common::*;
use main_scene::MainScene;
use arrow::Arrow;
use arrow::Direction;
use menu_button::MenuButton;        


fn main() -> Result<(), appcui::system::Error> {
    App::scene_app(GameData::new())
        .fps(30)
        .scene(Screens::Main, MainScene::new())
        .start_scene(Screens::Main)
        .run()
}