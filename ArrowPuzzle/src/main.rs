mod common;
mod menu_button;
mod main_scene;
mod game_scene;
mod victory_scene;
mod lose_scene;
mod hit_matrix;
mod scroll_view;
mod arrow;
mod backgound_arrow_anim;

use appcui::prelude::*;
use common::*;
use main_scene::MainScene;
use menu_button::MenuButton;        
use backgound_arrow_anim::BackgoundArrowAnim;
use game_scene::GameScene;
use victory_scene::VictoryScene;
use lose_scene::LoseScene;
use hit_matrix::HitMatrix;
use scroll_view::ScrollView;

fn main() -> Result<(), appcui::system::Error> {
    App::scene_app(GameData::new())
        .fps(30)
        .scene(Screens::Main, MainScene::new())
        .scene(Screens::Game, GameScene::new())
        .scene(Screens::Victory, VictoryScene::new())
        .scene(Screens::Lose, LoseScene::new())
        .start_scene(Screens::Main)
        .run()
}