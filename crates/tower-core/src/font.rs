use std::collections::HashMap;
use fontdue::{Font, FontSettings, Metrics};

const FONT_REGULAR: &[u8] = include_bytes!("../assets/fonts/Poppins-Regular.ttf");
const FONT_BOLD: &[u8] = include_bytes!("../assets/fonts/Poppins-Bold.ttf");

pub struct TextRenderer {
    regular: Option<Font>,
    bold: Option<Font>,
    cache: HashMap<(char, u16, bool), (Metrics, Vec<u8>)>,
}

impl Default for TextRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl TextRenderer {
    pub fn new() -> Self {
        let regular = Font::from_bytes(FONT_REGULAR, FontSettings::default()).ok();
        let bold = Font::from_bytes(FONT_BOLD, FontSettings::default()).ok();
        Self {
            regular,
            bold,
            cache: HashMap::with_capacity(512),
        }
    }

    pub fn measure(&mut self, s: &str, px: f32, is_bold: bool) -> f32 {
        let key_px = px.round().max(8.0) as u16;
        let mut w = 0.0;
        for ch in s.chars() {
            let (m, _) = self.rasterize(ch, key_px, is_bold);
            w += m.advance_width;
        }
        w
    }

    pub fn rasterize(&mut self, ch: char, key_px: u16, is_bold: bool) -> (Metrics, &[u8]) {
        let key = (ch, key_px, is_bold);
        if !self.cache.contains_key(&key) {
            let font = if is_bold {
                self.bold.as_ref().or(self.regular.as_ref())
            } else {
                self.regular.as_ref().or(self.bold.as_ref())
            };
            let entry = if let Some(f) = font {
                f.rasterize(ch, key_px as f32)
            } else {
                (Metrics::default(), Vec::new())
            };
            self.cache.insert(key, entry);
        }
        let (m, buf) = self.cache.get(&key).unwrap();
        (*m, buf.as_slice())
    }
}
