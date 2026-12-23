//! The format of a level, shared by the game and by the level editor.

mod base64;

use std::collections::HashMap;

/// Every field can be read directly; use the methods to convert it to binary or base64 and back.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportLevel {
    /// Width and height.
    pub size: (u32, u32),
    /// `(x, y, directions)`: the tail cell (0-based, y grows downwards), then one letter
    /// (`l`/`r`/`u`/`d`) per step to the head. The last letter is also where the head points.
    pub arrows: Vec<(u32, u32, String)>,
    /// Moves needed to solve the level: one per arrow, or 0 if it cannot be solved.
    pub solve_moves: u16,
}

impl ExportLevel {
    /// The level in the smallest binary form:
    ///
    /// ```text
    /// magic        2 bytes  "AR"
    /// width        1 byte
    /// height       1 byte
    /// solve_moves  2 bytes  little endian
    /// cells        bits, from the highest bit of each byte to the lowest
    /// ```
    ///
    /// The cells are visited row by row, skipping those covered by an arrow that was already
    /// written. For each one:
    /// * `0`: no arrow starts here (it is empty, or part of an arrow that starts later)
    /// * `1`: an arrow starts here. Its first direction follows (2 bits: 0 = up, 1 = right,
    ///   2 = down, 3 = left), then 2 bits for each next step: 0 = straight, 1 = turn right,
    ///   3 = turn left, 2 = the arrow ends (an arrow can never go back, so 2 is free).
    ///
    /// The data ends after the last cell; the unused bits of the last byte are 0.
    pub fn as_blt_data(&self) -> Vec<u8> {
        const END: u8 = 2;
        let (width, height) = self.size;
        let byte = |value: u32| u8::try_from(value).expect("a level can have at most 255 x 255 cells");

        let starts: HashMap<(u32, u32), &str> = 
            self.arrows.iter().map(|(x, y, dirs)| ((*x, *y), dirs.as_str())).collect();
        let mut covered = vec![false; (width * height) as usize];
        let mut bits: Vec<bool> = Vec::new();
        for y in 0..height {
            for x in 0..width {
                if covered[(y * width + x) as usize] {
                    continue;
                }
                let Some(directions) = starts.get(&(x, y)) else {
                    bits.push(false);
                    continue;
                };
                bits.push(true);
                let mut push2 = |value: u8| bits.extend([value & 2 != 0, value & 1 != 0]);
                let (mut cx, mut cy) = (x, y);
                // relative to "up", the first turn is the direction itself
                let mut previous = 0;
                for letter in directions.chars() {
                    let direction = match letter {
                        'u' => 0,
                        'r' => 1,
                        'd' => 2,
                        'l' => 3,
                        other => panic!("unknown direction: {other}"),
                    };
                    push2((direction + 4 - previous) % 4);
                    previous = direction;
                    match direction {
                        0 => cy -= 1,
                        1 => cx += 1,
                        2 => cy += 1,
                        _ => cx -= 1,
                    }
                    covered[(cy * width + cx) as usize] = true;
                }
                push2(END);
            }
        }

        let mut data = vec![b'A', b'R', byte(width), byte(height)];
        data.extend(self.solve_moves.to_le_bytes());
        data.extend(bits.chunks(8).map(|chunk| {
            chunk.iter().enumerate().fold(0u8, |acc, (i, &bit)| acc | (bit as u8) << (7 - i))
        }));
        data
    }

    /// The bytes from `as_blt_data` as standard base64, with padding.
    pub fn as_base64(&self) -> String {
        base64::encode(&self.as_blt_data())
    }

    /// Reads the text written by `as_base64`. Spaces and line breaks are ignored.
    pub fn from_base64(text: &str) -> Result<Self, String> {
        Self::from_blt_data(&base64::decode(text)?)
    }

    /// Reads the format written by `as_blt_data`.
    ///
    /// The result is always valid: the arrows are inside the level and do not touch the same
    /// cell. They come in the order of their first cell, row by row. `solve_moves` is not checked.
    pub fn from_blt_data(data: &[u8]) -> Result<Self, String> {
        let (header, body) = data.split_at_checked(6).ok_or("The data is too short.")?;
        if &header[..2] != b"AR" {
            return Err("The data does not start with the 'AR' mark.".to_string());
        }
        let (width, height) = (header[2] as u32, header[3] as u32);
        if width == 0 || height == 0 {
            return Err(format!("The size is {width} x {height}."));
        }

        let mut position = 0;
        let mut read = |count: usize| {
            let mut value = 0;
            for _ in 0..count {
                let byte = *body.get(position / 8).ok_or("The data ends too early.")?;
                value = value << 1 | (byte >> (7 - position % 8) & 1) as usize;
                position += 1;
            }
            Ok::<usize, String>(value)
        };
        let mut arrows = Vec::new();
        let mut covered = vec![false; (width * height) as usize];
        for (start_x, start_y) in (0..height).flat_map(|y| (0..width).map(move |x| (x, y))) {
            let start = (start_y * width + start_x) as usize;
            if covered[start] || read(1)? == 0 {
                continue;
            }
            covered[start] = true;
            let (mut x, mut y) = (start_x, start_y);
            let mut directions = String::new();
            let mut direction = read(2)?;
            loop {
                // going left or up from 0 gives a huge number, which is also outside
                (x, y) = match direction {
                    0 => (x, y.wrapping_sub(1)),
                    1 => (x + 1, y),
                    2 => (x, y + 1),
                    _ => (x.wrapping_sub(1), y),
                };
                if x >= width || y >= height {
                    return Err(format!("The arrow from {start_x},{start_y} leaves the level."));
                }
                if std::mem::replace(&mut covered[(y * width + x) as usize], true) {
                    return Err(format!("The arrow from {start_x},{start_y} crosses an arrow."));
                }
                directions.push(['u', 'r', 'd', 'l'][direction]);
                match read(2)? {
                    2 => break,
                    turn => direction = (direction + turn) % 4,
                }
            }
            arrows.push((start_x, start_y, directions));
        }
        if body.len() != position.div_ceil(8) {
            return Err("There is extra data after the level.".to_string());
        }
        Ok(Self {
            size: (width, height),
            arrows,
            solve_moves: u16::from_le_bytes([header[4], header[5]]),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(size: (u32, u32), solve_moves: u16, arrows: &[(u32, u32, &str)]) -> ExportLevel {
        let arrows = arrows.iter().map(|&(x, y, d)| (x, y, d.to_string())).collect();
        ExportLevel { size, arrows, solve_moves }
    }

    /// This text must never change: levels that are already saved use the same format.
    #[test]
    fn known_level() {
        let l = level((5, 5), 7, &[
            (1, 0, "dd"), (2, 0, "rr"), (0, 2, "uu"), (2, 2, "urr"),
            (3, 2, "r"), (0, 4, "urrrdru"), (2, 4, "l"),
        ]);
        let data = [
            0x41, 0x52, 0x05, 0x05, 0x07, 0x00, 0x62, 0xA4, 0x10, 0xA2, 0x56, 0x04, 0x41, 0xF9, 0xE0,
        ];
        assert_eq!(l.as_blt_data(), data);
        assert_eq!(l.as_base64(), "QVIFBQcAYqQQolYEQfng");
        assert_eq!(ExportLevel::from_blt_data(&data).unwrap(), l);
        assert_eq!(ExportLevel::from_base64(" QVIFBQcAYqQQ\r\nolYEQfng\n").unwrap(), l);
    }

    #[test]
    fn the_order_of_the_arrows_does_not_matter() {
        let a = level((4, 4), 2, &[(0, 0, "r"), (3, 3, "ul")]);
        let b = level((4, 4), 2, &[(3, 3, "ul"), (0, 0, "r")]);
        assert_eq!(a.as_blt_data(), b.as_blt_data());
    }

    #[test]
    fn random_levels_can_be_read_back() {
        let mut random = 12345u32;
        let mut below = |n: u32| {
            random = random.wrapping_mul(1664525).wrapping_add(1013904223);
            (random >> 8) % n
        };
        for i in 0..500 {
            // random walks, from an empty level to an almost full one
            let (w, h) = (1 + below(20), 1 + below(20));
            let mut used = vec![false; (w * h) as usize];
            let mut arrows = Vec::new();
            for _ in 0..below(200) {
                let start = (below(w), below(h));
                if used[(start.1 * w + start.0) as usize] {
                    continue;
                }
                let (mut x, mut y) = start;
                let mut directions = String::new();
                for _ in 0..1 + below(30) {
                    let d = below(4) as usize;
                    let (nx, ny) = [
                        (x, y.wrapping_sub(1)), (x + 1, y), (x, y + 1), (x.wrapping_sub(1), y),
                    ][d];
                    if nx < w && ny < h && !used[(ny * w + nx) as usize] && (nx, ny) != start {
                        (x, y) = (nx, ny);
                        used[(y * w + x) as usize] = true;
                        directions.push(['u', 'r', 'd', 'l'][d]);
                    }
                }
                if !directions.is_empty() {
                    used[(start.1 * w + start.0) as usize] = true;
                    arrows.push((start.0, start.1, directions));
                }
            }
            arrows.sort_by_key(|a| (a.1, a.0));
            let l = ExportLevel { size: (w, h), arrows, solve_moves: below(65536) as u16 };
            assert_eq!(ExportLevel::from_base64(&l.as_base64()).unwrap(), l, "level {i}");
        }
    }

    #[test]
    fn largest_level_with_one_long_arrow() {
        let row = |letter: &str| letter.repeat(254);
        let rows: Vec<String> = (0..255).map(|y| row(if y % 2 == 0 { "r" } else { "l" })).collect();
        let l = level((255, 255), 1, &[(0, 0, &rows.join("d"))]);
        assert_eq!(ExportLevel::from_blt_data(&l.as_blt_data()).unwrap(), l);
    }

    #[test]
    fn invalid_data_is_rejected() {
        let error = |data: &[u8]| ExportLevel::from_blt_data(data).unwrap_err();
        let good = level((5, 5), 2, &[(0, 0, "rrd"), (4, 4, "ul")]).as_blt_data();
        assert!(ExportLevel::from_blt_data(&good).is_ok());
        for length in 0..good.len() {
            assert!(ExportLevel::from_blt_data(&good[..length]).is_err(), "cut to {length} bytes");
        }
        assert!(error(&[good.as_slice(), &[0]].concat()).contains("extra data"));
        assert!(error(b"XR\x05\x05\0\0\0\0\0\0").contains("'AR'"));
        assert!(error(b"AR\x05\x00\0\0").contains("5 x 0"));
        // start, up
        assert!(error(&[b'A', b'R', 5, 5, 0, 0, 0b1000_0000]).contains("leaves the level"));
        // start, right, then turn right three times: back to the first cell
        assert!(error(&[b'A', b'R', 5, 5, 0, 0, 0b1010_1010, 0b1000_0000]).contains("crosses"));
        // whatever the data is, there is an answer and not a panic
        let mut random = 99u32;
        for _ in 0..20_000 {
            let mut data = b"AR\x05\x05\0\0".to_vec();
            for _ in 0..12 {
                random = random.wrapping_mul(1664525).wrapping_add(1013904223);
                data.push((random >> 16) as u8);
            }
            let _ = ExportLevel::from_blt_data(&data);
        }
    }
}
