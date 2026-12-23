mod arrowgen;
mod convert_window;
mod generate_window;
mod import_window;
mod level;
mod level_board;
mod main_window;

use appcui::prelude::*;
use main_window::MainWin;

fn main() -> Result<(), appcui::system::Error> {
    App::main_window(MainWin::new)
        .title("Arrow levels editor")
        .app_bar()
        .command_bar()
        .run()
}
