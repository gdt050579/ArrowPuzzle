//! Shows a level as base64 text that can be copied to the clipboard.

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
            &base64(&data),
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

/// Standard base64, with padding.
fn base64(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let byte = |i: usize| chunk.get(i).copied().unwrap_or(0) as u32;
        let group = byte(0) << 16 | byte(1) << 8 | byte(2);
        for i in 0..4 {
            if i <= chunk.len() {
                text.push(ALPHABET[(group >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                text.push('=');
            }
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::base64;

    /// Test vectors from RFC 4648, plus the last two symbols of the alphabet.
    #[test]
    fn base64_vectors() {
        let vectors = [
            ("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy"),
        ];
        for (input, expected) in vectors {
            assert_eq!(base64(input.as_bytes()), expected);
        }
        assert_eq!(base64(&[0xFB, 0xFF]), "+/8=");
    }
}
