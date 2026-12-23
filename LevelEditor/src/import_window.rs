//! Reads a level from a base64 text (the one shown by the Convert window).

use crate::level::Level;
use appcui::prelude::*;
use level_data::ExportLevel;

#[ModalWindow(events = ButtonEvents + TextFieldEvents, response = Level)]
pub struct ImportWindow {
    text: Handle<TextField>,
    import: Handle<Button>,
    cancel: Handle<Button>,
}

impl ImportWindow {
    pub fn new() -> Self {
        let mut win = Self {
            base: ModalWindow::new("Import", layout!("a:c,w:60,h:12"), window::Flags::None),
            text: Handle::None,
            import: Handle::None,
            cancel: Handle::None,
        };
        win.add(label!("'Paste the base64 text of a level:',l:1,t:1,r:1,h:1"));
        win.import = win.add(button!("'&Import',x:14,y:8,w:13"));
        win.cancel = win.add(button!("'&Cancel',x:31,y:8,w:13"));
        // Added last, so it has the focus: paste, then press Enter.
        win.text = win.add(textfield!("'',l:1,t:2,r:1,h:5,flags: ProcessEnter"));
        win
    }

    /// Closes the window if the text is a valid level; otherwise says what is wrong with it.
    fn import(&mut self) {
        let text = self.control(self.text).map(|t| t.text().to_string()).unwrap_or_default();
        if text.trim().is_empty() {
            dialogs::alert("Import", "Paste a base64 text first.");
            return self.focus_text();
        }
        match ExportLevel::from_base64(&text).and_then(|data| Level::import(&data)) {
            Ok(level) => self.exit_with(level),
            Err(error) => {
                dialogs::error("Import", &format!("This text is not a valid level.\n{error}"));
                self.focus_text();
            }
        }
    }

    /// Ready to paste again: a text field selects its text when it receives the focus.
    fn focus_text(&mut self) {
        let h = self.text;
        if let Some(text) = self.control_mut(h) {
            text.request_focus();
        }
    }
}

impl ButtonEvents for ImportWindow {
    fn on_pressed(&mut self, handle: Handle<Button>) -> EventProcessStatus {
        if handle == self.import {
            self.import();
        } else if handle == self.cancel {
            self.exit();
        }
        EventProcessStatus::Processed
    }
}

impl TextFieldEvents for ImportWindow {
    fn on_validate(&mut self, _: Handle<TextField>, _: &str) -> EventProcessStatus {
        self.import();
        EventProcessStatus::Processed
    }
}
