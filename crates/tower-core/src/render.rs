use crate::font::TextRenderer;
use crate::meta::MetaNode;
use crate::sim::*;
use crate::types::*;

/// Embedded clean sprite of The Cube (90x88 RGBA, no mouth, no sticker fringe).
const CUBE_SPRITE_BYTES: &[u8] = include_bytes!("../assets/cube.rgba");

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub buf: Vec<u32>,
    pub text: TextRenderer,
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            buf: vec![0; w * h],
            text: TextRenderer::new(),
        }
    }

    pub fn resize(&mut self, w: usize, h: usize) {
        if self.w != w || self.h != h {
            self.w = w;
            self.h = h;
            self.buf.resize(w * h, 0);
        }
    }

    pub fn clear_sky(&mut self, top: u32, mid: u32, bot: u32) {
        for y in 0..self.h {
            let t = y as f32 / (self.h.saturating_sub(1)) as f32;
            let col = if t < 0.58 {
                lerp_color(top, mid, t / 0.58)
            } else {
                lerp_color(mid, bot, (t - 0.58) / 0.42)
            };
            let row = y * self.w;
            self.buf[row..row + self.w].fill(col);
        }
    }

    #[inline]
    pub fn blend_px(&mut self, x: i32, y: i32, col: u32, alpha: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 || alpha <= 0.004 {
            return;
        }
        let idx = y as usize * self.w + x as usize;
        if alpha >= 0.992 {
            self.buf[idx] = col | 0xFF00_0000;
            return;
        }
        let dst = self.buf[idx];
        let a = (alpha * 256.0) as u32;
        let ia = 256 - a;
        let r = (((col >> 16) & 0xFF) * a + ((dst >> 16) & 0xFF) * ia) >> 8;
        let g = (((col >> 8) & 0xFF) * a + ((dst >> 8) & 0xFF) * ia) >> 8;
        let b = ((col & 0xFF) * a + (dst & 0xFF) * ia) >> 8;
        self.buf[idx] = 0xFF00_0000 | (r << 16) | (g << 8) | b;
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, col: u32, alpha: f32) {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.w as i32);
        let y1 = (y + h).min(self.h as i32);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        if alpha >= 0.992 {
            let c = col | 0xFF00_0000;
            for py in y0..y1 {
                let row = py as usize * self.w;
                self.buf[row + x0 as usize..row + x1 as usize].fill(c);
            }
            return;
        }
        for py in y0..y1 {
            for px in x0..x1 {
                self.blend_px(px, py, col, alpha);
            }
        }
    }

    pub fn fill_round_rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, col: u32, alpha: f32) {
        let r = r.min(w / 2).min(h / 2).max(0);
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.w as i32);
        let y1 = (y + h).min(self.h as i32);
        let rf = r as f32;
        for py in y0..y1 {
            let cy = if py < y + r {
                (y + r) as f32 - 0.5
            } else if py >= y + h - r {
                (y + h - r) as f32 - 0.5
            } else {
                py as f32
            };
            let dy = py as f32 - cy;
            for px in x0..x1 {
                let cx = if px < x + r {
                    (x + r) as f32 - 0.5
                } else if px >= x + w - r {
                    (x + w - r) as f32 - 0.5
                } else {
                    px as f32
                };
                let dx = px as f32 - cx;
                let d2 = dx * dx + dy * dy;
                if d2 <= rf * rf {
                    let d = d2.sqrt();
                    let aa = (rf - d).clamp(0.0, 1.0);
                    self.blend_px(px, py, col, alpha * aa.max(0.45));
                }
            }
        }
    }

    pub fn stroke_round_rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, thick: i32, col: u32, alpha: f32) {
        let r = r.min(w / 2).min(h / 2).max(0);
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.w as i32);
        let y1 = (y + h).min(self.h as i32);
        let rf = r as f32;
        let inner = (rf - thick as f32).max(0.0);
        for py in y0..y1 {
            let cy = if py < y + r {
                (y + r) as f32 - 0.5
            } else if py >= y + h - r {
                (y + h - r) as f32 - 0.5
            } else {
                py as f32
            };
            let dy = py as f32 - cy;
            for px in x0..x1 {
                let cx = if px < x + r {
                    (x + r) as f32 - 0.5
                } else if px >= x + w - r {
                    (x + w - r) as f32 - 0.5
                } else {
                    px as f32
                };
                let dx = px as f32 - cx;
                let d = (dx * dx + dy * dy).sqrt();
                let on_straight = (py < y + thick || py >= y + h - thick)
                    || (px < x + thick || px >= x + w - thick);
                let in_corner = (px < x + r || px >= x + w - r) && (py < y + r || py >= y + h - r);
                if (in_corner && d <= rf && d >= inner) || (!in_corner && on_straight) {
                    self.blend_px(px, py, col, alpha);
                }
            }
        }
    }

    pub fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, col: u32, alpha: f32) {
        let x0 = (cx - r - 1.0).floor().max(0.0) as i32;
        let x1 = (cx + r + 1.0).ceil().min((self.w - 1) as f32) as i32;
        let y0 = (cy - r - 1.0).floor().max(0.0) as i32;
        let y1 = (cy + r + 1.0).ceil().min((self.h - 1) as f32) as i32;
        for y in y0..=y1 {
            let dy = y as f32 - cy;
            for x in x0..=x1 {
                let dx = x as f32 - cx;
                let d = (dx * dx + dy * dy).sqrt();
                if d <= r {
                    let aa = (r - d).clamp(0.0, 1.0);
                    self.blend_px(x, y, col, alpha * aa.max(0.5));
                }
            }
        }
    }

    pub fn fill_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, col: u32, alpha: f32) {
        let x0 = (cx - rx - 1.0).floor().max(0.0) as i32;
        let x1 = (cx + rx + 1.0).ceil().min((self.w - 1) as f32) as i32;
        let y0 = (cy - ry - 1.0).floor().max(0.0) as i32;
        let y1 = (cy + ry + 1.0).ceil().min((self.h - 1) as f32) as i32;
        let inv_rx = 1.0 / rx.max(0.01);
        let inv_ry = 1.0 / ry.max(0.01);
        for y in y0..=y1 {
            let dy = (y as f32 - cy) * inv_ry;
            let dy2 = dy * dy;
            for x in x0..=x1 {
                let dx = (x as f32 - cx) * inv_rx;
                if dx * dx + dy2 <= 1.0 {
                    self.blend_px(x, y, col, alpha);
                }
            }
        }
    }

    pub fn stroke_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, col: u32, alpha: f32, thick: i32) {
        let segs = 72;
        let mut prev = (cx + rx, cy);
        for i in 1..=segs {
            let a = (i as f32 / segs as f32) * std::f32::consts::TAU;
            let cur = (cx + a.cos() * rx, cy + a.sin() * ry);
            self.draw_line(prev.0, prev.1, cur.0, cur.1, col, alpha, thick);
            prev = cur;
        }
    }

    pub fn draw_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, col: u32, alpha: f32, thick: i32) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as i32;
        let r = thick.max(1) / 2;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let x = (x0 + dx * t).round() as i32;
            let y = (y0 + dy * t).round() as i32;
            if thick <= 1 {
                self.blend_px(x, y, col, alpha);
            } else {
                for oy in -r..=r {
                    for ox in -r..=r {
                        self.blend_px(x + ox, y + oy, col, alpha);
                    }
                }
            }
        }
    }

    pub fn fill_quad(&mut self, pts: [(f32, f32); 4], col: u32, alpha: f32) {
        self.fill_tri(pts[0], pts[1], pts[2], col, alpha);
        self.fill_tri(pts[0], pts[2], pts[3], col, alpha);
    }

    /// Fast triangle rasterizer with dedicated opaque fast-path for 1080p 60 FPS.
    pub fn fill_tri(&mut self, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), col: u32, alpha: f32) {
        let min_x = p0.0.min(p1.0).min(p2.0).floor().max(0.0) as i32;
        let max_x = p0.0.max(p1.0).max(p2.0).ceil().min((self.w - 1) as f32) as i32;
        let min_y = p0.1.min(p1.1).min(p2.1).floor().max(0.0) as i32;
        let max_y = p0.1.max(p1.1).max(p2.1).ceil().min((self.h - 1) as f32) as i32;
        if min_x > max_x || min_y > max_y {
            return;
        }
        let area = edge(p0, p1, p2);
        if area.abs() < 0.01 {
            return;
        }
        let opaque = alpha >= 0.992;
        let c = col | 0xFF00_0000;
        let pos_area = area > 0.0;

        for y in min_y..=max_y {
            let py = y as f32 + 0.5;
            let row = y as usize * self.w;
            for x in min_x..=max_x {
                let px = x as f32 + 0.5;
                let w0 = edge(p1, p2, (px, py));
                let w1 = edge(p2, p0, (px, py));
                let w2 = edge(p0, p1, (px, py));
                let inside = if pos_area {
                    w0 >= -0.05 && w1 >= -0.05 && w2 >= -0.05
                } else {
                    w0 <= 0.05 && w1 <= 0.05 && w2 <= 0.05
                };
                if inside {
                    if opaque {
                        self.buf[row + x as usize] = c;
                    } else {
                        self.blend_px(x, y, col, alpha);
                    }
                }
            }
        }
    }

    pub fn draw_rgba_sprite(&mut self, data: &[u8], cx: f32, bottom_y: f32, target_w: f32, target_h: f32, tint: Option<(u32, f32)>) {
        if data.len() < 8 {
            return;
        }
        let sw = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
        let sh = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
        let pixels = &data[8..];
        if pixels.len() < sw * sh * 4 || sw == 0 || sh == 0 {
            return;
        }
        let x0 = (cx - target_w * 0.5).floor() as i32;
        let y0 = (bottom_y - target_h).floor() as i32;
        let x1 = (cx + target_w * 0.5).ceil() as i32;
        let y1 = bottom_y.ceil() as i32;
        for py in y0.max(0)..y1.min(self.h as i32) {
            let v = ((py as f32 + 0.5 - (bottom_y - target_h)) / target_h).clamp(0.0, 1.0);
            let sy = v * (sh - 1) as f32;
            let sy0 = sy.floor() as usize;
            let sy1 = (sy0 + 1).min(sh - 1);
            let fy = sy - sy0 as f32;
            for px in x0.max(0)..x1.min(self.w as i32) {
                let u = ((px as f32 + 0.5 - (cx - target_w * 0.5)) / target_w).clamp(0.0, 1.0);
                let sx = u * (sw - 1) as f32;
                let sx0 = sx.floor() as usize;
                let sx1 = (sx0 + 1).min(sw - 1);
                let fx = sx - sx0 as f32;
                let sample = |ix: usize, iy: usize| -> [f32; 4] {
                    let o = (iy * sw + ix) * 4;
                    [pixels[o] as f32, pixels[o + 1] as f32, pixels[o + 2] as f32, pixels[o + 3] as f32 / 255.0]
                };
                let p00 = sample(sx0, sy0);
                let p10 = sample(sx1, sy0);
                let p01 = sample(sx0, sy1);
                let p11 = sample(sx1, sy1);
                let lerp4 = |a: [f32; 4], b: [f32; 4], t: f32| -> [f32; 4] {
                    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t]
                };
                let c = lerp4(lerp4(p00, p10, fx), lerp4(p01, p11, fx), fy);
                if c[3] < 0.04 {
                    continue;
                }
                let mut col = 0xFF00_0000 | ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | (c[2] as u32);
                if let Some((tc, ta)) = tint {
                    col = lerp_color(col, tc, ta);
                }
                self.blend_px(px, py, col, c[3]);
            }
        }
    }

    pub fn draw_text(&mut self, s: &str, x: f32, baseline_y: f32, px: f32, is_bold: bool, col: u32, shadow: bool) {
        if shadow {
            self.draw_text_raw(s, x + 1.5, baseline_y + 2.0, px, is_bold, 0xFF0F_172A, 0.32);
        }
        self.draw_text_raw(s, x, baseline_y, px, is_bold, col, 1.0);
    }

    pub fn draw_text_centered(&mut self, s: &str, cx: f32, baseline_y: f32, px: f32, is_bold: bool, col: u32, shadow: bool) {
        let w = self.text.measure(s, px, is_bold);
        self.draw_text(s, cx - w * 0.5, baseline_y, px, is_bold, col, shadow);
    }

    fn draw_text_raw(&mut self, s: &str, start_x: f32, baseline_y: f32, px: f32, is_bold: bool, col: u32, alpha: f32) {
        let key_px = px.round().max(8.0) as u16;
        let mut cursor_x = start_x;
        let w_max = self.w as i32;
        let h_max = self.h as i32;
        let sr = (col >> 16) & 0xFF;
        let sg = (col >> 8) & 0xFF;
        let sb = col & 0xFF;

        for ch in s.chars() {
            let (m, bitmap) = self.text.rasterize(ch, key_px, is_bold);
            let gx0 = (cursor_x + m.xmin as f32).round() as i32;
            let gy0 = (baseline_y - m.ymin as f32 - m.height as f32).round() as i32;
            for row in 0..m.height {
                let py = gy0 + row as i32;
                if py < 0 || py >= h_max {
                    continue;
                }
                let row_off = py as usize * self.w;
                for col_i in 0..m.width {
                    let px_x = gx0 + col_i as i32;
                    if px_x < 0 || px_x >= w_max {
                        continue;
                    }
                    let cov = bitmap[row * m.width + col_i] as u32;
                    if cov < 5 {
                        continue;
                    }
                    let a = ((cov as f32 * alpha) as u32).min(255);
                    let ia = 256 - a;
                    let idx = row_off + px_x as usize;
                    let dst = self.buf[idx];
                    let r = (sr * a + ((dst >> 16) & 0xFF) * ia) >> 8;
                    let g = (sg * a + ((dst >> 8) & 0xFF) * ia) >> 8;
                    let b = (sb * a + (dst & 0xFF) * ia) >> 8;
                    self.buf[idx] = 0xFF00_0000 | (r << 16) | (g << 8) | b;
                }
            }
            cursor_x += m.advance_width;
        }
    }
}

#[inline]
fn rgb(c: u32) -> (u8, u8, u8) {
    (((c >> 16) & 0xFF) as u8, ((c >> 8) & 0xFF) as u8, (c & 0xFF) as u8)
}

#[inline]
fn edge(a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
    (c.0 - a.0) * (b.1 - a.1) - (c.1 - a.1) * (b.0 - a.0)
}

fn lerp_color(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let (ar, ag, ab) = rgb(a);
    let (br, bg, bb) = rgb(b);
    let r = (ar as f32 + (br as f32 - ar as f32) * t) as u32;
    let g = (ag as f32 + (bg as f32 - ag as f32) * t) as u32;
    let bl = (ab as f32 + (bb as f32 - ab as f32) * t) as u32;
    0xFF00_0000 | (r << 16) | (g << 8) | bl
}

fn biome_sky(biome: Biome) -> (u32, u32, u32) {
    match biome {
        Biome::SunnyMeadow => (0xFF5F_ACE5, 0xFFB0_D9F4, 0xFFE6_F3FA),
        Biome::FrostRidge => (0xFF47_73A3, 0xFF94_BDD9, 0xFFD9_ECF6),
        Biome::AmberCanyon => (0xFFD9_7257, 0xFFEF_C686, 0xFFFA_EAD0),
        Biome::GothicEclipse => (0xFF1F_1633, 0xFF42_2761, 0xFF6F_4387),
    }
}

fn draw_cloud(canvas: &mut Canvas, cx: f32, cy: f32, scale: f32, alpha: f32) {
    canvas.fill_ellipse(cx, cy + 6.0 * scale, 42.0 * scale, 9.0 * scale, 0xFFD0_E6F5, alpha * 0.85);
    canvas.fill_ellipse(cx, cy, 44.0 * scale, 14.0 * scale, 0xFFFF_FFFF, alpha * 0.94);
    canvas.fill_ellipse(cx - 19.0 * scale, cy - 8.0 * scale, 22.0 * scale, 14.0 * scale, 0xFFFF_FFFF, alpha * 0.96);
    canvas.fill_ellipse(cx + 13.0 * scale, cy - 11.0 * scale, 26.0 * scale, 16.0 * scale, 0xFFFF_FFFF, alpha * 0.96);
}

pub fn render_game(game: &Game, canvas: &mut Canvas) {
    let biome = game.biome();
    let (st, sm, sb) = biome_sky(biome);
    canvas.clear_sky(st, sm, sb);

    let cloud_alpha = if biome == Biome::GothicEclipse { 0.35 } else { 1.0 };
    for (bx, by, sc, spd) in [
        (210.0, 168.0, 2.1, 10.0),
        (840.0, 124.0, 1.7, 7.5),
        (1470.0, 198.0, 2.3, 11.0),
        (510.0, 300.0, 1.45, 6.5),
        (1710.0, 340.0, 1.8, 9.0),
    ] {
        let x = ((bx + game.time * spd) % (canvas.w as f32 + 380.0)) - 190.0;
        draw_cloud(canvas, x, by, sc, cloud_alpha);
    }

    let sx = if game.shake > 0.1 { (game.time * 75.0).sin() * game.shake * 0.7 } else { 0.0 };
    let sy = if game.shake > 0.1 { (game.time * 92.0).cos() * game.shake * 0.6 } else { 0.0 };

    let mut tile_list: Vec<(GridPos, &Tile)> = game.tiles.iter().map(|(p, t)| (*p, t)).collect();
    tile_list.sort_by(|a, b| (a.0.x + a.0.y).cmp(&(b.0.x + b.0.y)).then(a.0.y.cmp(&b.0.y)));

    let preview_ring = if let Some(id) = game.selected_tower {
        game.towers.iter().find(|t| t.id == id).map(|t| (t.pos, t.height, game.tower_range_for(t), 0xFFFF_FFFF))
    } else if let (Some(kind), Some(pos)) = (game.selected_build, game.hover_tile) {
        game.tiles.get(&pos).map(|tile| {
            let valid = (tile.kind == TileKind::Grass || tile.kind == TileKind::Pine)
                && !game.towers.iter().any(|t| t.pos == pos);
            (pos, tile.height, game.tower_range(kind, tile.height, 1), if valid { 0xFFFF_FFFF } else { 0xFFEF_4444 })
        })
    } else {
        None
    };

    for (pos, tile) in &tile_list {
        draw_tile(canvas, game, *pos, tile, biome, sx, sy);
    }

    // Subtle directional route chevrons on lanes so enemy flow is immediately readable
    for lane in &game.lanes {
        for i in (0..lane.path.len().saturating_sub(2)).step_by(2) {
            let p0 = lane.path[i];
            let p1 = lane.path[i + 1];
            let z0 = game.tiles.get(&p0).map(|t| t.height as f32).unwrap_or(0.0);
            let z1 = game.tiles.get(&p1).map(|t| t.height as f32).unwrap_or(0.0);
            let (x0, y0) = game.world_to_screen(p0.x as f32, p0.y as f32, z0);
            let (x1, y1) = game.world_to_screen(p1.x as f32, p1.y as f32, z1);
            let mx = (x0 + x1) * 0.5 + sx;
            let my = (y0 + y1) * 0.5 + sy;
            let dx = x1 - x0;
            let dy = y1 - y0;
            let len = dx.hypot(dy).max(1.0);
            let ux = dx / len;
            let uy = dy / len;
            let tip = (mx + ux * 10.0 * game.zoom, my + uy * 10.0 * game.zoom);
            let back_l = (mx - ux * 6.0 * game.zoom - uy * 7.0 * game.zoom, my - uy * 6.0 * game.zoom + ux * 7.0 * game.zoom);
            let back_r = (mx - ux * 6.0 * game.zoom + uy * 7.0 * game.zoom, my - uy * 6.0 * game.zoom - ux * 7.0 * game.zoom);
            canvas.draw_line(back_l.0, back_l.1, tip.0, tip.1, 0xFF9C_6644, 0.52, 3);
            canvas.draw_line(back_r.0, back_r.1, tip.0, tip.1, 0xFF9C_6644, 0.52, 3);
        }
    }

    if let Some((rp, rh, range, col)) = preview_ring {
        let (cx, cy) = game.world_to_screen(rp.x as f32, rp.y as f32, rh as f32);
        canvas.stroke_ellipse(cx + sx, cy + sy, range * TILE_W * 0.707 * game.zoom, range * TILE_H * 0.707 * game.zoom, col, 0.50, 3);
    }

    enum DrawItem<'a> {
        Tower(&'a Tower),
        Enemy(&'a Enemy),
        Cube,
    }
    let mut items: Vec<(f32, DrawItem<'_>)> = Vec::with_capacity(game.towers.len() + game.enemies.len() + 1);
    for t in &game.towers {
        items.push(((t.pos.x + t.pos.y) as f32 + 0.05, DrawItem::Tower(t)));
    }
    for e in &game.enemies {
        items.push((e.x + e.y + 0.12, DrawItem::Enemy(e)));
    }
    items.push((0.08, DrawItem::Cube));
    items.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    for (_, item) in items {
        match item {
            DrawItem::Tower(t) => draw_tower(canvas, game, t, sx, sy),
            DrawItem::Enemy(e) => draw_enemy(canvas, game, e, sx, sy),
            DrawItem::Cube => draw_the_cube(canvas, game, sx, sy),
        }
    }

    for t in &game.towers {
        if t.beam_timer > 0.0 {
            if let Some((tx, ty, tz)) = t.beam_target {
                let (x0, y0) = game.world_to_screen(t.pos.x as f32, t.pos.y as f32, t.height as f32 + 1.35);
                let (x1, y1) = game.world_to_screen(tx, ty, tz);
                let a = (t.beam_timer / 0.22).clamp(0.0, 1.0);
                canvas.draw_line(x0 + sx, y0 + sy, x1 + sx, y1 + sy, 0xFFA8_55F7, a * 0.55, 9);
                canvas.draw_line(x0 + sx, y0 + sy, x1 + sx, y1 + sy, 0xFFFF_FFFF, a, 3);
            }
        }
    }

    for s in &game.shockwaves {
        let (cx, cy) = game.world_to_screen(s.x, s.y, s.z);
        let a = (s.life / s.max_life).clamp(0.0, 1.0);
        canvas.stroke_ellipse(cx + sx, cy + sy, s.radius * TILE_W * 0.65 * game.zoom, s.radius * TILE_H * 0.65 * game.zoom, 0xFF38_BDF8, a, 3);
    }

    for p in &game.projectiles {
        let (px, py) = game.world_to_screen(p.x, p.y, p.z);
        let s = game.zoom * 1.5;
        match p.kind {
            ProjKind::IceBolt => {
                canvas.fill_circle(px + sx, py + sy, 5.2 * s, 0xFF0F_172A, 0.9);
                canvas.fill_circle(px + sx, py + sy, 4.0 * s, 0xFF0E_A5E9, 1.0);
                canvas.fill_circle(px + sx, py + sy, 2.0 * s, 0xFFFF_FFFF, 1.0);
            }
            ProjKind::CubeShard => {
                canvas.fill_circle(px + sx, py + sy, 6.2 * s, 0xFF0F_172A, 0.85);
                canvas.fill_circle(px + sx, py + sy, 4.8 * s, 0xFF38_BDF8, 1.0);
                canvas.fill_circle(px + sx, py + sy, 2.4 * s, 0xFFFF_FFFF, 1.0);
            }
            ProjKind::MortarShell => {
                canvas.fill_circle(px + sx, py + sy, 7.5 * s, 0xFF0F_172A, 1.0);
                canvas.fill_circle(px + sx, py + sy, 5.8 * s, 0xFF1E_3A5F, 1.0);
                canvas.fill_circle(px + sx - 2.0, py + sy - 2.0, 2.4 * s, 0xFF7D_D3FC, 1.0);
            }
            ProjKind::ShredDisc => {
                canvas.fill_ellipse(px + sx, py + sy, 8.0 * s, 4.0 * s, 0xFF0F_172A, 0.9);
                canvas.fill_ellipse(px + sx, py + sy, 6.5 * s, 3.0 * s, 0xFFF5_9E0B, 1.0);
                canvas.fill_ellipse(px + sx, py + sy, 2.8 * s, 1.4 * s, 0xFFFF_FBEB, 1.0);
            }
        }
    }

    for p in &game.particles {
        let (px, py) = game.world_to_screen(p.x, p.y, p.z);
        let a = (p.life / p.max_life).clamp(0.0, 1.0);
        canvas.fill_circle(px + sx, py + sy, p.size * 1.5 * a * game.zoom, p.color, a);
    }

    for f in &game.floats {
        let (px, py) = game.world_to_screen(f.x, f.y, f.z);
        canvas.draw_text_centered(&f.text, px + sx, py + sy, 25.0, true, f.color, true);
    }

    if game.cube_quip_timer > 0.0 && matches!(game.phase, Phase::Build | Phase::Wave) {
        let (cx, cy) = game.world_to_screen(0.0, 0.0, 5.8 + game.cube_bob * 0.06);
        let tw = canvas.text.measure(&game.cube_quip, 23.0, true);
        let bw = (tw + 48.0).round() as i32;
        let bh = 50;
        let bx = (cx + sx) as i32 - bw / 2;
        let by = (cy + sy) as i32 - 86;
        canvas.fill_round_rect(bx + 3, by + 5, bw, bh, 22, 0xFF0F_172A, 0.22);
        canvas.fill_round_rect(bx, by, bw, bh, 22, 0xFFFF_FFFF, 0.98);
        canvas.stroke_round_rect(bx, by, bw, bh, 22, 2, 0xFF33_4155, 0.85);
        canvas.draw_text_centered(&game.cube_quip, bx as f32 + bw as f32 * 0.5, by as f32 + 33.0, 23.0, true, 0xFF0F_172A, false);
    }

    if let (Some(kind), Some(pos)) = (game.selected_build, game.hover_tile) {
        if let Some(tile) = game.tiles.get(&pos) {
            let valid = (tile.kind == TileKind::Grass || tile.kind == TileKind::Pine)
                && !game.towers.iter().any(|t| t.pos == pos);
            if valid {
                let (hx, hy) = game.world_to_screen(pos.x as f32, pos.y as f32, tile.height as f32);
                let bonus = (tile.height.max(0) as f32 * game.mods.elev_bonus * 100.0).round() as i32;
                let rng = game.tower_range(kind, tile.height, 1);
                let tip = if tile.height > 0 {
                    format!("Height {}  •  +{}% DMG  •  {:.1} rng", tile.height, bonus, rng)
                } else {
                    format!("Flat  •  Base DMG  •  {:.1} rng", rng)
                };
                let tw = (canvas.text.measure(&tip, 21.0, true) + 38.0).round() as i32;
                let tx = (hx + sx) as i32 - tw / 2;
                let ty = (hy + sy) as i32 - 70;
                let bg = if tile.height >= 2 { 0xFF06_5F46 } else { 0xFF0F_172A };
                canvas.fill_round_rect(tx, ty, tw, 44, 16, bg, 0.92);
                canvas.draw_text_centered(&tip, tx as f32 + tw as f32 * 0.5, ty as f32 + 29.5, 21.0, true, 0xFFFF_FFFF, false);
            }
        }
    }

    match game.phase {
        Phase::Title => draw_title_overlay(canvas, game),
        Phase::TechTree => draw_tech_tree_overlay(canvas, game),
        Phase::DraftCard => {
            draw_hud_pills(canvas, game);
            draw_card_overlay(canvas, game);
        }
        Phase::ExpandPath => {
            draw_hud_pills(canvas, game);
            draw_expand_overlay(canvas, game);
        }
        Phase::ChooseBranch => {
            draw_hud_pills(canvas, game);
            draw_branch_overlay(canvas, game);
        }
        Phase::GameOver => {
            draw_hud_pills(canvas, game);
            draw_end_overlay(canvas, game, false);
        }
        Phase::Victory => {
            draw_hud_pills(canvas, game);
            draw_end_overlay(canvas, game, true);
        }
        Phase::Build | Phase::Wave => {
            draw_hud_pills(canvas, game);
            draw_bottom_dock(canvas, game);
        }
    }
}

fn draw_tile(canvas: &mut Canvas, game: &Game, pos: GridPos, tile: &Tile, biome: Biome, sx: f32, sy: f32) {
    let hw = TILE_W * 0.5 * game.zoom;
    let hh = TILE_H * 0.5 * game.zoom;
    let depth = (tile.height + 2) as f32 * ELEV_PX * game.zoom;
    let (cx, cy) = game.world_to_screen(pos.x as f32, pos.y as f32, tile.height as f32);
    let cx = cx + sx;
    let cy = cy + sy;
    let top = (cx, cy - hh);
    let right = (cx + hw, cy);
    let bottom = (cx, cy + hh);
    let left = (cx - hw, cy);

    let (top_col, left_col, right_col, rim_col) = match tile.kind {
        TileKind::Keep => (0xFFE9_F6FA, 0xFF7B_BBD1, 0xFF4F_8FA8, 0xFFFF_FFFF),
        TileKind::Path => (0xFFEC_D7B4, 0xFFB0_8968, 0xFF8C_6A4E, 0xFFF7_EAD4),
        TileKind::Portal => (0xFF7C_3AED, 0xFF4C_1D95, 0xFF2E_1065, 0xFFC4_B5FD),
        _ => match biome {
            Biome::SunnyMeadow => match tile.height {
                0 => (0xFF6B_BF73, 0xFF8D_6E52, 0xFF68_4E37, 0xFF9E_E0A2),
                1 => (0xFF86_D17B, 0xFF73_899E, 0xFF51_667A, 0xFFB5_E8A8),
                // Distinct sunlit golden-meadow plateau cap for Height 2 perches!
                _ => (0xFFB8_E37E, 0xFF64_748B, 0xFF47_5569, 0xFFFE_F08A),
            },
            Biome::FrostRidge => match tile.height {
                0 => (0xFFCA_E9D5, 0xFF64_748B, 0xFF47_5569, 0xFFFF_FFFF),
                1 => (0xFFDD_F0F7, 0xFF5A_6F85, 0xFF3E_5063, 0xFFFF_FFFF),
                _ => (0xFFF0_F9FF, 0xFF47_5569, 0xFF33_4155, 0xFFFE_F08A),
            },
            Biome::AmberCanyon => match tile.height {
                0 => (0xFFE0_B962, 0xFFA4_5D4B, 0xFF7D_4436, 0xFFFA_EDD2),
                1 => (0xFFED_A15E, 0xFF94_4737, 0xFF6D_3024, 0xFFFF_E8D6),
                _ => (0xFFF8_C97B, 0xFF7C_3A2C, 0xFF59_261B, 0xFFFE_F08A),
            },
            Biome::GothicEclipse => match tile.height {
                0 => (0xFF4A_5568, 0xFF2D_3748, 0xFF1A_202C, 0xFF71_8096),
                1 => (0xFF5A_4D7A, 0xFF32_2659, 0xFF1E_1B4B, 0xFF9F_7AEA),
                _ => (0xFF74_5C9E, 0xFF3E_2B6B, 0xFF25_1747, 0xFFFE_F08A),
            },
        },
    };

    let top_col = if tile.variant & 1 == 1 && tile.kind == TileKind::Grass {
        lerp_color(top_col, 0xFFFF_FFFF, 0.05)
    } else {
        top_col
    };

    // Cliff side faces
    canvas.fill_quad([left, bottom, (bottom.0, bottom.1 + depth), (left.0, left.1 + depth)], left_col, 1.0);
    canvas.fill_quad([bottom, right, (right.0, right.1 + depth), (bottom.0, bottom.1 + depth)], right_col, 1.0);

    // Grass overhang turf lip on elevated blocks
    if tile.kind == TileKind::Grass && tile.height >= 1 {
        let cap_h = 8.0 * game.zoom;
        let lip_l = if tile.height >= 2 { 0xFF8C_B85C } else { 0xFF58_A35E };
        let lip_r = if tile.height >= 2 { 0xFF6C_9444 } else { 0xFF42_8249 };
        canvas.fill_quad([left, bottom, (bottom.0, bottom.1 + cap_h), (left.0, left.1 + cap_h)], lip_l, 1.0);
        canvas.fill_quad([bottom, right, (right.0, right.1 + cap_h), (bottom.0, bottom.1 + cap_h)], lip_r, 1.0);
    }

    // Top diamond face
    canvas.fill_quad([top, right, bottom, left], top_col, 1.0);

    // Art Clarity: crisp dark contour seam on all 4 diamond edges + center vertical cliff edge
    canvas.draw_line(top.0, top.1, right.0, right.1, 0xFF0F_172A, 0.24, 2);
    canvas.draw_line(right.0, right.1, bottom.0, bottom.1, 0xFF0F_172A, 0.30, 2);
    canvas.draw_line(bottom.0, bottom.1, left.0, left.1, 0xFF0F_172A, 0.26, 2);
    canvas.draw_line(left.0, left.1, top.0, top.1, 0xFF0F_172A, 0.22, 2);
    canvas.draw_line(bottom.0, bottom.1, bottom.0, bottom.1 + depth, 0xFF0F_172A, 0.28, 2);

    // Sunlit inner bevel on top-left edge
    canvas.draw_line(top.0, top.1 + 1.5, left.0 + 2.0, left.1, rim_col, 0.65, 2);

    // Unmistakable golden inner plateau trim on Height 2 high-ground spots!
    if tile.kind == TileKind::Grass && tile.height >= 2 {
        let inset = 0.80;
        let it = (cx, cy - hh * inset);
        let ir = (cx + hw * inset, cy);
        let ib = (cx, cy + hh * inset);
        let il = (cx - hw * inset, cy);
        canvas.draw_line(it.0, it.1, ir.0, ir.1, 0xFFFE_F08A, 0.72, 2);
        canvas.draw_line(ir.0, ir.1, ib.0, ib.1, 0xFFFE_F08A, 0.55, 2);
        canvas.draw_line(ib.0, ib.1, il.0, il.1, 0xFFFE_F08A, 0.55, 2);
        canvas.draw_line(il.0, il.1, it.0, it.1, 0xFFFE_F08A, 0.72, 2);
    }

    match tile.kind {
        TileKind::Path => {
            // Recessed stone-curb edge + crisp cobbles
            let inset = 0.84;
            let it = (cx, cy - hh * inset);
            let ir = (cx + hw * inset, cy);
            let ib = (cx, cy + hh * inset);
            let il = (cx - hw * inset, cy);
            canvas.draw_line(it.0, it.1, ir.0, ir.1, 0xFF9C_6644, 0.45, 2);
            canvas.draw_line(ir.0, ir.1, ib.0, ib.1, 0xFF9C_6644, 0.45, 2);
            canvas.draw_line(ib.0, ib.1, il.0, il.1, 0xFF9C_6644, 0.45, 2);
            canvas.draw_line(il.0, il.1, it.0, it.1, 0xFF9C_6644, 0.45, 2);
            canvas.fill_ellipse(cx - 10.0 * game.zoom, cy - 3.0 * game.zoom, 10.0 * game.zoom, 5.0 * game.zoom, 0xFFF7_EAD4, 0.65);
            canvas.fill_ellipse(cx + 12.0 * game.zoom, cy + 4.0 * game.zoom, 8.0 * game.zoom, 4.0 * game.zoom, 0xFFD4_B991, 0.55);
        }
        TileKind::Portal => {
            let pulse = (game.time * 4.0).sin() * 0.12 + 0.88;
            canvas.fill_ellipse(cx, cy, hw * 0.68 * pulse, hh * 0.68 * pulse, 0xFFA7_8BFA, 0.94);
            canvas.stroke_ellipse(cx, cy, hw * 0.68 * pulse, hh * 0.68 * pulse, 0xFFFF_FFFF, 0.7, 2);
            canvas.fill_ellipse(cx, cy, hw * 0.40, hh * 0.40, 0xFF1E_1B4B, 0.98);
        }
        TileKind::Crystal => {
            let s = game.zoom * 2.15;
            canvas.fill_ellipse(cx, cy + 1.5 * s, 9.5 * s, 4.8 * s, 0xFF0F_172A, 0.25);
            canvas.fill_tri((cx, cy - 23.0 * s), (cx - 7.5 * s, cy - 1.0 * s), (cx + 7.5 * s, cy - 1.0 * s), 0xFF0F_172A, 0.9);
            canvas.fill_tri((cx, cy - 21.0 * s), (cx - 6.0 * s, cy - 1.5 * s), (cx, cy + 1.5 * s), 0xFF7D_D3FC, 1.0);
            canvas.fill_tri((cx, cy - 21.0 * s), (cx, cy + 1.5 * s), (cx + 6.0 * s, cy - 1.5 * s), 0xFF0E_A5E9, 1.0);
        }
        TileKind::Pine => {
            let s = game.zoom * 2.15;
            canvas.fill_ellipse(cx + 3.0 * s, cy + 2.0 * s, 11.0 * s, 5.5 * s, 0xFF0F_172A, 0.24);
            canvas.fill_rect((cx - 2.8 * s) as i32, (cy - 7.5 * s) as i32, (5.6 * s) as i32, (7.5 * s) as i32, 0xFF5C_3A21, 1.0);
            canvas.fill_tri((cx, cy - 26.0 * s), (cx - 12.0 * s, cy - 6.0 * s), (cx + 12.0 * s, cy - 6.0 * s), 0xFF1B_4332, 1.0);
            canvas.fill_tri((cx, cy - 24.5 * s), (cx - 10.5 * s, cy - 7.0 * s), (cx + 10.5 * s, cy - 7.0 * s), 0xFF2D_6A4F, 1.0);
            canvas.fill_tri((cx, cy - 33.0 * s), (cx - 9.0 * s, cy - 15.5 * s), (cx + 9.0 * s, cy - 15.5 * s), 0xFF40_916C, 1.0);
        }
        TileKind::Keep => {
            canvas.stroke_ellipse(cx, cy, hw * 0.72, hh * 0.72, 0xFF02_84C7, 0.55, 3);
        }
        _ => {}
    }

    if game.hover_tile == Some(pos) && matches!(game.phase, Phase::Build | Phase::Wave) {
        let valid = game.selected_build.is_some()
            && (tile.kind == TileKind::Grass || tile.kind == TileKind::Pine)
            && !game.towers.iter().any(|t| t.pos == pos);
        let hcol = if game.selected_build.is_some() { if valid { 0xFFFF_FFFF } else { 0xFFEF_4444 } } else { 0xFFFF_FFFF };
        canvas.draw_line(top.0, top.1, right.0, right.1, hcol, 0.96, 4);
        canvas.draw_line(right.0, right.1, bottom.0, bottom.1, hcol, 0.96, 4);
        canvas.draw_line(bottom.0, bottom.1, left.0, left.1, hcol, 0.96, 4);
        canvas.draw_line(left.0, left.1, top.0, top.1, hcol, 0.96, 4);
    }
}

fn draw_the_cube(canvas: &mut Canvas, game: &Game, sx: f32, sy: f32) {
    let s = game.zoom * 2.22;
    let bob = game.cube_bob * 3.0 * s;
    let hop = game.cube_hop * 14.0 * s;
    let (cx, cy_ground) = game.world_to_screen(0.0, 0.0, 3.0);
    let cx = cx + sx;
    let cy_ground = cy_ground + sy;
    let sh_scale = (1.0 - game.cube_hop * 0.25).max(0.65);
    canvas.fill_ellipse(cx, cy_ground + 2.5 * s, 21.5 * s * sh_scale, 9.8 * s * sh_scale, 0xFF0F_172A, 0.28);
    let stretch = 1.0 + game.cube_hop * 0.14;
    let squash = 1.0 - game.cube_hop * 0.09;
    let tint = if game.cube_hurt_timer > 0.1 {
        Some((0xFFFF_6B6B, game.cube_hurt_timer * 0.5))
    } else if game.cube_flash > 0.15 {
        Some((0xFFFF_FFFF, game.cube_flash * 0.35))
    } else {
        None
    };
    canvas.draw_rgba_sprite(CUBE_SPRITE_BYTES, cx, cy_ground + 4.0 * s - bob - hop, 54.0 * s * squash, 52.8 * s * stretch, tint);
}

/// Bold, crisp ink-outlined towers with unmistakable silhouettes!
fn draw_tower(canvas: &mut Canvas, game: &Game, t: &Tower, sx: f32, sy: f32) {
    let s = game.zoom * 2.22;
    let (cx, cy) = game.world_to_screen(t.pos.x as f32, t.pos.y as f32, t.height as f32);
    let cx = cx + sx;
    let cy = cy + sy;
    let rec = t.recoil * 3.2 * s;

    if game.selected_tower == Some(t.id) {
        canvas.stroke_ellipse(cx, cy, 23.0 * s, 11.5 * s, 0xFFFA_CC15, 0.98, 4);
    }

    // Grounded contact shadow
    canvas.fill_ellipse(cx, cy + 1.5 * s, 16.0 * s, 8.0 * s, 0xFF0F_172A, 0.28);

    // Crisp ink-outlined stone plinth
    canvas.fill_ellipse(cx, cy - 0.5 * s, 14.2 * s, 7.2 * s, 0xFF0F_172A, 0.95);
    canvas.fill_rect((cx - 12.5 * s) as i32, (cy - 11.5 * s) as i32, (25.0 * s) as i32, (11.0 * s) as i32, 0xFF0F_172A, 0.95);
    canvas.fill_ellipse(cx, cy - 1.5 * s, 12.6 * s, 6.2 * s, 0xFF64_748B, 1.0);
    canvas.fill_rect((cx - 11.0 * s) as i32, (cy - 11.0 * s) as i32, (22.0 * s) as i32, (9.5 * s) as i32, 0xFF94_A3B8, 1.0);
    canvas.fill_ellipse(cx, cy - 11.0 * s, 11.0 * s, 5.5 * s, 0xFFE2_E8F0, 1.0);

    match t.kind {
        TowerKind::Ballista => {
            // Bold teal turret + angled crossbow arms + bright ice bolt
            canvas.fill_round_rect((cx - 8.0 * s) as i32, (cy - 22.0 * s + rec) as i32, (16.0 * s) as i32, (12.0 * s) as i32, 5, 0xFF0F_172A, 0.95);
            canvas.fill_round_rect((cx - 6.5 * s) as i32, (cy - 20.5 * s + rec) as i32, (13.0 * s) as i32, (9.0 * s) as i32, 4, 0xFF02_84C7, 1.0);
            let ca = t.aim_angle.cos();
            let sa = t.aim_angle.sin();
            // Crossbow bow arms perpendicular to aim
            let px = -sa * 10.5 * s;
            let py = ca * 5.2 * s;
            let mid_x = cx + ca * 5.0 * s;
            let mid_y = cy - 17.0 * s + sa * 2.5 * s + rec;
            canvas.draw_line(mid_x - px, mid_y - py, mid_x + px, mid_y + py, 0xFF0F_172A, 1.0, 6);
            canvas.draw_line(mid_x - px, mid_y - py, mid_x + px, mid_y + py, 0xFF38_BDF8, 1.0, 3);
            // Glowing ice bolt barrel
            let bx = cx + ca * 17.5 * s;
            let by = cy - 17.0 * s + sa * 8.8 * s + rec;
            canvas.draw_line(cx, cy - 17.0 * s + rec, bx, by, 0xFF0F_172A, 1.0, 7);
            canvas.draw_line(cx, cy - 17.0 * s + rec, bx, by, 0xFF7D_D3FC, 1.0, 4);
            canvas.fill_circle(bx, by, 3.0 * s, 0xFFFF_FFFF, 1.0);
        }
        TowerKind::Mortar => {
            // Heavy ink-outlined navy dome cannon + bright cyan rim
            canvas.fill_circle(cx, cy - 17.0 * s + rec, 11.2 * s, 0xFF0F_172A, 1.0);
            canvas.fill_circle(cx, cy - 17.0 * s + rec, 9.6 * s, 0xFF1E_3A5F, 1.0);
            canvas.fill_ellipse(cx, cy - 23.0 * s + rec, 8.8 * s, 4.6 * s, 0xFF0F_172A, 1.0);
            canvas.fill_ellipse(cx, cy - 23.0 * s + rec, 7.4 * s, 3.8 * s, 0xFF38_BDF8, 1.0);
            canvas.fill_ellipse(cx, cy - 23.5 * s + rec, 4.5 * s, 2.3 * s, 0xFF0B_1120, 1.0);
        }
        TowerKind::Prism => {
            let bob = (game.time * 4.5 + t.id as f32).sin() * 2.5 * s;
            canvas.stroke_ellipse(cx, cy - 12.0 * s, 9.5 * s, 4.8 * s, 0xFFC0_84FC, 0.8, 2);
            canvas.fill_tri((cx, cy - 37.5 * s + bob), (cx - 9.2 * s, cy - 19.0 * s + bob), (cx + 9.2 * s, cy - 19.0 * s + bob), 0xFF0F_172A, 0.95);
            canvas.fill_tri((cx, cy - 10.0 * s + bob), (cx - 9.2 * s, cy - 19.0 * s + bob), (cx + 9.2 * s, cy - 19.0 * s + bob), 0xFF0F_172A, 0.95);
            canvas.fill_tri((cx, cy - 35.0 * s + bob), (cx - 7.5 * s, cy - 19.0 * s + bob), (cx, cy - 12.0 * s + bob), 0xFFD8_B4FE, 1.0);
            canvas.fill_tri((cx, cy - 35.0 * s + bob), (cx, cy - 12.0 * s + bob), (cx + 7.5 * s, cy - 19.0 * s + bob), 0xFF7E_22CE, 1.0);
        }
        TowerKind::Shredder => {
            canvas.fill_round_rect((cx - 9.0 * s) as i32, (cy - 19.0 * s) as i32, (18.0 * s) as i32, (9.0 * s) as i32, 4, 0xFF0F_172A, 1.0);
            canvas.fill_round_rect((cx - 7.5 * s) as i32, (cy - 17.8 * s) as i32, (15.0 * s) as i32, (6.5 * s) as i32, 3, 0xFF33_4155, 1.0);
            canvas.fill_ellipse(cx, cy - 19.5 * s + rec, 13.5 * s, 6.4 * s, 0xFF0F_172A, 1.0);
            canvas.fill_ellipse(cx, cy - 19.5 * s + rec, 11.8 * s, 5.4 * s, 0xFFF5_9E0B, 1.0);
            canvas.fill_ellipse(cx, cy - 19.5 * s + rec, 4.8 * s, 2.3 * s, 0xFFFF_FBEB, 1.0);
        }
    }

    // Crisp level pips (gold -> purple when Lv 3 specialized!)
    for lv in 0..t.level {
        let px = cx - ((t.level as f32 - 1.0) * 3.5 * s) + lv as f32 * 7.0 * s;
        let pcol = if t.branch != TowerBranch::None { 0xFF8B_5CF6 } else { 0xFFF5_9E0B };
        canvas.fill_circle(px, cy + 5.5 * s, 3.2 * s, 0xFF0F_172A, 0.95);
        canvas.fill_circle(px, cy + 5.5 * s, 2.2 * s, pcol, 1.0);
    }
}

fn draw_enemy(canvas: &mut Canvas, game: &Game, e: &Enemy, sx: f32, sy: f32) {
    let s = game.zoom * 2.22;
    let bob = e.bob_phase.sin().abs() * 3.2 * s;
    let (cx, cy_ground) = game.world_to_screen(e.x, e.y, e.z);
    let cx = cx + sx;
    let cy_ground = cy_ground + sy;
    canvas.fill_ellipse(cx, cy_ground + 1.2 * s, 10.0 * s, 5.0 * s, 0xFF0F_172A, 0.28);

    let tint = |base: u32| {
        if e.hit_flash > 0.2 { 0xFFFF_FFFF } else if e.slow_timer > 0.0 { lerp_color(base, 0xFF7D_D3FC, 0.55) } else { base }
    };

    let head_y = match e.kind {
        EnemyKind::Bat => {
            let cy = cy_ground - 13.5 * s - bob;
            let wing = (e.bob_phase * 2.0).sin() * 5.0 * s;
            let c = tint(0xFF6D_28D9);
            canvas.fill_tri((cx, cy), (cx - 13.5 * s, cy - 3.5 * s + wing), (cx - 4.0 * s, cy + 5.0 * s), 0xFF0F_172A, 1.0);
            canvas.fill_tri((cx, cy), (cx + 13.5 * s, cy - 3.5 * s + wing), (cx + 4.0 * s, cy + 5.0 * s), 0xFF0F_172A, 1.0);
            canvas.fill_tri((cx, cy), (cx - 11.5 * s, cy - 2.5 * s + wing), (cx - 4.0 * s, cy + 3.8 * s), c, 1.0);
            canvas.fill_tri((cx, cy), (cx + 11.5 * s, cy - 2.5 * s + wing), (cx + 4.0 * s, cy + 3.8 * s), c, 1.0);
            canvas.fill_circle(cx, cy, 6.2 * s, 0xFF0F_172A, 1.0);
            canvas.fill_circle(cx, cy, 4.8 * s, tint(0xFF8B_5CF6), 1.0);
            cy - 10.5 * s
        }
        EnemyKind::Beetle => {
            let cy = cy_ground - 6.5 * s - bob * 0.4;
            canvas.fill_ellipse(cx, cy, 10.8 * s, 7.8 * s, 0xFF0F_172A, 1.0);
            canvas.fill_ellipse(cx, cy, 9.2 * s, 6.4 * s, tint(0xFF33_4155), 1.0);
            canvas.fill_ellipse(cx, cy - 2.2 * s, 6.0 * s, 3.4 * s, tint(0xFF94_A3B8), 1.0);
            cy - 11.0 * s
        }
        EnemyKind::Imp => {
            let cy = cy_ground - 9.5 * s - bob;
            canvas.fill_circle(cx, cy, 8.0 * s, 0xFF0F_172A, 1.0);
            canvas.fill_circle(cx, cy, 6.6 * s, tint(0xFFEF_4444), 1.0);
            canvas.fill_tri((cx - 4.0 * s, cy - 4.0 * s), (cx - 7.5 * s, cy - 12.0 * s), (cx - 1.0 * s, cy - 6.0 * s), 0xFFFA_CC15, 1.0);
            canvas.fill_tri((cx + 4.0 * s, cy - 4.0 * s), (cx + 7.5 * s, cy - 12.0 * s), (cx + 1.0 * s, cy - 6.0 * s), 0xFFFA_CC15, 1.0);
            cy - 15.0 * s
        }
        EnemyKind::Knight => {
            let cy = cy_ground - 13.5 * s - bob * 0.5;
            canvas.fill_round_rect((cx - 8.5 * s) as i32, (cy - 6.5 * s) as i32, (17.0 * s) as i32, (17.5 * s) as i32, 4, 0xFF0F_172A, 1.0);
            canvas.fill_round_rect((cx - 7.0 * s) as i32, (cy - 5.0 * s) as i32, (14.0 * s) as i32, (14.5 * s) as i32, 3, tint(0xFF47_5569), 1.0);
            canvas.fill_circle(cx, cy - 9.5 * s, 6.8 * s, 0xFF0F_172A, 1.0);
            canvas.fill_circle(cx, cy - 9.5 * s, 5.4 * s, tint(0xFFCB_D5E1), 1.0);
            canvas.fill_rect((cx - 3.5 * s) as i32, (cy - 10.5 * s) as i32, (7.0 * s) as i32, (2.4 * s) as i32, 0xFFEF_4444, 1.0);
            cy - 21.0 * s
        }
        EnemyKind::Dracula => {
            let cy = cy_ground - 19.0 * s - bob * 0.6;
            canvas.fill_tri((cx, cy - 10.0 * s), (cx - 18.0 * s, cy + 17.5 * s), (cx + 18.0 * s, cy + 17.5 * s), 0xFF0F_172A, 1.0);
            canvas.fill_tri((cx, cy - 8.0 * s), (cx - 16.0 * s, cy + 16.0 * s), (cx + 16.0 * s, cy + 16.0 * s), tint(0xFF4C_1D95), 1.0);
            canvas.fill_rect((cx - 7.0 * s) as i32, (cy - 4.0 * s) as i32, (14.0 * s) as i32, (18.0 * s) as i32, tint(0xFF0F_172A), 1.0);
            canvas.fill_circle(cx, cy - 11.5 * s, 8.2 * s, 0xFF0F_172A, 1.0);
            canvas.fill_circle(cx, cy - 11.5 * s, 6.8 * s, tint(0xFFF1_F5F9), 1.0);
            canvas.fill_rect((cx - 4.5 * s) as i32, (cy - 13.5 * s) as i32, (9.0 * s) as i32, (2.6 * s) as i32, 0xFFE1_1D48, 1.0);
            cy - 26.5 * s
        }
    };

    if e.hp < e.max_hp || e.kind == EnemyKind::Dracula {
        let bw = if e.kind == EnemyKind::Dracula { 64 } else { 36 };
        let bx = cx as i32 - bw / 2;
        let by = head_y as i32 - 8;
        let ratio = (e.hp / e.max_hp).clamp(0.0, 1.0);
        canvas.fill_round_rect(bx, by, bw, 8, 3, 0xFF0F_172A, 0.90);
        canvas.fill_round_rect(bx + 2, by + 2, ((bw - 4) as f32 * ratio) as i32, 4, 2, 0xFFEF_4444, 1.0);
    }
}

fn draw_hud_pills(canvas: &mut Canvas, game: &Game) {
    let pill = |c: &mut Canvas, x: i32, y: i32, w: i32, label: &str, col: u32| {
        c.fill_round_rect(x + 2, y + 4, w, 60, 26, 0xFF0F_172A, 0.16);
        c.fill_round_rect(x, y, w, 60, 26, 0xFFFF_FFFF, 0.96);
        c.draw_text_centered(label, x as f32 + w as f32 * 0.5, y as f32 + 40.0, 28.0, true, col, false);
    };

    pill(canvas, 32, 26, 246, &format!("Wave {}/{}", game.wave, MAX_WAVES), 0xFF0F_172A);
    pill(canvas, 296, 26, 184, &format!("{}g", game.gold), 0xFFD9_7706);
    pill(canvas, 498, 26, 202, &format!("{} HP", game.keep_hp), 0xFF16_A34A);

    let bx = 32;
    let by = 98;
    let bw = 384;
    canvas.fill_round_rect(bx, by, bw, 40, 18, 0xFF0F_172A, 0.62);
    let xp_ratio = (game.xp as f32 / game.xp_next.max(1) as f32).clamp(0.0, 1.0);
    if xp_ratio > 0.02 {
        canvas.fill_round_rect(bx + 3, by + 3, ((bw - 6) as f32 * xp_ratio) as i32, 34, 15, 0xFF8B_5CF6, 0.94);
    }
    canvas.draw_text_centered(
        &format!("Lv {}  •  {}", game.run_level, game.biome().name()),
        bx as f32 + bw as f32 * 0.5,
        by as f32 + 28.0,
        21.5,
        true,
        0xFFFF_FFFF,
        false,
    );

    let sr = game.top_bar_speed_rect();
    canvas.fill_round_rect(sr.x + 2, sr.y + 4, sr.w, sr.h, 24, 0xFF0F_172A, 0.14);
    canvas.fill_round_rect(sr.x, sr.y, sr.w, sr.h, 24, 0xFFFF_FFFF, 0.96);
    canvas.draw_text_centered(&format!("{}×", game.speed_mult), sr.x as f32 + sr.w as f32 * 0.5, sr.y as f32 + 40.0, 28.0, true, 0xFF0E_A5E9, false);

    let mr = game.top_bar_mute_rect();
    canvas.fill_round_rect(mr.x + 2, mr.y + 4, mr.w, mr.h, 24, 0xFF0F_172A, 0.14);
    canvas.fill_round_rect(mr.x, mr.y, mr.w, mr.h, 24, 0xFFFF_FFFF, 0.96);
    canvas.draw_text_centered(if game.muted { "Mute" } else { "SFX" }, mr.x as f32 + mr.w as f32 * 0.5, mr.y as f32 + 40.0, 25.0, true, if game.muted { 0xFFEF_4444 } else { 0xFF33_4155 }, false);
}

fn draw_bottom_dock(canvas: &mut Canvas, game: &Game) {
    if let Some(id) = game.selected_tower {
        if let Some(t) = game.towers.iter().find(|t| t.id == id) {
            let ur = game.sel_upgrade_rect();
            let ucost = game.upgrade_cost(t);
            let can_up = t.level < 5 && game.gold >= ucost;
            canvas.fill_round_rect(ur.x + 2, ur.y + 4, ur.w, ur.h, 22, 0xFF0F_172A, 0.18);
            canvas.fill_round_rect(ur.x, ur.y, ur.w, ur.h, 22, if can_up { 0xFF0E_A5E9 } else { 0xFF94_A3B8 }, 0.97);
            let ulabel = if t.level >= 5 { "Max Lv".into() } else if t.level == 2 { format!("Spec {}g", ucost) } else { format!("Up {}g", ucost) };
            canvas.draw_text_centered(&ulabel, ur.x as f32 + ur.w as f32 * 0.5, ur.y as f32 + ur.h as f32 * 0.64, 26.0, true, 0xFFFF_FFFF, false);

            let sr = game.sel_sell_rect();
            let refund = (t.invested as f32 * 0.72) as i32;
            canvas.fill_round_rect(sr.x + 2, sr.y + 4, sr.w, sr.h, 22, 0xFF0F_172A, 0.18);
            canvas.fill_round_rect(sr.x, sr.y, sr.w, sr.h, 22, 0xFFEF_4444, 0.96);
            canvas.draw_text_centered(&format!("Sell {}g", refund), sr.x as f32 + sr.w as f32 * 0.5, sr.y as f32 + sr.h as f32 * 0.64, 26.0, true, 0xFFFF_FFFF, false);

            let tr = game.sel_target_rect();
            canvas.fill_round_rect(tr.x + 2, tr.y + 4, tr.w, tr.h, 22, 0xFF0F_172A, 0.14);
            canvas.fill_round_rect(tr.x, tr.y, tr.w, tr.h, 22, 0xFFFF_FFFF, 0.97);
            canvas.draw_text_centered(t.target_mode.label(), tr.x as f32 + tr.w as f32 * 0.5, tr.y as f32 + tr.h as f32 * 0.64, 25.0, true, 0xFF0F_172A, false);
        }
    }

    for (i, kind) in TowerKind::ALL.iter().enumerate() {
        let r = game.tower_btn_rect(i);
        let unlocked = game.unlocked_towers[i];
        let selected = game.selected_build == Some(*kind);
        let cost = game.tower_cost(*kind);

        canvas.fill_round_rect(r.x + 3, r.y + 6, r.w, r.h, 26, 0xFF0F_172A, 0.16);
        let bg = if !unlocked { 0xFFE2_E8F0 } else if selected { 0xFF0E_A5E9 } else { 0xFFFF_FFFF };
        let fg = if selected { 0xFFFF_FFFF } else if unlocked { 0xFF0F_172A } else { 0xFF94_A3B8 };
        canvas.fill_round_rect(r.x, r.y, r.w, r.h, 26, bg, 0.97);

        let icon_col = match kind {
            TowerKind::Ballista => 0xFF02_84C7,
            TowerKind::Mortar => 0xFF1E_3A5F,
            TowerKind::Prism => 0xFF93_33EA,
            TowerKind::Shredder => 0xFFD9_7706,
        };
        canvas.fill_circle(r.x as f32 + 44.0, r.y as f32 + r.h as f32 * 0.5, 22.0, if unlocked { icon_col } else { 0xFFCB_D5E1 }, 1.0);
        canvas.draw_text_centered(kind.hotkey(), r.x as f32 + 44.0, r.y as f32 + r.h as f32 * 0.5 + 9.0, 26.0, true, 0xFFFF_FFFF, false);

        canvas.draw_text(kind.name(), r.x as f32 + 80.0, r.y as f32 + 45.0, 23.0, true, fg, false);
        if unlocked {
            let cost_col = if selected { 0xFFFE_F08A } else if game.gold >= cost { 0xFFD9_7706 } else { 0xFFEF_4444 };
            canvas.draw_text(&format!("{}g", cost), r.x as f32 + 80.0, r.y as f32 + 82.0, 28.0, true, cost_col, false);
        } else {
            canvas.draw_text("Locked", r.x as f32 + 80.0, r.y as f32 + 80.0, 22.0, false, 0xFF94_A3B8, false);
        }
    }

    let wr = game.wave_btn_rect();
    if game.phase == Phase::Build {
        let preview = game.next_wave_summary();
        let pw = (canvas.text.measure(&preview, 21.0, true) + 38.0).round() as i32;
        let px = if game.is_portrait() { (canvas.w as i32 - pw) / 2 } else { wr.x + wr.w - pw };
        let py = if game.is_portrait() {
            if game.selected_tower.is_some() {
                game.sel_upgrade_rect().y - 54
            } else {
                game.tower_btn_rect(0).y - 54
            }
        } else {
            wr.y - 52
        };
        canvas.fill_round_rect(px, py, pw, 40, 16, 0xFF0F_172A, 0.78);
        canvas.draw_text_centered(&preview, px as f32 + pw as f32 * 0.5, py as f32 + 27.0, 21.0, true, 0xFFFF_FFFF, false);

        canvas.fill_round_rect(wr.x + 3, wr.y + 6, wr.w, wr.h, 28, 0xFF0F_172A, 0.24);
        canvas.fill_round_rect(wr.x, wr.y, wr.w, wr.h, 28, 0xFF16_A34A, 0.98);
        canvas.draw_text_centered("Next Wave", wr.x as f32 + wr.w as f32 * 0.5, wr.y as f32 + wr.h as f32 * 0.62, 34.0, true, 0xFFFF_FFFF, false);
    } else {
        canvas.fill_round_rect(wr.x, wr.y, wr.w, wr.h, 28, 0xFF6D_28D9, 0.96);
        canvas.draw_text_centered(&format!("{} left", game.enemies.len()), wr.x as f32 + wr.w as f32 * 0.5, wr.y as f32 + wr.h as f32 * 0.62, 34.0, true, 0xFFFF_FFFF, false);
    }
}

fn draw_card_overlay(canvas: &mut Canvas, game: &Game) {
    canvas.fill_rect(0, 0, canvas.w as i32, canvas.h as i32, 0xFF0F_172A, 0.46);
    canvas.draw_text_centered("Choose an Upgrade", canvas.w as f32 * 0.5, if game.is_portrait() { 260.0 } else { 226.0 }, 56.0, true, 0xFFFF_FFFF, true);
    canvas.draw_text_centered(&format!("+{} Shards earned this wave", 2 + game.lanes.len() / 2), canvas.w as f32 * 0.5, if game.is_portrait() { 320.0 } else { 282.0 }, 26.0, false, 0xFFE2_E8F0, false);

    let count = game.card_choices.len();
    for (i, c) in game.card_choices.iter().enumerate() {
        let r = game.card_rect(i, count);
        canvas.fill_round_rect(r.x + 6, r.y + 10, r.w, r.h, 30, 0xFF0F_172A, 0.28);
        canvas.fill_round_rect(r.x, r.y, r.w, r.h, 30, 0xFFFF_FFFF, 0.98);
        canvas.fill_round_rect(r.x, r.y, r.w, 22, 10, c.accent, 1.0);
        if game.is_portrait() {
            canvas.draw_text(c.title, r.x as f32 + 42.0, r.y as f32 + 100.0, 38.0, true, 0xFF0F_172A, false);
            canvas.draw_text(c.subtitle, r.x as f32 + 42.0, r.y as f32 + 144.0, 24.0, false, 0xFF64_748B, false);
            canvas.fill_round_rect(r.x + 36, r.y + 174, r.w - 72, 78, 20, 0xFFF1_F5F9, 1.0);
            canvas.draw_text_centered(c.stat_line, r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 224.0, 28.0, true, 0xFF1E_293B, false);
        } else {
            canvas.draw_text_centered(&format!("{}", i + 1), r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 92.0, 38.0, true, c.accent, false);
            canvas.draw_text_centered(c.title, r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 186.0, 34.0, true, 0xFF0F_172A, false);
            canvas.draw_text_centered(c.subtitle, r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 232.0, 24.0, false, 0xFF64_748B, false);
            canvas.fill_round_rect(r.x + 38, r.y + 290, r.w - 76, 84, 20, 0xFFF1_F5F9, 1.0);
            canvas.draw_text_centered(c.stat_line, r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 342.0, 26.0, true, 0xFF1E_293B, false);
        }
    }
}

fn draw_expand_overlay(canvas: &mut Canvas, game: &Game) {
    canvas.fill_rect(0, 0, canvas.w as i32, canvas.h as i32, 0xFF0F_172A, 0.46);
    canvas.draw_text_centered("Expand the Path", canvas.w as f32 * 0.5, if game.is_portrait() { 290.0 } else { 226.0 }, 56.0, true, 0xFFFF_FFFF, true);
    let count = game.expand_choices.len();
    for (i, ch) in game.expand_choices.iter().enumerate() {
        let r = game.card_rect(i, count);
        let accent = if ch.split { 0xFF7C_3AED } else { 0xFF0E_A5E9 };
        canvas.fill_round_rect(r.x + 6, r.y + 10, r.w, r.h, 30, 0xFF0F_172A, 0.28);
        canvas.fill_round_rect(r.x, r.y, r.w, r.h, 30, 0xFFFF_FFFF, 0.98);
        canvas.fill_round_rect(r.x, r.y, r.w, 22, 10, accent, 1.0);
        if game.is_portrait() {
            canvas.draw_text(&ch.label, r.x as f32 + 42.0, r.y as f32 + 114.0, 38.0, true, 0xFF0F_172A, false);
            canvas.fill_round_rect(r.x + 36, r.y + 174, r.w - 72, 78, 20, 0xFFF1_F5F9, 1.0);
            canvas.draw_text_centered(&ch.detail, r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 224.0, 28.0, true, 0xFF1E_293B, false);
        } else {
            canvas.draw_text_centered(&format!("{}", i + 1), r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 92.0, 38.0, true, accent, false);
            canvas.draw_text_centered(&ch.label, r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 190.0, 34.0, true, 0xFF0F_172A, false);
            canvas.fill_round_rect(r.x + 38, r.y + 290, r.w - 76, 84, 20, 0xFFF1_F5F9, 1.0);
            canvas.draw_text_centered(&ch.detail, r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 342.0, 25.0, true, 0xFF1E_293B, false);
        }
    }
}

fn draw_branch_overlay(canvas: &mut Canvas, game: &Game) {
    let kind = game.branch_tower_id
        .and_then(|id| game.towers.iter().find(|t| t.id == id))
        .map(|t| t.kind)
        .unwrap_or(TowerKind::Ballista);
    canvas.fill_rect(0, 0, canvas.w as i32, canvas.h as i32, 0xFF0F_172A, 0.50);
    canvas.draw_text_centered("Lv 3 Specialization", canvas.w as f32 * 0.5, if game.is_portrait() { 360.0 } else { 272.0 }, 56.0, true, 0xFFFF_FFFF, true);
    for (i, br) in [TowerBranch::A, TowerBranch::B].iter().enumerate() {
        let r = game.branch_rect(i);
        let accent = if i == 0 { 0xFF0E_A5E9 } else { 0xFF8B_5CF6 };
        canvas.fill_round_rect(r.x, r.y, r.w, r.h, 30, 0xFFFF_FFFF, 0.98);
        canvas.fill_round_rect(r.x, r.y, r.w, 22, 10, accent, 1.0);
        canvas.draw_text_centered(&format!("Path {}", i + 1), r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 94.0, 26.0, true, accent, false);
        canvas.draw_text_centered(br.label(kind), r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 180.0, 42.0, true, 0xFF0F_172A, false);
        canvas.draw_text_centered(br.desc(kind), r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 258.0, 26.0, false, 0xFF47_5569, false);
    }
}

fn draw_tech_tree_overlay(canvas: &mut Canvas, game: &Game) {
    canvas.fill_rect(0, 0, canvas.w as i32, canvas.h as i32, 0xFF0F_172A, 0.58);
    canvas.draw_text_centered("Permanent Upgrades", canvas.w as f32 * 0.5, if game.is_portrait() { 180.0 } else { 148.0 }, 56.0, true, 0xFFFF_FFFF, true);
    canvas.draw_text_centered(&format!("{} Shards available   •   Best Wave {}", game.meta.shards, game.meta.best_wave), canvas.w as f32 * 0.5, if game.is_portrait() { 250.0 } else { 218.0 }, 28.0, false, 0xFF93_C5FD, false);

    for (i, node) in MetaNode::ALL.iter().enumerate() {
        let r = game.tech_node_rect(i);
        let rank = game.meta.rank(*node);
        let cost = game.meta.cost(*node);
        let can_buy = rank < 5 && game.meta.shards >= cost;
        canvas.fill_round_rect(r.x, r.y, r.w, r.h, 28, 0xFFFF_FFFF, 0.97);
        canvas.fill_round_rect(r.x, r.y, 14, r.h, 7, node.accent(), 1.0);
        canvas.draw_text(node.name(), r.x as f32 + 36.0, r.y as f32 + 64.0, 30.0, true, 0xFF0F_172A, false);
        canvas.draw_text(node.desc(), r.x as f32 + 36.0, r.y as f32 + 106.0, 22.0, false, 0xFF64_748B, false);

        for p in 0..5 {
            let col = if p < rank { node.accent() } else { 0xFFE2_E8F0 };
            canvas.fill_round_rect(r.x + 36 + (p as i32) * 34, r.y + r.h - 72, 26, 16, 6, col, 1.0);
        }

        let label = if rank >= 5 { "MAX".into() } else { format!("{} Shards", cost) };
        canvas.fill_round_rect(r.x + r.w - 166, r.y + r.h - 86, 142, 54, 18, if can_buy { node.accent() } else { 0xFFCB_D5E1 }, 1.0);
        canvas.draw_text_centered(&label, r.x as f32 + r.w as f32 - 95.0, r.y as f32 + r.h as f32 - 51.0, 21.0, true, 0xFFFF_FFFF, false);
    }

    let br = game.tech_back_rect();
    canvas.fill_round_rect(br.x, br.y, br.w, br.h, 28, 0xFF0E_A5E9, 0.98);
    canvas.draw_text_centered("Back", br.x as f32 + br.w as f32 * 0.5, br.y as f32 + br.h as f32 * 0.62, 34.0, true, 0xFFFF_FFFF, false);
}

fn draw_title_overlay(canvas: &mut Canvas, game: &Game) {
    canvas.draw_text_centered("Cube Tower", canvas.w as f32 * 0.5, if game.is_portrait() { 260.0 } else { 182.0 }, if game.is_portrait() { 96.0 } else { 108.0 }, true, 0xFF0F_172A, true);
    canvas.draw_text_centered(
        &format!("Best Wave {}   •   {} Shards", game.meta.best_wave, game.meta.shards),
        canvas.w as f32 * 0.5,
        if game.is_portrait() { 334.0 } else { 248.0 },
        28.0,
        true,
        0xFF33_4155,
        false,
    );
    let r = game.title_play_rect();
    canvas.fill_round_rect(r.x + 3, r.y + 7, r.w, r.h, 30, 0xFF0F_172A, 0.22);
    canvas.fill_round_rect(r.x, r.y, r.w, r.h, 30, 0xFF0E_A5E9, 0.98);
    canvas.draw_text_centered("Play", r.x as f32 + r.w as f32 * 0.5, r.y as f32 + r.h as f32 * 0.63, 40.0, true, 0xFFFF_FFFF, false);

    let tr = game.title_tech_rect();
    canvas.fill_round_rect(tr.x + 3, tr.y + 7, tr.w, tr.h, 30, 0xFF0F_172A, 0.16);
    canvas.fill_round_rect(tr.x, tr.y, tr.w, tr.h, 30, 0xFFFF_FFFF, 0.96);
    canvas.draw_text_centered("Upgrades", tr.x as f32 + tr.w as f32 * 0.5, tr.y as f32 + tr.h as f32 * 0.63, 36.0, true, 0xFF0F_172A, false);
}

fn draw_end_overlay(canvas: &mut Canvas, game: &Game, victory: bool) {
    canvas.fill_rect(0, 0, canvas.w as i32, canvas.h as i32, 0xFF0F_172A, 0.54);
    let title = if victory { "Victory" } else { "Run Over" };
    let col = if victory { 0xFF86_EFAC } else { 0xFFFD_A4AF };
    canvas.draw_text_centered(title, canvas.w as f32 * 0.5, if game.is_portrait() { 540.0 } else { 368.0 }, 94.0, true, col, true);
    canvas.draw_text_centered(
        &format!("Wave {}  •  {} Kills  •  +{} Shards", game.wave, game.kills, game.run_shards),
        canvas.w as f32 * 0.5,
        if game.is_portrait() { 650.0 } else { 488.0 },
        34.0,
        false,
        0xFFFF_FFFF,
        true,
    );
    let r = game.end_retry_rect();
    canvas.fill_round_rect(r.x, r.y, r.w, r.h, 28, 0xFF0E_A5E9, 0.98);
    canvas.draw_text_centered("Play Again", r.x as f32 + r.w as f32 * 0.5, r.y as f32 + r.h as f32 * 0.62, 34.0, true, 0xFFFF_FFFF, false);

    let tr = game.end_tech_rect();
    canvas.fill_round_rect(tr.x, tr.y, tr.w, tr.h, 28, 0xFFFF_FFFF, 0.96);
    canvas.draw_text_centered("Upgrades", tr.x as f32 + tr.w as f32 * 0.5, tr.y as f32 + tr.h as f32 * 0.62, 34.0, true, 0xFF0F_172A, false);
}
