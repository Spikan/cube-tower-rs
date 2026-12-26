use crate::font::TextRenderer;
use crate::meta::MetaNode;
use crate::sim::*;
use crate::types::*;

/// Embedded real sprite of The Cube (90x88 RGBA with 8-byte header, no mouth).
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
        let (sr, sg, sb) = rgb(col);
        let (dr, dg, db) = rgb(dst);
        let ia = 1.0 - alpha;
        let r = (sr as f32 * alpha + dr as f32 * ia) as u32;
        let g = (sg as f32 * alpha + dg as f32 * ia) as u32;
        let b = (sb as f32 * alpha + db as f32 * ia) as u32;
        self.buf[idx] = 0xFF00_0000 | (r << 16) | (g << 8) | b;
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, col: u32, alpha: f32) {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.w as i32);
        let y1 = (y + h).min(self.h as i32);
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
        for y in y0..=y1 {
            let dy = (y as f32 - cy) / ry.max(0.01);
            for x in x0..=x1 {
                let dx = (x as f32 - cx) / rx.max(0.01);
                if dx * dx + dy * dy <= 1.0 {
                    self.blend_px(x, y, col, alpha);
                }
            }
        }
    }

    pub fn stroke_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, col: u32, alpha: f32) {
        let segs = 64;
        let mut prev = (cx + rx, cy);
        for i in 1..=segs {
            let a = (i as f32 / segs as f32) * std::f32::consts::TAU;
            let cur = (cx + a.cos() * rx, cy + a.sin() * ry);
            self.draw_line(prev.0, prev.1, cur.0, cur.1, col, alpha, 2);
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

    pub fn fill_tri(&mut self, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), col: u32, alpha: f32) {
        let min_x = p0.0.min(p1.0).min(p2.0).floor().max(0.0) as i32;
        let max_x = p0.0.max(p1.0).max(p2.0).ceil().min((self.w - 1) as f32) as i32;
        let min_y = p0.1.min(p1.1).min(p2.1).floor().max(0.0) as i32;
        let max_y = p0.1.max(p1.1).max(p2.1).ceil().min((self.h - 1) as f32) as i32;
        let area = edge(p0, p1, p2);
        if area.abs() < 0.01 {
            return;
        }
        for y in min_y..=max_y {
            let py = y as f32 + 0.5;
            for x in min_x..=max_x {
                let px = x as f32 + 0.5;
                let w0 = edge(p1, p2, (px, py));
                let w1 = edge(p2, p0, (px, py));
                let w2 = edge(p0, p1, (px, py));
                if (area > 0.0 && w0 >= -0.05 && w1 >= -0.05 && w2 >= -0.05)
                    || (area < 0.0 && w0 <= 0.05 && w1 <= 0.05 && w2 <= 0.05)
                {
                    self.blend_px(x, y, col, alpha);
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
            self.draw_text_raw(s, x + 1.0, baseline_y + 1.5, px, is_bold, 0xFF0F_172A, 0.32);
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
        let (sr, sg, sb) = rgb(col);

        for ch in s.chars() {
            let (m, bitmap) = self.text.rasterize(ch, key_px, is_bold);
            let gx0 = (cursor_x + m.xmin as f32).round() as i32;
            let gy0 = (baseline_y - m.ymin as f32 - m.height as f32).round() as i32;
            for row in 0..m.height {
                let py = gy0 + row as i32;
                if py < 0 || py >= h_max {
                    continue;
                }
                for col_i in 0..m.width {
                    let px_x = gx0 + col_i as i32;
                    if px_x < 0 || px_x >= w_max {
                        continue;
                    }
                    let cov = bitmap[row * m.width + col_i] as f32 / 255.0;
                    if cov < 0.02 {
                        continue;
                    }
                    let a = cov * alpha;
                    let idx = py as usize * self.w + px_x as usize;
                    let dst = self.buf[idx];
                    let (dr, dg, db) = rgb(dst);
                    let ia = 1.0 - a;
                    let r = (sr as f32 * a + dr as f32 * ia) as u32;
                    let g = (sg as f32 * a + dg as f32 * ia) as u32;
                    let b = (sb as f32 * a + db as f32 * ia) as u32;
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
        Biome::SunnyMeadow => (0xFF6B_B3E8, 0xFFB8_DEF6, 0xFFE9_F4F8),
        Biome::FrostRidge => (0xFF4F_7CAC, 0xFF9E_C5E0, 0xFFDF_EFF7),
        Biome::AmberCanyon => (0xFFE0_7A5F, 0xFFF2_CC8F, 0xFFFA_EDD2),
        Biome::GothicEclipse => (0xFF24_193A, 0xFF4A_2C6B, 0xFF7B_4B94),
    }
}

fn draw_cloud(canvas: &mut Canvas, cx: f32, cy: f32, scale: f32, alpha: f32) {
    canvas.fill_ellipse(cx, cy + 5.0 * scale, 40.0 * scale, 9.0 * scale, 0xFFD9_ECF7, alpha * 0.85);
    canvas.fill_ellipse(cx, cy, 42.0 * scale, 13.0 * scale, 0xFFFF_FFFF, alpha * 0.92);
    canvas.fill_ellipse(cx - 18.0 * scale, cy - 7.0 * scale, 21.0 * scale, 13.0 * scale, 0xFFFF_FFFF, alpha * 0.96);
    canvas.fill_ellipse(cx + 12.0 * scale, cy - 10.0 * scale, 25.0 * scale, 15.0 * scale, 0xFFFF_FFFF, alpha * 0.96);
}

pub fn render_game(game: &Game, canvas: &mut Canvas) {
    let biome = game.biome();
    let (st, sm, sb) = biome_sky(biome);
    canvas.clear_sky(st, sm, sb);

    let cloud_alpha = if biome == Biome::GothicEclipse { 0.35 } else { 1.0 };
    for (bx, by, sc, spd) in [
        (140.0, 112.0, 1.45, 8.0),
        (560.0, 84.0, 1.15, 6.0),
        (980.0, 134.0, 1.65, 9.0),
        (340.0, 200.0, 1.0, 5.0),
        (1140.0, 230.0, 1.25, 7.0),
    ] {
        let x = ((bx + game.time * spd) % (canvas.w as f32 + 260.0)) - 130.0;
        draw_cloud(canvas, x, by, sc, cloud_alpha);
    }

    let sx = if game.shake > 0.1 { (game.time * 75.0).sin() * game.shake * 0.5 } else { 0.0 };
    let sy = if game.shake > 0.1 { (game.time * 92.0).cos() * game.shake * 0.4 } else { 0.0 };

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

    if let Some((rp, rh, range, col)) = preview_ring {
        let (cx, cy) = game.world_to_screen(rp.x as f32, rp.y as f32, rh as f32);
        canvas.stroke_ellipse(cx + sx, cy + sy, range * TILE_W * 0.707 * game.zoom, range * TILE_H * 0.707 * game.zoom, col, 0.45);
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
                canvas.draw_line(x0 + sx, y0 + sy, x1 + sx, y1 + sy, 0xFFA8_55F7, a * 0.55, 6);
                canvas.draw_line(x0 + sx, y0 + sy, x1 + sx, y1 + sy, 0xFFFF_FFFF, a, 2);
            }
        }
    }

    for s in &game.shockwaves {
        let (cx, cy) = game.world_to_screen(s.x, s.y, s.z);
        let a = (s.life / s.max_life).clamp(0.0, 1.0);
        canvas.stroke_ellipse(cx + sx, cy + sy, s.radius * TILE_W * 0.65 * game.zoom, s.radius * TILE_H * 0.65 * game.zoom, 0xFF38_BDF8, a);
    }

    for p in &game.projectiles {
        let (px, py) = game.world_to_screen(p.x, p.y, p.z);
        match p.kind {
            ProjKind::IceBolt => {
                canvas.fill_circle(px + sx, py + sy, 4.2 * game.zoom, 0xFF0E_A5E9, 1.0);
                canvas.fill_circle(px + sx, py + sy, 2.2 * game.zoom, 0xFFFF_FFFF, 1.0);
            }
            ProjKind::CubeShard => {
                canvas.fill_circle(px + sx, py + sy, 5.2 * game.zoom, 0xFF38_BDF8, 0.95);
                canvas.fill_circle(px + sx, py + sy, 2.6 * game.zoom, 0xFFFF_FFFF, 1.0);
            }
            ProjKind::MortarShell => {
                canvas.fill_circle(px + sx, py + sy, 6.0 * game.zoom, 0xFF1E_3A5F, 1.0);
                canvas.fill_circle(px + sx - 1.5, py + sy - 1.5, 2.5 * game.zoom, 0xFF7D_D3FC, 1.0);
            }
            ProjKind::ShredDisc => {
                canvas.fill_ellipse(px + sx, py + sy, 6.2 * game.zoom, 3.0 * game.zoom, 0xFFF5_9E0B, 1.0);
                canvas.fill_ellipse(px + sx, py + sy, 2.8 * game.zoom, 1.4 * game.zoom, 0xFFFF_FBEB, 1.0);
            }
        }
    }

    for p in &game.particles {
        let (px, py) = game.world_to_screen(p.x, p.y, p.z);
        let a = (p.life / p.max_life).clamp(0.0, 1.0);
        canvas.fill_circle(px + sx, py + sy, p.size * a * game.zoom, p.color, a);
    }

    for f in &game.floats {
        let (px, py) = game.world_to_screen(f.x, f.y, f.z);
        canvas.draw_text_centered(&f.text, px + sx, py + sy, 18.0, true, f.color, true);
    }

    if game.cube_quip_timer > 0.0 && matches!(game.phase, Phase::Build | Phase::Wave) {
        let (cx, cy) = game.world_to_screen(0.0, 0.0, 5.8 + game.cube_bob * 0.06);
        let tw = canvas.text.measure(&game.cube_quip, 16.5, true);
        let bw = (tw + 34.0).round() as i32;
        let bh = 36;
        let bx = (cx + sx) as i32 - bw / 2;
        let by = (cy + sy) as i32 - 58;
        canvas.fill_round_rect(bx + 2, by + 3, bw, bh, 15, 0xFF0F_172A, 0.18);
        canvas.fill_round_rect(bx, by, bw, bh, 15, 0xFFFF_FFFF, 0.97);
        canvas.stroke_round_rect(bx, by, bw, bh, 15, 2, 0xFF94_A3B8, 0.75);
        canvas.draw_text_centered(&game.cube_quip, bx as f32 + bw as f32 * 0.5, by as f32 + 24.0, 16.5, true, 0xFF1E_293B, false);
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
                let tw = (canvas.text.measure(&tip, 15.0, true) + 26.0).round() as i32;
                let tx = (hx + sx) as i32 - tw / 2;
                let ty = (hy + sy) as i32 - 48;
                let bg = if tile.height >= 2 { 0xFF06_5F46 } else { 0xFF0F_172A };
                canvas.fill_round_rect(tx, ty, tw, 30, 12, bg, 0.90);
                canvas.draw_text_centered(&tip, tx as f32 + tw as f32 * 0.5, ty as f32 + 20.5, 15.0, true, 0xFFFF_FFFF, false);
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
        TileKind::Keep => (0xFFE9_F6FA, 0xFF8C_C9DB, 0xFF5D_9EB5, 0xFFFF_FFFF),
        TileKind::Path => (0xFFE8_D3B0, 0xFFB0_8968, 0xFF8C_6A4E, 0xFFF5_E6CC),
        TileKind::Portal => (0xFF7C_3AED, 0xFF4C_1D95, 0xFF2E_1065, 0xFFC4_B5FD),
        _ => match biome {
            Biome::SunnyMeadow => match tile.height {
                0 => (0xFF76_C87A, 0xFF8D_6E52, 0xFF6B_5038, 0xFF9E_DF9E),
                1 => (0xFF8F_D67F, 0xFF7F_95A8, 0xFF5C_7185, 0xFFB5_E8A8),
                _ => (0xFFA9_E08B, 0xFF6D_8296, 0xFF4D_6073, 0xFFCE_F0B6),
            },
            Biome::FrostRidge => match tile.height {
                0 => (0xFFD8_F3DC, 0xFF64_748B, 0xFF47_5569, 0xFFFF_FFFF),
                _ => (0xFFE8_F4F8, 0xFF64_748B, 0xFF47_5569, 0xFFFF_FFFF),
            },
            Biome::AmberCanyon => match tile.height {
                0 => (0xFFE9_C46A, 0xFFA4_5D4B, 0xFF7D_4436, 0xFFFA_EDD2),
                _ => (0xFFF4_A261, 0xFF9E_4D3D, 0xFF73_3528, 0xFFFF_E8D6),
            },
            Biome::GothicEclipse => match tile.height {
                0 => (0xFF4A_5568, 0xFF2D_3748, 0xFF1A_202C, 0xFF71_8096),
                _ => (0xFF5A_4D7A, 0xFF32_2659, 0xFF1E_1B4B, 0xFF9F_7AEA),
            },
        },
    };

    let top_col = if tile.variant & 1 == 1 && tile.kind == TileKind::Grass {
        lerp_color(top_col, 0xFFFF_FFFF, 0.06)
    } else {
        top_col
    };

    canvas.fill_quad([left, bottom, (bottom.0, bottom.1 + depth), (left.0, left.1 + depth)], left_col, 1.0);
    canvas.fill_quad([bottom, right, (right.0, right.1 + depth), (bottom.0, bottom.1 + depth)], right_col, 1.0);
    canvas.fill_quad([top, right, bottom, left], top_col, 1.0);
    canvas.draw_line(top.0, top.1, left.0, left.1, rim_col, 0.55, 1);
    canvas.draw_line(top.0, top.1, right.0, right.1, rim_col, 0.35, 1);

    match tile.kind {
        TileKind::Path => {
            canvas.fill_ellipse(cx - 5.0 * game.zoom, cy - 1.5 * game.zoom, 7.0 * game.zoom, 3.5 * game.zoom, 0xFFF3_E6CE, 0.65);
            canvas.fill_ellipse(cx + 6.0 * game.zoom, cy + 2.0 * game.zoom, 5.5 * game.zoom, 2.8 * game.zoom, 0xFFD4_B991, 0.55);
        }
        TileKind::Portal => {
            let pulse = (game.time * 4.0).sin() * 0.12 + 0.88;
            canvas.fill_ellipse(cx, cy, hw * 0.64 * pulse, hh * 0.64 * pulse, 0xFFA7_8BFA, 0.92);
            canvas.fill_ellipse(cx, cy, hw * 0.38, hh * 0.38, 0xFF1E_1B4B, 0.96);
        }
        TileKind::Crystal => {
            let s = game.zoom * 1.45;
            canvas.fill_ellipse(cx, cy + 1.0 * s, 9.0 * s, 4.5 * s, 0xFF1B_4332, 0.25);
            canvas.fill_tri((cx, cy - 22.0 * s), (cx - 6.5 * s, cy - 1.0 * s), (cx, cy + 2.0 * s), 0xFF7D_D3FC, 0.98);
            canvas.fill_tri((cx, cy - 22.0 * s), (cx, cy + 2.0 * s), (cx + 6.5 * s, cy - 1.0 * s), 0xFF0E_A5E9, 0.98);
        }
        TileKind::Pine => {
            let s = game.zoom * 1.45;
            canvas.fill_ellipse(cx + 3.0 * s, cy + 2.0 * s, 10.0 * s, 5.0 * s, 0xFF1B_4332, 0.24);
            canvas.fill_rect((cx - 2.5 * s) as i32, (cy - 7.0 * s) as i32, (5.0 * s) as i32, (7.0 * s) as i32, 0xFF6B_4423, 1.0);
            canvas.fill_tri((cx, cy - 24.0 * s), (cx - 11.0 * s, cy - 6.0 * s), (cx + 11.0 * s, cy - 6.0 * s), 0xFF2D_6A4F, 1.0);
            canvas.fill_tri((cx, cy - 31.0 * s), (cx - 8.5 * s, cy - 15.0 * s), (cx + 8.5 * s, cy - 15.0 * s), 0xFF40_916C, 1.0);
        }
        TileKind::Keep => {
            canvas.stroke_ellipse(cx, cy, hw * 0.68, hh * 0.68, 0xFF5D_9EB5, 0.45);
        }
        _ => {}
    }

    if game.hover_tile == Some(pos) && matches!(game.phase, Phase::Build | Phase::Wave) {
        let valid = game.selected_build.is_some()
            && (tile.kind == TileKind::Grass || tile.kind == TileKind::Pine)
            && !game.towers.iter().any(|t| t.pos == pos);
        let hcol = if game.selected_build.is_some() { if valid { 0xFFFF_FFFF } else { 0xFFEF_4444 } } else { 0xFFFF_FFFF };
        canvas.draw_line(top.0, top.1, right.0, right.1, hcol, 0.92, 2);
        canvas.draw_line(right.0, right.1, bottom.0, bottom.1, hcol, 0.92, 2);
        canvas.draw_line(bottom.0, bottom.1, left.0, left.1, hcol, 0.92, 2);
        canvas.draw_line(left.0, left.1, top.0, top.1, hcol, 0.92, 2);
    }
}

fn draw_the_cube(canvas: &mut Canvas, game: &Game, sx: f32, sy: f32) {
    let s = game.zoom * 1.48;
    let bob = game.cube_bob * 3.0 * s;
    let hop = game.cube_hop * 14.0 * s;
    let (cx, cy_ground) = game.world_to_screen(0.0, 0.0, 3.0);
    let cx = cx + sx;
    let cy_ground = cy_ground + sy;
    let sh_scale = (1.0 - game.cube_hop * 0.25).max(0.65);
    canvas.fill_ellipse(cx, cy_ground + 2.0 * s, 21.0 * s * sh_scale, 9.5 * s * sh_scale, 0xFF28_4B63, 0.28);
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

fn draw_tower(canvas: &mut Canvas, game: &Game, t: &Tower, sx: f32, sy: f32) {
    let s = game.zoom * 1.48;
    let (cx, cy) = game.world_to_screen(t.pos.x as f32, t.pos.y as f32, t.height as f32);
    let cx = cx + sx;
    let cy = cy + sy;
    let rec = t.recoil * 3.0 * s;
    if game.selected_tower == Some(t.id) {
        canvas.stroke_ellipse(cx, cy, 21.0 * s, 10.5 * s, 0xFFFF_D166, 0.95);
    }
    canvas.fill_ellipse(cx, cy + 1.0 * s, 14.0 * s, 7.0 * s, 0xFF1D_2D44, 0.26);
    canvas.fill_ellipse(cx, cy - 1.0 * s, 12.0 * s, 6.0 * s, 0xFF64_748B, 1.0);
    canvas.fill_rect((cx - 10.0 * s) as i32, (cy - 10.0 * s) as i32, (20.0 * s) as i32, (9.0 * s) as i32, 0xFF94_A3B8, 1.0);
    canvas.fill_ellipse(cx, cy - 10.0 * s, 10.0 * s, 5.0 * s, 0xFFCB_D5E1, 1.0);

    match t.kind {
        TowerKind::Ballista => {
            canvas.fill_rect((cx - 5.0 * s) as i32, (cy - 19.0 * s + rec) as i32, (10.0 * s) as i32, (10.0 * s) as i32, 0xFF1D_4E89, 1.0);
            let bx = cx + t.aim_angle.cos() * 14.0 * s;
            let by = cy - 16.0 * s + t.aim_angle.sin() * 7.0 * s + rec;
            canvas.draw_line(cx, cy - 16.0 * s + rec, bx, by, 0xFF0E_A5E9, 1.0, 3);
            canvas.fill_circle(cx, cy - 16.0 * s + rec, 3.8 * s, 0xFFE0_F2FE, 1.0);
        }
        TowerKind::Mortar => {
            canvas.fill_circle(cx, cy - 15.0 * s + rec, 8.5 * s, 0xFF1E_3A5F, 1.0);
            canvas.fill_ellipse(cx, cy - 20.0 * s + rec, 7.0 * s, 3.8 * s, 0xFF38_BDF8, 1.0);
            canvas.fill_ellipse(cx, cy - 20.5 * s + rec, 4.2 * s, 2.2 * s, 0xFF0F_172A, 1.0);
        }
        TowerKind::Prism => {
            let bob = (game.time * 4.5 + t.id as f32).sin() * 2.4 * s;
            canvas.fill_tri((cx, cy - 33.0 * s + bob), (cx - 7.0 * s, cy - 18.0 * s + bob), (cx, cy - 11.0 * s + bob), 0xFFC0_84FC, 0.98);
            canvas.fill_tri((cx, cy - 33.0 * s + bob), (cx, cy - 11.0 * s + bob), (cx + 7.0 * s, cy - 18.0 * s + bob), 0xFF7E_22CE, 0.98);
        }
        TowerKind::Shredder => {
            canvas.fill_rect((cx - 7.0 * s) as i32, (cy - 17.0 * s) as i32, (14.0 * s) as i32, (8.0 * s) as i32, 0xFF33_4155, 1.0);
            canvas.fill_ellipse(cx, cy - 18.0 * s + rec, 11.0 * s, 5.2 * s, 0xFFF5_9E0B, 1.0);
            canvas.fill_ellipse(cx, cy - 18.0 * s + rec, 4.5 * s, 2.2 * s, 0xFFFF_FBEB, 1.0);
        }
    }

    for lv in 0..t.level {
        let px = cx - ((t.level as f32 - 1.0) * 3.0 * s) + lv as f32 * 6.0 * s;
        let pcol = if t.branch != TowerBranch::None { 0xFF8B_5CF6 } else { 0xFFF5_9E0B };
        canvas.fill_circle(px, cy + 5.0 * s, 2.4 * s, pcol, 1.0);
    }
}

fn draw_enemy(canvas: &mut Canvas, game: &Game, e: &Enemy, sx: f32, sy: f32) {
    let s = game.zoom * 1.48;
    let bob = e.bob_phase.sin().abs() * 3.2 * s;
    let (cx, cy_ground) = game.world_to_screen(e.x, e.y, e.z);
    let cx = cx + sx;
    let cy_ground = cy_ground + sy;
    canvas.fill_ellipse(cx, cy_ground + 1.0 * s, 9.0 * s, 4.5 * s, 0xFF1D_2D44, 0.25);

    let tint = |base: u32| {
        if e.hit_flash > 0.2 { 0xFFFF_FFFF } else if e.slow_timer > 0.0 { lerp_color(base, 0xFF7D_D3FC, 0.55) } else { base }
    };

    let head_y = match e.kind {
        EnemyKind::Bat => {
            let cy = cy_ground - 13.0 * s - bob;
            let wing = (e.bob_phase * 2.0).sin() * 5.0 * s;
            let c = tint(0xFF5B_21B6);
            canvas.fill_tri((cx, cy), (cx - 12.0 * s, cy - 3.0 * s + wing), (cx - 4.0 * s, cy + 4.0 * s), c, 1.0);
            canvas.fill_tri((cx, cy), (cx + 12.0 * s, cy - 3.0 * s + wing), (cx + 4.0 * s, cy + 4.0 * s), c, 1.0);
            canvas.fill_circle(cx, cy, 5.0 * s, tint(0xFF7C_3AED), 1.0);
            cy - 10.0 * s
        }
        EnemyKind::Beetle => {
            let cy = cy_ground - 6.0 * s - bob * 0.4;
            canvas.fill_ellipse(cx, cy, 9.0 * s, 6.5 * s, tint(0xFF33_4155), 1.0);
            canvas.fill_ellipse(cx, cy - 2.0 * s, 5.8 * s, 3.4 * s, tint(0xFF64_748B), 1.0);
            cy - 10.0 * s
        }
        EnemyKind::Imp => {
            let cy = cy_ground - 9.0 * s - bob;
            canvas.fill_circle(cx, cy, 6.5 * s, tint(0xFFEF_4444), 1.0);
            canvas.fill_tri((cx - 4.0 * s, cy - 4.0 * s), (cx - 7.0 * s, cy - 11.0 * s), (cx - 1.0 * s, cy - 6.0 * s), 0xFFF5_9E0B, 1.0);
            canvas.fill_tri((cx + 4.0 * s, cy - 4.0 * s), (cx + 7.0 * s, cy - 11.0 * s), (cx + 1.0 * s, cy - 6.0 * s), 0xFFF5_9E0B, 1.0);
            cy - 14.0 * s
        }
        EnemyKind::Knight => {
            let cy = cy_ground - 13.0 * s - bob * 0.5;
            canvas.fill_round_rect((cx - 7.0 * s) as i32, (cy - 5.0 * s) as i32, (14.0 * s) as i32, (15.0 * s) as i32, 3, tint(0xFF47_5569), 1.0);
            canvas.fill_circle(cx, cy - 9.0 * s, 5.5 * s, tint(0xFF94_A3B8), 1.0);
            canvas.fill_rect((cx - 3.0 * s) as i32, (cy - 10.0 * s) as i32, (6.0 * s) as i32, (2.2 * s) as i32, 0xFFEF_4444, 1.0);
            cy - 20.0 * s
        }
        EnemyKind::Dracula => {
            let cy = cy_ground - 18.0 * s - bob * 0.6;
            canvas.fill_tri((cx, cy - 8.0 * s), (cx - 16.0 * s, cy + 16.0 * s), (cx + 16.0 * s, cy + 16.0 * s), tint(0xFF31_2E81), 1.0);
            canvas.fill_rect((cx - 7.0 * s) as i32, (cy - 4.0 * s) as i32, (14.0 * s) as i32, (18.0 * s) as i32, tint(0xFF0F_172A), 1.0);
            canvas.fill_circle(cx, cy - 11.0 * s, 7.0 * s, tint(0xFFF1_F5F9), 1.0);
            canvas.fill_rect((cx - 4.0 * s) as i32, (cy - 13.0 * s) as i32, (8.0 * s) as i32, (2.5 * s) as i32, 0xFFE1_1D48, 1.0);
            cy - 25.0 * s
        }
    };

    if e.hp < e.max_hp || e.kind == EnemyKind::Dracula {
        let bw = if e.kind == EnemyKind::Dracula { 36 } else { 20 };
        let bx = cx as i32 - bw / 2;
        let by = head_y as i32 - 5;
        let ratio = (e.hp / e.max_hp).clamp(0.0, 1.0);
        canvas.fill_round_rect(bx, by, bw, 5, 2, 0xFF0F_172A, 0.85);
        canvas.fill_round_rect(bx + 1, by + 1, ((bw - 2) as f32 * ratio) as i32, 3, 1, 0xFFEF_4444, 1.0);
    }
}

fn draw_hud_pills(canvas: &mut Canvas, game: &Game) {
    let pill = |c: &mut Canvas, x: i32, y: i32, w: i32, label: &str, col: u32| {
        c.fill_round_rect(x + 2, y + 3, w, 42, 18, 0xFF0F_172A, 0.14);
        c.fill_round_rect(x, y, w, 42, 18, 0xFFFF_FFFF, 0.95);
        c.draw_text_centered(label, x as f32 + w as f32 * 0.5, y as f32 + 28.0, 19.5, true, col, false);
    };

    pill(canvas, 22, 18, 168, &format!("Wave {}/{}", game.wave, MAX_WAVES), 0xFF0F_172A);
    pill(canvas, 202, 18, 126, &format!("{}g", game.gold), 0xFFD9_7706);
    pill(canvas, 340, 18, 138, &format!("{} HP", game.keep_hp), 0xFF16_A34A);

    // Compact Biome + XP progress pill
    let bx = 22;
    let by = 68;
    let bw = 264;
    canvas.fill_round_rect(bx, by, bw, 28, 12, 0xFF0F_172A, 0.58);
    let xp_ratio = (game.xp as f32 / game.xp_next.max(1) as f32).clamp(0.0, 1.0);
    if xp_ratio > 0.02 {
        canvas.fill_round_rect(bx + 2, by + 2, ((bw - 4) as f32 * xp_ratio) as i32, 24, 10, 0xFF8B_5CF6, 0.92);
    }
    canvas.draw_text_centered(
        &format!("Lv {}  •  {}", game.run_level, game.biome().name()),
        bx as f32 + bw as f32 * 0.5,
        by as f32 + 19.5,
        15.0,
        true,
        0xFFFF_FFFF,
        false,
    );

    let sr = top_bar_speed_rect();
    canvas.fill_round_rect(sr.x, sr.y, sr.w, sr.h, 16, 0xFFFF_FFFF, 0.95);
    canvas.draw_text_centered(&format!("{}×", game.speed_mult), sr.x as f32 + sr.w as f32 * 0.5, sr.y as f32 + 28.0, 19.5, true, 0xFF0E_A5E9, false);

    let mr = top_bar_mute_rect();
    canvas.fill_round_rect(mr.x, mr.y, mr.w, mr.h, 16, 0xFFFF_FFFF, 0.95);
    canvas.draw_text_centered(if game.muted { "Mute" } else { "SFX" }, mr.x as f32 + mr.w as f32 * 0.5, mr.y as f32 + 28.0, 18.0, true, if game.muted { 0xFFEF_4444 } else { 0xFF33_4155 }, false);
}

fn draw_bottom_dock(canvas: &mut Canvas, game: &Game) {
    if let Some(id) = game.selected_tower {
        if let Some(t) = game.towers.iter().find(|t| t.id == id) {
            let ur = sel_upgrade_rect();
            let ucost = game.upgrade_cost(t);
            let can_up = t.level < 5 && game.gold >= ucost;
            canvas.fill_round_rect(ur.x, ur.y, ur.w, ur.h, 15, if can_up { 0xFF0E_A5E9 } else { 0xFF94_A3B8 }, 0.96);
            let ulabel = if t.level >= 5 { "Max Lv".into() } else if t.level == 2 { format!("Spec {}g", ucost) } else { format!("Up {}g", ucost) };
            canvas.draw_text_centered(&ulabel, ur.x as f32 + ur.w as f32 * 0.5, ur.y as f32 + 29.0, 18.0, true, 0xFFFF_FFFF, false);

            let sr = sel_sell_rect();
            let refund = (t.invested as f32 * 0.72) as i32;
            canvas.fill_round_rect(sr.x, sr.y, sr.w, sr.h, 15, 0xFFEF_4444, 0.95);
            canvas.draw_text_centered(&format!("Sell {}g", refund), sr.x as f32 + sr.w as f32 * 0.5, sr.y as f32 + 29.0, 18.0, true, 0xFFFF_FFFF, false);

            let tr = sel_target_rect();
            canvas.fill_round_rect(tr.x, tr.y, tr.w, tr.h, 15, 0xFFFF_FFFF, 0.96);
            canvas.draw_text_centered(t.target_mode.label(), tr.x as f32 + tr.w as f32 * 0.5, tr.y as f32 + 29.0, 17.5, true, 0xFF1E_293B, false);
        }
    }

    for (i, kind) in TowerKind::ALL.iter().enumerate() {
        let r = tower_btn_rect(i);
        let unlocked = game.unlocked_towers[i];
        let selected = game.selected_build == Some(*kind);
        let cost = game.tower_cost(*kind);

        canvas.fill_round_rect(r.x + 2, r.y + 4, r.w, r.h, 18, 0xFF0F_172A, 0.14);
        let bg = if !unlocked { 0xFFE2_E8F0 } else if selected { 0xFF0E_A5E9 } else { 0xFFFF_FFFF };
        let fg = if selected { 0xFFFF_FFFF } else if unlocked { 0xFF1E_293B } else { 0xFF94_A3B8 };
        canvas.fill_round_rect(r.x, r.y, r.w, r.h, 18, bg, 0.97);

        let icon_col = match kind {
            TowerKind::Ballista => 0xFF02_84C7,
            TowerKind::Mortar => 0xFF1E_3A5F,
            TowerKind::Prism => 0xFF93_33EA,
            TowerKind::Shredder => 0xFFD9_7706,
        };
        canvas.fill_circle(r.x as f32 + 30.0, r.y as f32 + 37.0, 15.0, if unlocked { icon_col } else { 0xFFCB_D5E1 }, 1.0);
        canvas.draw_text_centered(kind.hotkey(), r.x as f32 + 30.0, r.y as f32 + 43.5, 18.0, true, 0xFFFF_FFFF, false);

        canvas.draw_text(kind.name(), r.x as f32 + 54.0, r.y as f32 + 31.0, 15.5, true, fg, false);
        if unlocked {
            let cost_col = if selected { 0xFFFE_F08A } else if game.gold >= cost { 0xFFD9_7706 } else { 0xFFEF_4444 };
            canvas.draw_text(&format!("{}g", cost), r.x as f32 + 54.0, r.y as f32 + 56.0, 19.0, true, cost_col, false);
        } else {
            canvas.draw_text("Locked", r.x as f32 + 54.0, r.y as f32 + 54.0, 15.0, false, 0xFF94_A3B8, false);
        }
    }

    let wr = wave_btn_rect();
    if game.phase == Phase::Build {
        let preview = game.next_wave_summary();
        let pw = (canvas.text.measure(&preview, 15.0, true) + 26.0).round() as i32;
        let px = wr.x + wr.w - pw;
        canvas.fill_round_rect(px, wr.y - 36, pw, 28, 12, 0xFF0F_172A, 0.74);
        canvas.draw_text_centered(&preview, px as f32 + pw as f32 * 0.5, wr.y as f32 - 17.0, 15.0, true, 0xFFFF_FFFF, false);

        canvas.fill_round_rect(wr.x + 2, wr.y + 4, wr.w, wr.h, 20, 0xFF0F_172A, 0.22);
        canvas.fill_round_rect(wr.x, wr.y, wr.w, wr.h, 20, 0xFF16_A34A, 0.98);
        canvas.draw_text_centered("Next Wave", wr.x as f32 + wr.w as f32 * 0.5, wr.y as f32 + 40.0, 22.0, true, 0xFFFF_FFFF, false);
    } else {
        canvas.fill_round_rect(wr.x, wr.y, wr.w, wr.h, 20, 0xFF6D_28D9, 0.95);
        canvas.draw_text_centered(&format!("{} left", game.enemies.len()), wr.x as f32 + wr.w as f32 * 0.5, wr.y as f32 + 40.0, 22.0, true, 0xFFFF_FFFF, false);
    }
}

fn draw_card_overlay(canvas: &mut Canvas, game: &Game) {
    canvas.fill_rect(0, 0, canvas.w as i32, canvas.h as i32, 0xFF0F_172A, 0.44);
    canvas.draw_text_centered("Choose an Upgrade", canvas.w as f32 * 0.5, 156.0, 38.0, true, 0xFFFF_FFFF, true);
    canvas.draw_text_centered(&format!("+{} Shards earned this wave", 2 + game.lanes.len() / 2), canvas.w as f32 * 0.5, 194.0, 18.0, false, 0xFFE2_E8F0, false);

    let count = game.card_choices.len();
    for (i, c) in game.card_choices.iter().enumerate() {
        let r = card_rect(i, count);
        canvas.fill_round_rect(r.x + 4, r.y + 8, r.w, r.h, 22, 0xFF0F_172A, 0.28);
        canvas.fill_round_rect(r.x, r.y, r.w, r.h, 22, 0xFFFF_FFFF, 0.98);
        canvas.fill_round_rect(r.x, r.y, r.w, 16, 8, c.accent, 1.0);
        canvas.draw_text_centered(&format!("{}", i + 1), r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 62.0, 26.0, true, c.accent, false);
        canvas.draw_text_centered(c.title, r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 126.0, 24.0, true, 0xFF0F_172A, false);
        canvas.draw_text_centered(c.subtitle, r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 158.0, 16.5, false, 0xFF64_748B, false);
        canvas.fill_round_rect(r.x + 26, r.y + 196, r.w - 52, 58, 14, 0xFFF1_F5F9, 1.0);
        canvas.draw_text_centered(c.stat_line, r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 232.0, 18.0, true, 0xFF1E_293B, false);
    }
}

fn draw_expand_overlay(canvas: &mut Canvas, game: &Game) {
    canvas.fill_rect(0, 0, canvas.w as i32, canvas.h as i32, 0xFF0F_172A, 0.44);
    canvas.draw_text_centered("Expand the Path", canvas.w as f32 * 0.5, 156.0, 38.0, true, 0xFFFF_FFFF, true);
    let count = game.expand_choices.len();
    for (i, ch) in game.expand_choices.iter().enumerate() {
        let r = card_rect(i, count);
        let accent = if ch.split { 0xFF7C_3AED } else { 0xFF0E_A5E9 };
        canvas.fill_round_rect(r.x + 4, r.y + 8, r.w, r.h, 22, 0xFF0F_172A, 0.28);
        canvas.fill_round_rect(r.x, r.y, r.w, r.h, 22, 0xFFFF_FFFF, 0.98);
        canvas.fill_round_rect(r.x, r.y, r.w, 16, 8, accent, 1.0);
        canvas.draw_text_centered(&format!("{}", i + 1), r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 62.0, 26.0, true, accent, false);
        canvas.draw_text_centered(&ch.label, r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 128.0, 24.0, true, 0xFF0F_172A, false);
        canvas.fill_round_rect(r.x + 26, r.y + 196, r.w - 52, 58, 14, 0xFFF1_F5F9, 1.0);
        canvas.draw_text_centered(&ch.detail, r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 232.0, 17.5, true, 0xFF1E_293B, false);
    }
}

fn draw_branch_overlay(canvas: &mut Canvas, game: &Game) {
    let kind = game.branch_tower_id
        .and_then(|id| game.towers.iter().find(|t| t.id == id))
        .map(|t| t.kind)
        .unwrap_or(TowerKind::Ballista);
    canvas.fill_rect(0, 0, canvas.w as i32, canvas.h as i32, 0xFF0F_172A, 0.48);
    canvas.draw_text_centered("Lv 3 Specialization", canvas.w as f32 * 0.5, 184.0, 38.0, true, 0xFFFF_FFFF, true);
    for (i, br) in [TowerBranch::A, TowerBranch::B].iter().enumerate() {
        let r = branch_rect(i);
        let accent = if i == 0 { 0xFF0E_A5E9 } else { 0xFF8B_5CF6 };
        canvas.fill_round_rect(r.x, r.y, r.w, r.h, 22, 0xFFFF_FFFF, 0.98);
        canvas.fill_round_rect(r.x, r.y, r.w, 16, 8, accent, 1.0);
        canvas.draw_text_centered(&format!("Path {}", i + 1), r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 64.0, 18.0, true, accent, false);
        canvas.draw_text_centered(br.label(kind), r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 122.0, 28.0, true, 0xFF0F_172A, false);
        canvas.draw_text_centered(br.desc(kind), r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 178.0, 18.5, false, 0xFF47_5569, false);
    }
}

fn draw_tech_tree_overlay(canvas: &mut Canvas, game: &Game) {
    canvas.fill_rect(0, 0, canvas.w as i32, canvas.h as i32, 0xFF0F_172A, 0.58);
    canvas.draw_text_centered("Permanent Upgrades", canvas.w as f32 * 0.5, 102.0, 40.0, true, 0xFFFF_FFFF, true);
    canvas.draw_text_centered(&format!("{} Shards available   •   Best Wave {}", game.meta.shards, game.meta.best_wave), canvas.w as f32 * 0.5, 148.0, 20.0, false, 0xFF93_C5FD, false);

    for (i, node) in MetaNode::ALL.iter().enumerate() {
        let r = tech_node_rect(i);
        let rank = game.meta.rank(*node);
        let cost = game.meta.cost(*node);
        let can_buy = rank < 5 && game.meta.shards >= cost;
        canvas.fill_round_rect(r.x, r.y, r.w, r.h, 20, 0xFFFF_FFFF, 0.97);
        canvas.fill_round_rect(r.x, r.y, 10, r.h, 5, node.accent(), 1.0);
        canvas.draw_text(node.name(), r.x as f32 + 28.0, r.y as f32 + 44.0, 22.0, true, 0xFF0F_172A, false);
        canvas.draw_text(node.desc(), r.x as f32 + 28.0, r.y as f32 + 74.0, 16.5, false, 0xFF64_748B, false);

        for p in 0..5 {
            let col = if p < rank { node.accent() } else { 0xFFE2_E8F0 };
            canvas.fill_round_rect(r.x + 28 + (p as i32) * 26, r.y + 98, 20, 13, 5, col, 1.0);
        }

        let label = if rank >= 5 { "MAX".into() } else { format!("{} Shards", cost) };
        canvas.fill_round_rect(r.x + r.w - 118, r.y + 88, 100, 38, 12, if can_buy { node.accent() } else { 0xFFCB_D5E1 }, 1.0);
        canvas.draw_text_centered(&label, r.x as f32 + r.w as f32 - 68.0, r.y as f32 + 113.0, 15.0, true, 0xFFFF_FFFF, false);
    }

    let br = tech_back_rect();
    canvas.fill_round_rect(br.x, br.y, br.w, br.h, 20, 0xFF0E_A5E9, 0.98);
    canvas.draw_text_centered("Back", br.x as f32 + br.w as f32 * 0.5, br.y as f32 + 39.0, 22.0, true, 0xFFFF_FFFF, false);
}

fn draw_title_overlay(canvas: &mut Canvas, game: &Game) {
    canvas.draw_text_centered("Cube Tower", canvas.w as f32 * 0.5, 126.0, 74.0, true, 0xFF0F_172A, true);
    canvas.draw_text_centered(
        &format!("Best Wave {}   •   {} Shards", game.meta.best_wave, game.meta.shards),
        canvas.w as f32 * 0.5,
        172.0,
        20.0,
        true,
        0xFF33_4155,
        false,
    );
    let r = title_play_rect();
    canvas.fill_round_rect(r.x + 2, r.y + 5, r.w, r.h, 22, 0xFF0F_172A, 0.22);
    canvas.fill_round_rect(r.x, r.y, r.w, r.h, 22, 0xFF0E_A5E9, 0.98);
    canvas.draw_text_centered("Play", r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 43.0, 26.0, true, 0xFFFF_FFFF, false);

    let tr = title_tech_rect();
    canvas.fill_round_rect(tr.x + 2, tr.y + 5, tr.w, tr.h, 22, 0xFF0F_172A, 0.16);
    canvas.fill_round_rect(tr.x, tr.y, tr.w, tr.h, 22, 0xFFFF_FFFF, 0.96);
    canvas.draw_text_centered("Upgrades", tr.x as f32 + tr.w as f32 * 0.5, tr.y as f32 + 43.0, 24.0, true, 0xFF0F_172A, false);
}

fn draw_end_overlay(canvas: &mut Canvas, game: &Game, victory: bool) {
    canvas.fill_rect(0, 0, canvas.w as i32, canvas.h as i32, 0xFF0F_172A, 0.54);
    let title = if victory { "Victory" } else { "Run Over" };
    let col = if victory { 0xFF86_EFAC } else { 0xFFFD_A4AF };
    canvas.draw_text_centered(title, canvas.w as f32 * 0.5, 250.0, 64.0, true, col, true);
    canvas.draw_text_centered(
        &format!("Wave {}  •  {} Kills  •  +{} Shards", game.wave, game.kills, game.run_shards),
        canvas.w as f32 * 0.5,
        330.0,
        24.0,
        false,
        0xFFFF_FFFF,
        true,
    );
    let r = end_retry_rect();
    canvas.fill_round_rect(r.x, r.y, r.w, r.h, 20, 0xFF0E_A5E9, 0.98);
    canvas.draw_text_centered("Play Again", r.x as f32 + r.w as f32 * 0.5, r.y as f32 + 41.0, 22.0, true, 0xFFFF_FFFF, false);

    let tr = end_tech_rect();
    canvas.fill_round_rect(tr.x, tr.y, tr.w, tr.h, 20, 0xFFFF_FFFF, 0.96);
    canvas.draw_text_centered("Upgrades", tr.x as f32 + tr.w as f32 * 0.5, tr.y as f32 + 41.0, 22.0, true, 0xFF0F_172A, false);
}
