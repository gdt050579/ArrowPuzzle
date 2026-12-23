use appcui::prelude::*;
pub struct HitMatrix {
    data: Vec<u32>,
    sz: Size,
}
impl HitMatrix {
    const EMPTY: u32 = u32::MAX;
    pub fn new() -> Self {
        Self {
            data: Vec::new(),
            sz: Size::ZERO,
        }
    }
    pub fn reset(&mut self, sz: Size) {
        self.data.clear();
        self.data.resize(sz.width as usize * sz.height as usize, Self::EMPTY);
        self.sz = sz;
        
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as u32) < self.sz.width && (y as u32) < self.sz.height
    }
    pub fn get(&self, x: u32, y: u32) -> Option<usize> {
        if x >= self.sz.width || y >= self.sz.height {
            return None;
        }
        let idx = y as usize * self.sz.width as usize + x as usize;
        if self.data[idx] == Self::EMPTY {
            return None;
        }
        Some(self.data[idx] as usize)
    }
    pub fn set(&mut self, x: u32, y: u32, value: u32) {
        if x >= self.sz.width || y >= self.sz.height {
            return;
        }
        let idx = y as usize * self.sz.width as usize + x as usize;
        self.data[idx] = value;
    }
    pub fn clear_cell(&mut self, x: u32, y: u32) {
        if x >= self.sz.width || y >= self.sz.height {
            return;
        }
        let idx = y as usize * self.sz.width as usize + x as usize;
        self.data[idx] = Self::EMPTY;
    }
    pub fn is_empty(&self, x: u32, y: u32) -> bool {
        if x >= self.sz.width || y >= self.sz.height {
            return true;
        }
        let idx = y as usize * self.sz.width as usize + x as usize;
        self.data[idx] == Self::EMPTY
    }
}
