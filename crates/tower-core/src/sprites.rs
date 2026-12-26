use std::io::Cursor;

const PNG_CUBE: &[u8] = include_bytes!("../assets/photo/cube.png");
const PNG_GRASS: &[u8] = include_bytes!("../assets/photo/tile_grass.png");
const PNG_HIGH: &[u8] = include_bytes!("../assets/photo/tile_high.png");
const PNG_PATH: &[u8] = include_bytes!("../assets/photo/tile_path.png");
const PNG_BALLISTA: &[u8] = include_bytes!("../assets/photo/tower_ballista.png");

pub struct Sprite {
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<u8>,
}

impl Sprite {
    fn from_png(bytes: &[u8]) -> Self {
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info().expect("valid embedded png");
        let mut buf = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).expect("decode png frame");
        let raw = &buf[..info.buffer_size()];
        let w = info.width as usize;
        let h = info.height as usize;
        let rgba = match info.color_type {
            png::ColorType::Rgba => raw.to_vec(),
            png::ColorType::Rgb => {
                let mut out = Vec::with_capacity(w * h * 4);
                for c in raw.chunks_exact(3) {
                    out.extend_from_slice(&[c[0], c[1], c[2], 255]);
                }
                out
            }
            _ => vec![255; w * h * 4],
        };
        Self { w, h, rgba }
    }
}

pub struct SpriteAtlas {
    pub cube: Sprite,
    pub tile_grass: Sprite,
    pub tile_high: Sprite,
    pub tile_path: Sprite,
    pub tower_ballista: Sprite,
}

impl Default for SpriteAtlas {
    fn default() -> Self {
        Self::load()
    }
}

impl SpriteAtlas {
    pub fn load() -> Self {
        Self {
            cube: Sprite::from_png(PNG_CUBE),
            tile_grass: Sprite::from_png(PNG_GRASS),
            tile_high: Sprite::from_png(PNG_HIGH),
            tile_path: Sprite::from_png(PNG_PATH),
            tower_ballista: Sprite::from_png(PNG_BALLISTA),
        }
    }
}
