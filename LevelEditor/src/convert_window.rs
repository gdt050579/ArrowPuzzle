//! Shows a level as base64 text that can be copied to the clipboard.

use crate::base64;
use crate::level::ExportLevel;
use appcui::prelude::*;

#[ModalWindow(events = ButtonEvents)]
pub struct ConvertWindow {
    info: Handle<Label>,
    text: Handle<TextField>,
    copy: Handle<Button>,
    close: Handle<Button>,
}

impl ConvertWindow {
    pub fn new(level: &ExportLevel) -> Self {
        let data = level.as_blt_data();
        let mut win = Self {
            base: ModalWindow::new("Convert", layout!("a:c,w:60,h:12"), window::Flags::None),
            info: Handle::None,
            text: Handle::None,
            copy: Handle::None,
            close: Handle::None,
        };
        let moves = match level.solve_moves {
            0 => "can NOT be solved (solve moves: 0)".to_string(),
            n => format!("solve moves: {n}"),
        };
        win.info = win.add(Label::new(&format!("{} bytes, {moves}", data.len()), layout!("l:1,t:1,r:1,h:1")));
        win.text = win.add(TextField::new(
            &base64::encode(&data),
            layout!("l:1,t:2,r:1,h:5"),
            textfield::Flags::Readonly,
        ));
        win.close = win.add(button!("'C&lose',x:31,y:8,w:13"));
        // Added last, so it has the focus: Enter copies the text.
        win.copy = win.add(button!("'&Copy',x:14,y:8,w:13"));
        win
    }
}

impl ButtonEvents for ConvertWindow {
    fn on_pressed(&mut self, handle: Handle<Button>) -> EventProcessStatus {
        if handle == self.copy {
            let text = self.control(self.text).map(|t| t.text().to_string()).unwrap_or_default();
            Clipboard::set_text(&text);
            let h = self.info;
            if let Some(info) = self.control_mut(h) {
                info.set_caption("Copied to the clipboard.");
            }
        } else if handle == self.close {
            self.exit();
        }
        EventProcessStatus::Processed
    }
}
