use crate::level_board::{arrow_color, levelboard, LevelBoard, SELECTED};
use crate::convert_window::ConvertWindow;
use crate::generate_window::GenerateWindow;
use crate::import_window::ImportWindow;
use crate::level::{Arrow, CheckResult, Level};
use appcui::prelude::*;
use appcui::ui::appbar::{MenuButton, Side};

const DEFAULT_SIZE: u32 = 10;

/// A row of the arrows list. It is painted here, and not by the ListView, because the ListView
/// shows the current row and the colours of the rows only while it has the focus.
struct ArrowRow {
    id: u32,
    start: (u32, u32),
    directions: String,
    selected: bool,
}

impl ArrowRow {
    fn new(arrow: &Arrow) -> Self {
        Self {
            id: arrow.id,
            start: arrow.cells[0],
            directions: with_symbols(&arrow.directions()),
            selected: false,
        }
    }
}

/// The list shows `→ ↓` instead of `rd` and so on; the exported level keeps the letters.
fn with_symbols(directions: &str) -> String {
    directions
        .chars()
        .map(|letter| match letter {
            'l' => "←",
            'r' => "→",
            'u' => "↑",
            'd' => "↓",
            _ => "?",
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl listview::ListItem for ArrowRow {
    fn columns_count() -> u16 {
        3
    }

    fn column(index: u16) -> Column {
        match index {
            0 => Column::new("#", 7, TextAlignment::Left),
            1 => Column::new("Start", 7, TextAlignment::Left),
            _ => Column::new("Directions", 80, TextAlignment::Left),
        }
    }

    fn render_method(&self, _column_index: u16) -> Option<listview::RenderMethod<'_>> {
        Some(listview::RenderMethod::Custom)
    }

    fn paint(&self, column_index: u32, _width: u16, surface: &mut Surface, _theme: &Theme, _attr: Option<CharAttribute>) {
        let attr = if self.selected {
            SELECTED
        } else {
            CharAttribute::with_fore_color(arrow_color(self.id))
        };
        if self.selected {
            surface.clear(Character::with_attributes(' ', attr));
        }
        let text = match column_index {
            0 => self.id.to_string(),
            1 => format!("{},{}", self.start.0, self.start.1),
            _ => self.directions.clone(),
        };
        surface.write_string(0, 0, &text, attr, false);
    }

    fn compare(&self, other: &Self, column_index: u16) -> std::cmp::Ordering {
        match column_index {
            0 => self.id.cmp(&other.id),
            1 => self.start.cmp(&other.start),
            2 => self.directions.cmp(&other.directions),
            // the list asks for a column that does not exist when it is not sorted
            _ => std::cmp::Ordering::Equal,
        }
    }
}

#[MainWindow(
    events = ButtonEvents + CommandBarEvents + MenuEvents + AppBarEvents + WindowEvents
        + ListViewEvents<ArrowRow> + NumericSelectorEvents<u32>,
    custom_events = LevelBoardEvents,
    commands = [New, Save, Check, Convert, Import, Generate, Reverse, Delete, Exit]
)]
pub struct MainWin {
    menu: Handle<MenuButton>,
    board: Handle<LevelBoard>,
    list: Handle<ListView<ArrowRow>>,
    width: Handle<NumericSelector<u32>>,
    height: Handle<NumericSelector<u32>>,
    status: Handle<Label>,
    reverse: Handle<Button>,
    delete: Handle<Button>,
    modified: bool,
    /// The last difficulty used to generate a level.
    difficulty: u32,
}

impl MainWin {
    pub fn new() -> Self {
        let mut win = Self {
            base: MainWindow::new(),
            menu: Handle::None,
            board: Handle::None,
            list: Handle::None,
            width: Handle::None,
            height: Handle::None,
            status: Handle::None,
            reverse: Handle::None,
            delete: Handle::None,
            modified: false,
            difficulty: 5,
        };
        win.menu = win.appbar().add(MenuButton::new(
            "&Level",
            menu!(
                "class: MainWin, items:[
                    {&New,Ctrl+N,cmd:New},
                    {&Save,Ctrl+S,cmd:Save},
                    {-},
                    {'&Generate ...',F4,cmd:Generate},
                    {'&Check (can it be solved?)',F5,cmd:Check},
                    {'Con&vert ...',F7,cmd:Convert},
                    {'&Import ...',cmd:Import},
                    {-},
                    {E&xit,cmd:Exit}
                ]"
            ),
            0,
            Side::Left,
        ));
        let mut splitter = vsplitter!("pos:70%,d:f,resize:PreserveRightPanelSize,min-left-width:20,min-right-width:36");

        // right side: the configuration
        let right = vsplitter::Panel::Right;
        splitter.add(right, label!("'&Width:',l:1,t:1,w:7,h:1"));
        win.width = splitter.add(right, numericselector!("u32,10,2,99,1,l:10,t:1,r:1"));
        splitter.add(right, label!("'&Height:',l:1,t:3,w:7,h:1"));
        win.height = splitter.add(right, numericselector!("u32,10,2,99,1,l:10,t:3,r:1"));
        win.status = splitter.add(right, label!("'',l:1,t:5,r:1,h:1"));
        let mut panel = panel!("Arrows,l:1,t:6,r:1,b:4");
        win.list = panel.add(listview!("ArrowRow,d:f,view:Details,flags: ScrollBars+CheckBoxes"));
        splitter.add(right, panel);
        win.reverse = splitter.add(right, button!("'&Reverse',l:1,b:1,w:16"));
        win.delete = splitter.add(right, button!("'&Delete',r:1,b:1,w:16"));

        // left side: the drawing
        let level = Level::new(DEFAULT_SIZE, DEFAULT_SIZE);
        win.board = splitter.add(vsplitter::Panel::Left, LevelBoard::new(level, layout!("d:f")));
        win.add(splitter);
        let h = win.board;
        if let Some(board) = win.control_mut(h) {
            board.request_focus();
        }
        win.refresh();
        win
    }

    fn level(&self) -> &Level {
        self.control(self.board).expect("the board is never removed").level()
    }

    fn edit(&mut self, change: impl FnOnce(&mut Level)) {
        let h = self.board;
        if let Some(board) = self.control_mut(h) {
            board.edit(change);
        }
        self.modified = true;
        self.refresh();
    }

    /// Fills the list and the status line again; called after every change of the level.
    fn refresh(&mut self) {
        let level = self.level();
        let status = format!("Arrows: {}, empty cells: {}", level.arrows().len(), level.empty_cells());
        let rows: Vec<_> = level.arrows().iter().map(ArrowRow::new).collect();
        let h = self.status;
        if let Some(label) = self.control_mut(h) {
            label.set_caption(&status);
        }
        let h = self.list;
        if let Some(list) = self.control_mut(h) {
            list.clear();
            for row in rows {
                list.add(row);
            }
        }
        self.sync_selection();
    }

    /// Keeps the board and the list in sync: the current row is always the selected arrow.
    fn sync_selection(&mut self) {
        let Some(id) = self.control(self.board).and_then(|c| c.selected()) else {
            // nothing is selected (e.g. after a delete): use the current row of the list
            let id = self.control(self.list).and_then(|l| l.current_item()).map(|row| row.id);
            return self.select(id);
        };
        let h = self.list;
        if let Some(list) = self.control_mut(h) {
            // ListView has no method that sets the current item, so its own keys are used.
            // This also works when the user has sorted the list.
            list.on_key_pressed(Key::from(KeyCode::Home), '\0');
            for _ in 0..list.items_count() {
                if list.current_item().is_some_and(|row| row.id == id) {
                    break;
                }
                list.on_key_pressed(Key::from(KeyCode::Down), '\0');
            }
        }
        self.select(Some(id));
    }

    /// Highlights an arrow on the board and in the list.
    fn select(&mut self, id: Option<u32>) {
        let h = self.board;
        if let Some(board) = self.control_mut(h) {
            board.select(id);
        }
        let h = self.list;
        if let Some(list) = self.control_mut(h) {
            for i in 0..list.items_count() {
                if let Some(row) = list.item_mut(i) {
                    row.selected = Some(row.id) == id;
                }
            }
        }
    }

    /// The arrows marked with a check box in the list.
    fn marked(&self) -> Vec<u32> {
        let Some(list) = self.control(self.list) else {
            return Vec::new();
        };
        (0..list.items_count())
            .filter(|&i| list.is_item_selected(i))
            .filter_map(|i| list.item(i).map(|row| row.id))
            .collect()
    }

    fn delete_arrows(&mut self) {
        let mut ids = self.marked();
        if ids.is_empty() {
            ids.extend(self.control(self.board).and_then(|c| c.selected()));
        }
        if ids.is_empty() {
            dialogs::message("Delete", "Select an arrow first.");
        } else if ids.len() == 1 || dialogs::validate("Delete", &format!("Delete the {} marked arrows ?", ids.len())) {
            self.edit(|level| level.remove(&ids));
        }
    }

    fn reverse_arrow(&mut self) {
        match self.control(self.board).and_then(|c| c.selected()) {
            Some(id) => self.edit(|level| level.reverse(id)),
            None => dialogs::message("Reverse", "Select an arrow first."),
        }
    }

    fn confirm_losing_changes(&self, title: &str) -> bool {
        let is_empty = self.level().arrows().is_empty() && !self.level().has_cleared_cells();
        let nothing_to_lose = !self.modified || is_empty;
        nothing_to_lose || dialogs::validate(title, "The current level will be lost. Continue ?")
    }

    fn new_level(&mut self) {
        if self.confirm_losing_changes("New level") {
            self.edit(|level| *level = Level::new(level.size().0, level.size().1));
            self.modified = false;
        }
    }

    fn save(&mut self) {
        // TODO: write `export` to a file, then set `self.modified` to false.
        let export = self.level().export();
        let text = format!(
            "Saving is not implemented yet.\nThe level ({} x {}, {} arrows) was not written.",
            export.size.0,
            export.size.1,
            export.arrows.len()
        );
        dialogs::alert("Save", &text);
    }

    fn check(&mut self) {
        let empty = match self.level().empty_cells() {
            0 => String::new(),
            n => format!("\n(cells without an arrow: {n})"),
        };
        match self.level().check() {
            CheckResult::Empty => dialogs::alert("Check", "There are no arrows yet."),
            CheckResult::Solvable { rounds } => {
                dialogs::message("Check", &format!("The puzzle can be solved, in {rounds} round(s).{empty}"))
            }
            CheckResult::Stuck(ids) => {
                self.select(Some(ids[0]));
                self.sync_selection();
                let mut names: Vec<String> = ids.iter().take(8).map(|id| format!("#{id}")).collect();
                if ids.len() > names.len() {
                    names.push(format!("and {} more", ids.len() - names.len()));
                }
                let text = format!("The puzzle can NOT be solved !\nBlocked: {}{empty}", names.join(", "));
                dialogs::error("Check", &text);
            }
        }
    }

    fn convert(&mut self) {
        ConvertWindow::new(&self.level().export()).show();
    }

    fn import(&mut self) {
        let Some(level) = ImportWindow::new().show() else {
            return;
        };
        if !self.confirm_losing_changes("Import") {
            return;
        }
        let (width, height) = level.size();
        self.edit(|current| *current = level);
        for (h, value) in [(self.width, width), (self.height, height)] {
            if let Some(selector) = self.control_mut(h) {
                selector.set_value(value);
            }
        }
        self.modified = false;
    }

    /// The arrows are replaced only if a new level was generated; Cancel keeps them.
    fn generate(&mut self) {
        if let Some(result) = GenerateWindow::new(self.level(), self.difficulty).show() {
            self.difficulty = result.difficulty;
            self.edit(|level| level.set_arrows(result.arrows));
        }
    }

    fn exit(&mut self) {
        if self.confirm_losing_changes("Exit") {
            App::close();
        }
    }

    fn run(&mut self, command: mainwin::Commands) {
        match command {
            mainwin::Commands::New => self.new_level(),
            mainwin::Commands::Save => self.save(),
            mainwin::Commands::Check => self.check(),
            mainwin::Commands::Convert => self.convert(),
            mainwin::Commands::Import => self.import(),
            mainwin::Commands::Generate => self.generate(),
            mainwin::Commands::Reverse => self.reverse_arrow(),
            mainwin::Commands::Delete => self.delete_arrows(),
            mainwin::Commands::Exit => self.exit(),
        }
    }
}

impl LevelBoardEvents for MainWin {
    fn on_event(&mut self, _: Handle<LevelBoard>, event: levelboard::Events) -> EventProcessStatus {
        match event {
            levelboard::Events::ArrowAdded | levelboard::Events::ShapeChanged => {
                self.modified = true;
                self.refresh();
            }
            levelboard::Events::SelectionChanged => self.sync_selection(),
        }
        EventProcessStatus::Processed
    }
}

impl ListViewEvents<ArrowRow> for MainWin {
    fn on_current_item_changed(&mut self, handle: Handle<ListView<ArrowRow>>) -> EventProcessStatus {
        let id = self.control(handle).and_then(|l| l.current_item()).map(|row| row.id);
        self.select(id);
        EventProcessStatus::Processed
    }
}

impl NumericSelectorEvents<u32> for MainWin {
    fn on_value_changed(&mut self, _: Handle<NumericSelector<u32>>, _: u32) -> EventProcessStatus {
        let old = self.level().size();
        let width = self.control(self.width).map_or(old.0, |c| c.value());
        let height = self.control(self.height).map_or(old.1, |c| c.value());
        if (width, height) == old {
            return EventProcessStatus::Ignored;
        }
        let lost = self.level().outside(width, height).len();
        let question = format!("{lost} arrow(s) do not fit in {width} x {height} and will be deleted.\nContinue ?");
        if lost == 0 || dialogs::validate("Size", &question) {
            self.edit(|level| level.resize(width, height));
        } else {
            for (h, value) in [(self.width, old.0), (self.height, old.1)] {
                if let Some(selector) = self.control_mut(h) {
                    selector.set_value(value);
                }
            }
        }
        EventProcessStatus::Processed
    }
}

impl ButtonEvents for MainWin {
    fn on_pressed(&mut self, handle: Handle<Button>) -> EventProcessStatus {
        if handle == self.reverse {
            self.reverse_arrow();
        } else if handle == self.delete {
            self.delete_arrows();
        }
        EventProcessStatus::Processed
    }
}

impl MenuEvents for MainWin {
    fn on_command(&mut self, _: Handle<Menu>, _: Handle<menu::Command>, command: mainwin::Commands) {
        self.run(command);
    }
}

impl AppBarEvents for MainWin {
    fn on_update(&self, appbar: &mut AppBar) {
        appbar.show(self.menu);
    }
}

impl CommandBarEvents for MainWin {
    fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
        commandbar.set(key!("F4"), "Generate", mainwin::Commands::Generate);
        commandbar.set(key!("F5"), "Check", mainwin::Commands::Check);
        commandbar.set(key!("F6"), "Reverse", mainwin::Commands::Reverse);
        commandbar.set(key!("F7"), "Convert", mainwin::Commands::Convert);
        commandbar.set(key!("F8"), "Delete", mainwin::Commands::Delete);
        commandbar.set(key!("F10"), "Exit", mainwin::Commands::Exit);
    }

    fn on_event(&mut self, command: mainwin::Commands) {
        self.run(command);
    }
}

impl WindowEvents for MainWin {
    /// Escape closes the application.
    fn on_cancel(&mut self) -> ActionRequest {
        if self.confirm_losing_changes("Exit") {
            ActionRequest::Allow
        } else {
            ActionRequest::Deny
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Runs the real UI on a simulated 80x24 terminal.
    /// `cargo test -- --nocapture` shows the painted screens.
    fn run(script: &str) {
        // AppCUI allows one running application per process, and tests run in parallel
        static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
        let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        App::main_window(MainWin::new)
            .size(Size::new(80, 24))
            .app_bar()
            .command_bar()
            .debug_script(script)
            .run()
            .unwrap();
    }

    #[test]
    fn list_shows_symbols() {
        assert_eq!(with_symbols("lurrd"), "← ↑ → → ↓");
    }

    #[test]
    fn rows_are_not_reordered_unless_sorted() {
        use listview::ListItem;
        let row = |id, directions: &str| ArrowRow { id, start: (0, 0), directions: directions.into(), selected: false };
        let (first, second) = (row(1, "r"), row(2, "l"));
        assert!(first.compare(&second, 0).is_lt());
        assert!(first.compare(&second, 2).is_gt());
        assert!(first.compare(&second, u16::MAX).is_eq());
    }

    #[test]
    fn ui_draw_reverse_check_delete() {
        run("
            // the mouse skips cells, so the gaps are filled
            Mouse.Press(4,4,left)
            Mouse.Move(8,4)
            Mouse.Move(14,8)
            Screen.Paint('drawing')
            Mouse.Release(14,8,left)
            Mouse.Drag(20,8,22,4)
            Screen.Paint('two arrows')
            // select the first arrow on the board, then reverse it
            Mouse.Click(4,4,left)
            Keyboard.Press(F6)
            Screen.Paint('first one reversed')
            Keyboard.Press(F5)
            Screen.Paint('solvable')
            Keyboard.Press(Enter)
            Keyboard.Press(F8)
            Screen.Paint('first one deleted')
        ");
    }

    #[test]
    fn ui_convert_copies_base64() {
        run("
            Mouse.Drag(4,4,6,4)
            Mouse.Click(2,0,left)
            Screen.Paint('menu')
            Keyboard.Press(Escape)
            Keyboard.Press(F7)
            Screen.Paint('convert')
            Keyboard.Press(Enter)
            Clipboard.Assert('QVIKCgEAsAAAAAAAAAAAAAAAAA==')
            Screen.Paint('copied')
            // the text is readonly
            Mouse.Click(20,10,left)
            Keyboard.TypeText('x')
            Screen.Paint('readonly')
            Keyboard.Press(Alt+L)
            Screen.Paint('closed')
            Screen.Paint('closed 2')
        ");
    }

    #[test]
    fn ui_import() {
        run("
            // cancelled: nothing changes
            Mouse.Drag(4,4,6,4)
            Mouse.Click(2,0,left)
            Mouse.Click(5,8,left)
            Screen.Paint('import')
            Keyboard.Press(Alt+C)
            // not a level: the window stays open
            Mouse.Click(2,0,left)
            Mouse.Click(5,8,left)
            Clipboard.SetText('Zm9vYmFy')
            Keyboard.Press(Ctrl+V)
            Keyboard.Press(Alt+I)
            Screen.Paint('invalid')
            Keyboard.Press(Enter)
            // pasting again replaces the text; this is the MEDIUM 5x5 level of arrow_levels
            Clipboard.SetText('QVIFBQcAYqQQolYEQfng')
            Keyboard.Press(Ctrl+V)
            Screen.Paint('pasted')
            Keyboard.Press(Enter)
            Screen.Paint('replace ?')
            Keyboard.Press(Alt+Y)
            Mouse.Move(0,0)
            Screen.Paint('imported')
            // it can be edited, and converting it gives the same text
            Mouse.Click(4,4,left)
            Keyboard.Press(F6)
            Keyboard.Press(F6)
            Clipboard.SetText('something else')
            Keyboard.Press(F7)
            Keyboard.Press(Enter)
            Clipboard.Assert('QVIFBQcAYqQQolYEQfng')
            Screen.Paint('converted back')
        ");
    }

    #[test]
    fn ui_generate() {
        run("
            Mouse.Click(2,0,left)
            Screen.Paint('menu')
            Keyboard.Press(Escape)
            // a hole in the middle, and an arrow that will be replaced
            Keyboard.SetModifiers(Ctrl)
            Mouse.Drag(10,7,14,7)
            Mouse.Drag(10,8,14,8)
            Keyboard.SetModifiers(None)
            Mouse.Drag(4,4,10,4)
            Keyboard.Press(F4)
            Screen.Paint('generate')
            Keyboard.Press(Right,3)
            Screen.Paint('harder')
            Keyboard.Press(Alt+C)
            Screen.Paint('cancelled: the arrow is still there')
            Keyboard.Press(F4)
            Keyboard.Press(Right,3)
            Keyboard.Press(Alt+G)
            Screen.Paint('generated')
            Keyboard.Press(F5)
            Screen.Paint('check')
            Keyboard.Press(Enter)
            Keyboard.Press(F4)
            Screen.Paint('the difficulty is remembered')
        ");
    }

    #[test]
    fn ui_shape() {
        run("
            // clears a diagonal, although the mouse skips cells
            Keyboard.SetModifiers(Ctrl)
            Mouse.Drag(4,4,22,13)
            Keyboard.SetModifiers(None)
            Screen.Paint('diagonal cleared')
            // an arrow stops in front of a cleared cell, and cannot start on one
            Mouse.Drag(4,9,20,9)
            Mouse.Drag(4,4,12,4)
            Screen.Paint('arrow stopped')
            // the first cell decides: starting on a cleared cell restores all of them,
            // and Ctrl can be released before the mouse button
            Keyboard.SetModifiers(Ctrl)
            Mouse.Press(4,4,left)
            Keyboard.SetModifiers(None)
            Mouse.Move(8,6)
            Mouse.Release(8,6,left)
            Screen.Paint('three cells restored')
            // the cells of an arrow stay; leaving the level and coming back draws no line
            Keyboard.SetModifiers(Ctrl)
            Mouse.Press(6,8,left)
            Mouse.Move(6,10)
            Mouse.Move(6,16)
            Mouse.Move(12,13)
            Mouse.Release(12,13,left)
            Screen.Paint('around the arrow')
            // Escape cancels
            Mouse.Press(18,4,left)
            Mouse.Move(22,4)
            Keyboard.SetModifiers(None)
            Keyboard.Press(Escape)
            Mouse.Release(22,4,left)
            Screen.Paint('cancelled')
            Keyboard.Press(Ctrl+N)
            Screen.Paint('asks first')
        ");
    }

    #[test]
    fn ui_stuck_level() {
        run("
            // two arrows facing each other
            Mouse.Drag(4,4,6,4)
            Mouse.Drag(22,4,20,4)
            // a click on an empty cell does not create an arrow
            Mouse.Click(4,7,left)
            // Escape cancels the arrow being drawn
            Mouse.Press(4,9,left)
            Mouse.Move(10,9)
            Keyboard.Press(Escape)
            Mouse.Release(10,9,left)
            Keyboard.Press(F5)
            Screen.Paint('stuck')
        ");
    }

    #[test]
    fn ui_resize_and_marked_arrows() {
        run("
            Mouse.Drag(4,4,10,4)
            Mouse.Drag(4,6,22,6)
            Mouse.Drag(4,8,10,8)
            // decrease the width: the second arrow no longer fits
            Mouse.Click(54,2,left)
            Screen.Paint('question')
            Keyboard.Press(Escape)
            Mouse.Click(54,2,left)
            Keyboard.Press(Alt+Y)
            // mark both arrows in the list and delete them
            Mouse.Click(50,9,left)
            Keyboard.Press(Space)
            Keyboard.Press(Down)
            Keyboard.Press(Space)
            Screen.Paint('marked, list focused')
            Keyboard.Press(F8)
            Keyboard.Press(Alt+Y)
            Mouse.Move(0,0)
            Screen.Paint('deleted')
            Mouse.Drag(4,4,10,4)
            Keyboard.Press(Ctrl+N)
            Screen.Paint('new ?')
            Keyboard.Press(Alt+Y)
            Mouse.Drag(4,4,10,4)
            Keyboard.Press(Ctrl+S)
            Screen.Paint('save')
        ");
    }

    #[test]
    fn ui_large_level_scrolls() {
        run("
            // height: type 40
            Mouse.Click(60,4,left)
            Keyboard.Press(Backspace,2)
            Keyboard.TypeText('40')
            Keyboard.Press(Enter)
            Screen.Paint('10 x 40, focus on the height')
            // drawing below the visible part scrolls the board
            Mouse.Press(4,18,left)
            Mouse.Move(4,22)
            Mouse.Move(4,23)
            Mouse.Release(4,23,left)
            Screen.Paint('drawn while scrolling')
            // the arrow of the scrollbar, then the wheel
            Mouse.Click(42,1,left)
            Mouse.Click(42,1,left)
            Screen.Paint('scrolled up by 2')
            Mouse.Scroll(10,10,down,40)
            Screen.Paint('scrolled to the end')
            // move the splitter to the left
            Mouse.Drag(43,12,30,12)
            Screen.Paint('splitter moved')
        ");
    }
}
