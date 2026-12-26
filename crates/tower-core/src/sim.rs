use std::collections::HashMap;

use crate::math3d::{ray_aabb, Camera3D, Vec3};
use crate::meta::{MetaNode, MetaSave};
use crate::rng::Rng;
use crate::types::*;

pub fn tile_top_y(height: i32) -> f32 {
    0.45 + (height as f32) * 0.42
}

pub const SCREEN_W: usize = 1920;
pub const SCREEN_H: usize = 1080;
pub const TILE_W: f32 = 122.0;
pub const TILE_H: f32 = 61.0;
pub const ELEV_PX: f32 = 30.0;
pub const MAX_WAVES: u32 = 20;

const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

pub struct Game {
    pub rng: Rng,
    pub phase: Phase,
    pub time: f32,

    pub view_w: usize,
    pub view_h: usize,

    pub camera: Camera3D,
    pub cam_x: f32,
    pub cam_y: f32,
    pub zoom: f32,
    pub shake: f32,

    pub tiles: HashMap<GridPos, Tile>,
    pub lanes: Vec<Lane>,
    pub towers: Vec<Tower>,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub particles: Vec<Particle>,
    pub floats: Vec<FloatText>,
    pub shockwaves: Vec<Shockwave>,
    pub sfx_queue: Vec<Sfx>,

    pub wave: u32,
    pub gold: i32,
    pub keep_hp: i32,
    pub keep_max_hp: i32,
    pub score: u32,
    pub kills: u32,
    pub speed_mult: u32,
    pub muted: bool,

    // Progression: in-run XP/level + persistent meta-save
    pub xp: u32,
    pub xp_next: u32,
    pub run_level: u32,
    pub run_shards: u32,
    pub meta: MetaSave,
    pub branch_tower_id: Option<u32>,
    pub prev_phase: Phase,

    pub unlocked_towers: [bool; 4],
    pub mods: Modifiers,
    pub card_choices: Vec<Card>,
    pub expand_choices: Vec<ExpandChoice>,

    pub selected_build: Option<TowerKind>,
    pub selected_tower: Option<u32>,
    pub hover_tile: Option<GridPos>,
    pub use_external_ui: bool,

    // Spawn queue: (lane_index, enemy_kind, delay_until_next)
    spawn_queue: Vec<(usize, EnemyKind, f32)>,
    spawn_timer: f32,
    next_id: u32,

    // The Cube character state atop the central Frost Keep (0, 0)
    pub cube_bob: f32,
    pub cube_hop: f32,
    pub cube_angle: f32,
    pub cube_cooldown: f32,
    pub cube_flash: f32,
    pub cube_quip: String,
    pub cube_quip_timer: f32,
    pub cube_hurt_timer: f32,
    quip_idx: usize,
}

const CUBE_QUIPS: [&str; 12] = [
    "UM... DID ASHTON SEND BATS?",
    "THE CUBE IS JUST CHILL.",
    "UH, YEAH. HIGH GROUND.",
    "PROTECTING THE HAT PHOTO.",
    "NOT A STAGE LAMP, BRO.",
    "THE CUBE DOESN'T MELT.",
    "MORE FORKS, MORE GOLD.",
    "COOL. LITERALLY.",
    "PRANK'D ENDED IN 2006.",
    "ICE SHARDS GO BRRR.",
    "UM, NICE CAPE, DRACULA.",
    "KEEP IT frosty, UH, YEAH.",
];

// Responsive layout rects (shared by simulation hit-testing and renderer)
// Scales seamlessly across 540p, 720p, and 1080p in both Landscape & Portrait!
impl Game {
    pub fn is_portrait(&self) -> bool {
        self.view_h > self.view_w
    }

    /// Scale factor relative to 1080p reference (1.0 at 1080p, 0.667 at 720p, 0.5 at 540p).
    pub fn ui_scale(&self) -> f32 {
        (self.view_w.min(self.view_h) as f32) / 1080.0
    }

    pub fn logical_w(&self) -> f32 {
        self.view_w as f32 / self.ui_scale()
    }

    pub fn logical_h(&self) -> f32 {
        self.view_h as f32 / self.ui_scale()
    }

    fn sc_rect(&self, x: i32, y: i32, w: i32, h: i32) -> Rect {
        let s = self.ui_scale();
        Rect::new(
            (x as f32 * s).round() as i32,
            (y as f32 * s).round() as i32,
            (w as f32 * s).round() as i32,
            (h as f32 * s).round() as i32,
        )
    }

    pub fn set_viewport(&mut self, w: usize, h: usize) {
        let w = w.max(320);
        let h = h.max(320);
        if self.view_w != w || self.view_h != h {
            self.view_w = w;
            self.view_h = h;
            let s = self.ui_scale();
            if self.is_portrait() {
                self.cam_x = -20.0 * s;
                self.cam_y = -110.0 * s;
                self.zoom = 0.92;
                self.camera.distance = self.camera.distance.max(16.8);
            } else {
                self.cam_x = -36.0 * s;
                self.cam_y = -100.0 * s;
                self.zoom = 1.15;
            }
        }
    }

    pub fn top_bar_speed_rect(&self) -> Rect {
        let vw = self.logical_w().round() as i32;
        if self.is_portrait() {
            self.sc_rect(vw - 246, 102, 104, 58)
        } else {
            self.sc_rect(vw - 260, 26, 108, 60)
        }
    }

    pub fn top_bar_mute_rect(&self) -> Rect {
        let vw = self.logical_w().round() as i32;
        if self.is_portrait() {
            self.sc_rect(vw - 128, 102, 104, 58)
        } else {
            self.sc_rect(vw - 136, 26, 108, 60)
        }
    }

    pub fn wave_btn_rect(&self) -> Rect {
        let vw = self.logical_w().round() as i32;
        let vh = self.logical_h().round() as i32;
        if self.is_portrait() {
            self.sc_rect(28, vh - 126, vw - 56, 98)
        } else {
            self.sc_rect(vw - 344, vh - 124, 312, 92)
        }
    }

    pub fn tower_btn_rect(&self, idx: usize) -> Rect {
        let vw = self.logical_w().round() as i32;
        let vh = self.logical_h().round() as i32;
        if self.is_portrait() {
            let col = (idx % 2) as i32;
            let row = (idx / 2) as i32;
            let gap = 18;
            let w = (vw - 56 - gap) / 2;
            let h = 112;
            let y0 = vh - 126 - 24 - 2 * h - gap;
            self.sc_rect(28 + col * (w + gap), y0 + row * (h + gap), w, h)
        } else {
            let w = 248;
            let gap = 20;
            let total = 4 * w + 3 * gap;
            let start_x = (vw - total) / 2 - 104;
            self.sc_rect(start_x + (idx as i32) * (w + gap), vh - 138, w, 108)
        }
    }

    pub fn sel_upgrade_rect(&self) -> Rect {
        let vw = self.logical_w().round() as i32;
        let vh = self.logical_h().round() as i32;
        if self.is_portrait() {
            let gap = 14;
            let w = (vw - 56 - 2 * gap) / 3;
            self.sc_rect(28, vh - 468, w, 74)
        } else {
            self.sc_rect(520, vh - 224, 248, 64)
        }
    }

    pub fn sel_sell_rect(&self) -> Rect {
        let vw = self.logical_w().round() as i32;
        let vh = self.logical_h().round() as i32;
        if self.is_portrait() {
            let gap = 14;
            let w = (vw - 56 - 2 * gap) / 3;
            self.sc_rect(28 + w + gap, vh - 468, w, 74)
        } else {
            self.sc_rect(788, vh - 224, 224, 64)
        }
    }

    pub fn sel_target_rect(&self) -> Rect {
        let vw = self.logical_w().round() as i32;
        let vh = self.logical_h().round() as i32;
        if self.is_portrait() {
            let gap = 14;
            let w = (vw - 56 - 2 * gap) / 3;
            self.sc_rect(28 + 2 * (w + gap), vh - 468, w, 74)
        } else {
            self.sc_rect(1032, vh - 224, 248, 64)
        }
    }

    pub fn card_rect(&self, idx: usize, count: usize) -> Rect {
        let vw = self.logical_w().round() as i32;
        if self.is_portrait() {
            let w = vw - 96;
            let h = 290;
            let gap = 32;
            let y0 = 420;
            self.sc_rect(48, y0 + (idx as i32) * (h + gap), w, h)
        } else {
            let w = 456;
            let h = 456;
            let gap = 46;
            let total = (count as i32) * w + (count.saturating_sub(1) as i32) * gap;
            let start_x = (vw - total) / 2;
            self.sc_rect(start_x + (idx as i32) * (w + gap), 330, w, h)
        }
    }

    pub fn title_play_rect(&self) -> Rect {
        let vw = self.logical_w().round() as i32;
        let vh = self.logical_h().round() as i32;
        if self.is_portrait() {
            self.sc_rect(80, vh - 330, vw - 160, 110)
        } else {
            self.sc_rect((vw - 680) / 2, 814, 324, 98)
        }
    }

    pub fn title_tech_rect(&self) -> Rect {
        let vw = self.logical_w().round() as i32;
        let vh = self.logical_h().round() as i32;
        if self.is_portrait() {
            self.sc_rect(80, vh - 196, vw - 160, 100)
        } else {
            self.sc_rect((vw - 680) / 2 + 356, 814, 324, 98)
        }
    }

    pub fn tech_node_rect(&self, idx: usize) -> Rect {
        let vw = self.logical_w().round() as i32;
        if self.is_portrait() {
            let col = (idx % 2) as i32;
            let row = (idx / 2) as i32;
            let gx = 24;
            let gy = 24;
            let w = (vw - 64 - gx) / 2;
            let h = 260;
            self.sc_rect(32 + col * (w + gx), 340 + row * (h + gy), w, h)
        } else {
            let col = (idx % 3) as i32;
            let row = (idx / 3) as i32;
            let w = 476;
            let h = 224;
            let gx = 36;
            let gy = 36;
            let start_x = (vw - (3 * w + 2 * gx)) / 2;
            self.sc_rect(start_x + col * (w + gx), 290 + row * (h + gy), w, h)
        }
    }

    pub fn tech_back_rect(&self) -> Rect {
        let vw = self.logical_w().round() as i32;
        let vh = self.logical_h().round() as i32;
        if self.is_portrait() {
            self.sc_rect(80, vh - 170, vw - 160, 102)
        } else {
            self.sc_rect((vw - 350) / 2, 864, 350, 88)
        }
    }

    pub fn branch_rect(&self, idx: usize) -> Rect {
        let vw = self.logical_w().round() as i32;
        if self.is_portrait() {
            let w = vw - 96;
            let h = 340;
            let gap = 42;
            self.sc_rect(48, 490 + (idx as i32) * (h + gap), w, h)
        } else {
            let w = 528;
            let h = 380;
            let gap = 64;
            let start_x = (vw - (2 * w + gap)) / 2;
            self.sc_rect(start_x + (idx as i32) * (w + gap), 368, w, h)
        }
    }

    pub fn end_retry_rect(&self) -> Rect {
        let vw = self.logical_w().round() as i32;
        let vh = self.logical_h().round() as i32;
        if self.is_portrait() {
            self.sc_rect(80, vh - 350, vw - 160, 106)
        } else {
            self.sc_rect((vw - 720) / 2, 704, 342, 96)
        }
    }

    pub fn end_tech_rect(&self) -> Rect {
        let vw = self.logical_w().round() as i32;
        let vh = self.logical_h().round() as i32;
        if self.is_portrait() {
            self.sc_rect(80, vh - 216, vw - 160, 100)
        } else {
            self.sc_rect((vw - 720) / 2 + 378, 704, 342, 96)
        }
    }
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut g = Self {
            rng: Rng::new(seed),
            phase: Phase::Title,
            time: 0.0,
            view_w: SCREEN_W,
            view_h: SCREEN_H,
            camera: Camera3D::default(),
            cam_x: -36.0,
            cam_y: -100.0,
            zoom: 1.15,
            shake: 0.0,
            tiles: HashMap::new(),
            lanes: Vec::new(),
            towers: Vec::new(),
            enemies: Vec::new(),
            projectiles: Vec::new(),
            particles: Vec::new(),
            floats: Vec::new(),
            shockwaves: Vec::new(),
            sfx_queue: Vec::new(),
            wave: 0,
            gold: 200,
            keep_hp: 100,
            keep_max_hp: 100,
            score: 0,
            kills: 0,
            speed_mult: 1,
            muted: false,
            xp: 0,
            xp_next: 60,
            run_level: 1,
            run_shards: 0,
            meta: MetaSave::load(),
            branch_tower_id: None,
            prev_phase: Phase::Build,
            unlocked_towers: [true, false, false, false],
            mods: Modifiers::default(),
            card_choices: Vec::new(),
            expand_choices: Vec::new(),
            selected_build: Some(TowerKind::Ballista),
            selected_tower: None,
            hover_tile: None,
            use_external_ui: false,
            spawn_queue: Vec::new(),
            spawn_timer: 0.0,
            next_id: 1,
            cube_bob: 0.0,
            cube_hop: 0.0,
            cube_angle: 0.6,
            cube_cooldown: 0.4,
            cube_flash: 0.0,
            cube_quip: "UM... HI. PROTECT THE CUBE.".to_string(),
            cube_quip_timer: 4.5,
            cube_hurt_timer: 0.0,
            quip_idx: 0,
        };
        g.reset_world();
        g.phase = Phase::Title;
        g
    }

    pub fn start_new_run(&mut self) {
        let seed = self.rng.next_u64() ^ 0xCAFE_BABE_1337_0042;
        self.rng = Rng::new(seed);
        self.reset_world();
        self.phase = Phase::Build;
        self.say_quip("UM... BUILD SOME TOWERS, UH, YEAH.");
        self.sfx_queue.push(Sfx::Expand);
    }

    fn reset_world(&mut self) {
        self.tiles.clear();
        self.lanes.clear();
        self.towers.clear();
        self.enemies.clear();
        self.projectiles.clear();
        self.particles.clear();
        self.floats.clear();
        self.shockwaves.clear();
        self.spawn_queue.clear();
        self.card_choices.clear();
        self.expand_choices.clear();

        self.wave = 0;
        self.gold = 130 + (self.meta.up_gold as i32) * 30;
        self.keep_max_hp = 100 + (self.meta.up_hp as i32) * 20;
        self.keep_hp = self.keep_max_hp;
        self.score = 0;
        self.kills = 0;
        self.xp = 0;
        self.xp_next = 75;
        self.run_level = 1;
        self.run_shards = 0;
        self.branch_tower_id = None;
        self.speed_mult = 1;
        self.unlocked_towers = [true, false, false, false];
        self.mods = Modifiers::default();
        self.mods.elev_bonus = 0.275; // +27.5%/tier -> +55% dmg at Height 2!
        self.mods.dmg_mult += self.meta.up_damage as f32 * 0.10;
        self.mods.cube_rate += self.meta.up_cube as f32 * 0.20;
        self.selected_build = Some(TowerKind::Ballista);
        self.selected_tower = None;
        self.hover_tile = None;
        self.spawn_timer = 0.0;
        self.next_id = 1;
        self.camera = Camera3D {
            target: Vec3::new(1.6, 0.45, 0.6),
            yaw: 0.7854,
            pitch: 0.74,
            distance: if self.is_portrait() { 17.2 } else { 13.0 },
            fov_y: 0.64,
        };
        if self.is_portrait() {
            self.cam_x = -20.0;
            self.cam_y = -110.0;
            self.zoom = 0.92;
        } else {
            self.cam_x = -36.0;
            self.cam_y = -100.0;
            self.zoom = 1.15;
        }
        self.shake = 0.0;
        self.cube_hop = 0.0;
        self.cube_angle = 0.52;
        self.cube_cooldown = 0.5;
        self.cube_flash = 0.0;
        self.cube_hurt_timer = 0.0;

        // Central Frost Keep where The Cube sits
        self.tiles.insert(
            GridPos::new(0, 0),
            Tile {
                kind: TileKind::Keep,
                height: 3,
                variant: 0,
            },
        );

        // Build initial 5-tile path going out +X / +Y
        let initial_path = [
            GridPos::new(1, 0),
            GridPos::new(2, 0),
            GridPos::new(3, 0),
            GridPos::new(3, 1),
            GridPos::new(4, 1),
        ];
        for (i, p) in initial_path.iter().enumerate() {
            let h = if i < 2 { 1 } else { 0 };
            self.tiles.insert(
                *p,
                Tile {
                    kind: if i + 1 == initial_path.len() {
                        TileKind::Portal
                    } else {
                        TileKind::Path
                    },
                    height: h,
                    variant: (self.rng.next_u64() & 3) as u8,
                },
            );
        }

        // Lane ordered from Portal -> Keep
        let mut path: Vec<GridPos> = initial_path.iter().rev().copied().collect();
        path.push(GridPos::new(0, 0));
        self.lanes.push(Lane {
            path,
            split_from: None,
        });

        // Reveal surrounding grass, high ground, crystals, and pines
        for x in -2..=6 {
            for y in -2..=3 {
                let p = GridPos::new(x, y);
                if p.dist_sq(GridPos::new(0, 0)) <= 20 || p.dist_sq(GridPos::new(3, 1)) <= 7 {
                    self.reveal_tile_if_empty(p);
                }
            }
        }
        // Guarantee a couple of juicy high-ground spots next to the initial lane
        for hp in [
            GridPos::new(2, -1),
            GridPos::new(2, 1),
            GridPos::new(1, 1),
        ] {
            if let Some(t) = self.tiles.get_mut(&hp) {
                if t.kind == TileKind::Grass || t.kind == TileKind::Pine {
                    t.kind = TileKind::Grass;
                    t.height = 2;
                }
            }
        }
    }

    fn reveal_tile_if_empty(&mut self, p: GridPos) {
        if self.tiles.contains_key(&p) {
            return;
        }
        let dist = ((p.x * p.x + p.y * p.y) as f32).sqrt();
        let roll = self.rng.next_f32();
        let height = if roll < 0.20 {
            2
        } else if roll < 0.52 {
            1
        } else {
            0
        };
        let deco = self.rng.next_f32();
        let kind = if dist >= 2.2 && deco < 0.06 {
            TileKind::Crystal
        } else if dist >= 2.2 && deco < 0.14 && height <= 1 {
            TileKind::Pine
        } else {
            TileKind::Grass
        };
        self.tiles.insert(
            p,
            Tile {
                kind,
                height,
                variant: (self.rng.next_u64() & 3) as u8,
            },
        );
    }

    pub fn say_quip(&mut self, text: impl Into<String>) {
        self.cube_quip = text.into();
        self.cube_quip_timer = 4.0;
        self.sfx_queue.push(Sfx::CubeQuip);
    }

    fn say_random_quip(&mut self) {
        let q = CUBE_QUIPS[self.quip_idx % CUBE_QUIPS.len()];
        self.quip_idx += 1;
        self.say_quip(q);
    }

    pub fn world_to_screen(&self, wx: f32, wy: f32, wz: f32) -> (f32, f32) {
        let u = self.ui_scale();
        let hw = TILE_W * 0.5 * self.zoom * u;
        let hh = TILE_H * 0.5 * self.zoom * u;
        let sx = (wx - wy) * hw + (self.view_w as f32 * 0.5) + self.cam_x;
        let cy_anchor = if self.is_portrait() { 0.43 } else { 0.48 };
        let sy = (wx + wy) * hh - wz * ELEV_PX * self.zoom * u + (self.view_h as f32 * cy_anchor) + self.cam_y;
        (sx, sy)
    }

    pub fn tile_top_diamond(&self, p: GridPos, height: i32) -> [(f32, f32); 4] {
        let u = self.ui_scale();
        let (cx, cy) = self.world_to_screen(p.x as f32, p.y as f32, height as f32);
        let hw = TILE_W * 0.5 * self.zoom * u;
        let hh = TILE_H * 0.5 * self.zoom * u;
        [(cx, cy - hh), (cx + hw, cy), (cx, cy + hh), (cx - hw, cy)]
    }

    pub fn pick_tile(&self, mx: f32, my: f32) -> Option<GridPos> {
        let (orig, dir) = self.camera.screen_ray(
            mx,
            my,
            self.view_w.max(1) as f32,
            self.view_h.max(1) as f32,
        );
        let mut best: Option<(GridPos, f32)> = None;
        for (p, tile) in &self.tiles {
            let top_y = tile_top_y(tile.height);
            let min = Vec3::new(p.x as f32 - 0.5, -0.45, p.y as f32 - 0.5);
            let max = Vec3::new(p.x as f32 + 0.5, top_y, p.y as f32 + 0.5);
            if let Some(t) = ray_aabb(orig, dir, min, max) {
                if best.map(|b| t < b.1).unwrap_or(true) {
                    best = Some((*p, t));
                }
            }
        }
        best.map(|b| b.0)
    }

    pub fn take_sfx(&mut self) -> Vec<Sfx> {
        std::mem::take(&mut self.sfx_queue)
    }

    pub fn biome(&self) -> Biome {
        Biome::for_wave(self.wave)
    }

    pub fn next_wave_summary(&self) -> String {
        let nw = self.wave + 1;
        let total = 6 + nw as usize * 3;
        if nw % 10 == 0 {
            format!("Wave {}  •  {} foes + Dracula", nw, total.saturating_sub(1))
        } else if nw >= 7 {
            format!("Wave {}  •  {} foes (Knights)", nw, total)
        } else if nw >= 4 {
            format!("Wave {}  •  {} foes (Imps)", nw, total)
        } else if nw >= 2 {
            format!("Wave {}  •  {} foes (Beetles)", nw, total)
        } else {
            format!("Wave {}  •  {} Bats", nw, total)
        }
    }

    pub fn tower_cost(&self, kind: TowerKind) -> i32 {
        let built = self.towers.iter().filter(|t| t.kind == kind).count() as i32;
        let raw = kind.base_cost() + built * 15;
        let mult = (1.0 - self.meta.up_discount as f32 * 0.06).clamp(0.65, 1.0);
        (raw as f32 * mult).round() as i32
    }

    pub fn tower_range(&self, kind: TowerKind, height: i32, level: u32) -> f32 {
        let base = kind.base_range() + self.mods.range_bonus + (level as f32 - 1.0) * 0.26;
        let elev = (height.max(0) as f32) * 0.45;
        base + elev
    }

    pub fn tower_range_for(&self, t: &Tower) -> f32 {
        let mut r = self.tower_range(t.kind, t.height, t.level);
        if t.kind == TowerKind::Ballista && t.branch == TowerBranch::B {
            r += 1.2;
        }
        r
    }

    pub fn tower_damage(&self, kind: TowerKind, height: i32, level: u32) -> f32 {
        let mut dmg = kind.base_damage() * (1.0 + (level as f32 - 1.0) * 0.48);
        dmg *= self.mods.dmg_mult;
        if kind == TowerKind::Ballista {
            dmg *= self.mods.ballista_dmg;
        }
        dmg *= 1.0 + (height.max(0) as f32) * self.mods.elev_bonus;
        dmg
    }

    pub fn tower_damage_for(&self, t: &Tower) -> f32 {
        let mut dmg = self.tower_damage(t.kind, t.height, t.level);
        match (t.kind, t.branch) {
            (TowerKind::Ballista, TowerBranch::B) => dmg *= 1.55,
            (TowerKind::Mortar, TowerBranch::B) => dmg *= 1.65,
            (TowerKind::Prism, TowerBranch::A) => dmg *= 1.55,
            _ => {}
        }
        dmg
    }

    pub fn tower_cooldown(&self, kind: TowerKind, level: u32) -> f32 {
        let base = kind.base_cooldown() / (1.0 + (level as f32 - 1.0) * 0.14);
        (base / self.mods.rate_mult).max(0.12)
    }

    pub fn tower_cooldown_for(&self, t: &Tower) -> f32 {
        let mut cd = self.tower_cooldown(t.kind, t.level);
        match (t.kind, t.branch) {
            (TowerKind::Ballista, TowerBranch::A) => cd /= 1.60,
            (TowerKind::Shredder, TowerBranch::A) => cd /= 1.45,
            _ => {}
        }
        cd.max(0.10)
    }

    pub fn upgrade_cost(&self, tower: &Tower) -> i32 {
        (tower.kind.base_cost() as f32 * (0.85 * tower.level as f32)) as i32
    }

    pub fn update(&mut self, dt_raw: f32, input: &InputState) {
        let dt_ui = dt_raw.min(0.05);
        self.time += dt_ui;
        self.cube_bob = (self.time * 3.2).sin();
        self.cube_hop = (self.cube_hop - dt_ui * 5.5).max(0.0);
        self.cube_flash = (self.cube_flash - dt_ui * 4.0).max(0.0);
        self.cube_hurt_timer = (self.cube_hurt_timer - dt_ui * 3.0).max(0.0);
        self.shake = (self.shake - dt_ui * 24.0).max(0.0);

        if self.cube_quip_timer > 0.0 {
            self.cube_quip_timer = (self.cube_quip_timer - dt_ui).max(0.0);
        }

        // True 3D perspective camera controls (pan relative to camera yaw, orbit, pitch, zoom)
        if self.phase == Phase::Title {
            self.camera.yaw = 0.7854 + (self.time * 0.16).sin() * 0.28;
        } else {
            self.camera.yaw += input.orbit_delta;
            self.camera.pitch = (self.camera.pitch + input.pitch_delta).clamp(0.40, 1.22);

            // Forward & right vectors on XZ ground plane
            let fwd_x = -self.camera.yaw.cos();
            let fwd_z = -self.camera.yaw.sin();
            let right_x = -fwd_z;
            let right_z = fwd_x;

            let key_speed = 7.5 * dt_ui * (self.camera.distance / 13.0);
            let kx = input.pan_x;
            let ky = -input.pan_y;
            self.camera.target.x += (right_x * kx + fwd_x * ky) * key_speed;
            self.camera.target.z += (right_z * kx + fwd_z * ky) * key_speed;

            if input.right_down {
                let drag_scale = (self.camera.distance / (self.view_h.max(320) as f32)) * 1.35;
                let dx = -input.drag_dx * drag_scale;
                let dy = input.drag_dy * drag_scale;
                self.camera.target.x += right_x * dx + fwd_x * dy;
                self.camera.target.z += right_z * dx + fwd_z * dy;
            }
            if input.scroll.abs() > 0.005 {
                self.camera.distance = (self.camera.distance - input.scroll * 1.15).clamp(6.2, 27.0);
            }
            self.camera.target.x = self.camera.target.x.clamp(-24.0, 24.0);
            self.camera.target.z = self.camera.target.z.clamp(-24.0, 24.0);

            if input.key_center {
                self.camera.target = Vec3::new(1.6, 0.45, 0.6);
                self.camera.yaw = 0.7854;
                self.camera.pitch = 0.74;
                self.camera.distance = if self.is_portrait() { 17.2 } else { 13.0 };
            }
        }

        if input.key_speed {
            self.cycle_speed();
        }
        if input.key_restart && matches!(self.phase, Phase::GameOver | Phase::Victory) {
            self.start_new_run();
            return;
        }

        // Top bar clicks (only when using legacy internal 2D rects)
        if input.left_click && !self.use_external_ui && self.phase != Phase::Title {
            if self.top_bar_speed_rect().contains(input.mouse_x, input.mouse_y) {
                self.cycle_speed();
                return;
            }
            if self.top_bar_mute_rect().contains(input.mouse_x, input.mouse_y) {
                self.muted = !self.muted;
                return;
            }
        }

        match self.phase {
            Phase::Title => {
                self.cube_angle = self.time * 0.55;
                if input.key_space
                    || (input.left_click
                        && self.title_play_rect().contains(input.mouse_x, input.mouse_y))
                {
                    self.start_new_run();
                } else if input.left_click
                    && self.title_tech_rect().contains(input.mouse_x, input.mouse_y)
                {
                    self.prev_phase = Phase::Title;
                    self.phase = Phase::TechTree;
                }
                return;
            }
            Phase::TechTree => {
                if input.key_escape
                    || (input.left_click
                        && self.tech_back_rect().contains(input.mouse_x, input.mouse_y))
                {
                    self.phase = Phase::Title;
                    return;
                }
                if input.left_click {
                    for (i, node) in MetaNode::ALL.iter().enumerate() {
                        if self.tech_node_rect(i).contains(input.mouse_x, input.mouse_y) {
                            if self.meta.buy(*node) {
                                self.sfx_queue.push(Sfx::Upgrade);
                            }
                            return;
                        }
                    }
                }
                return;
            }
            Phase::ChooseBranch => {
                let picked = if input.key_1 {
                    Some(TowerBranch::A)
                } else if input.key_2 {
                    Some(TowerBranch::B)
                } else if input.left_click {
                    if self.branch_rect(0).contains(input.mouse_x, input.mouse_y) {
                        Some(TowerBranch::A)
                    } else if self.branch_rect(1).contains(input.mouse_x, input.mouse_y) {
                        Some(TowerBranch::B)
                    } else {
                        None
                    }
                } else {
                    None
                };
                if let Some(br) = picked {
                    if let Some(tid) = self.branch_tower_id.take() {
                        let mut burst_pos = None;
                        if let Some(t) = self.towers.iter_mut().find(|t| t.id == tid) {
                            t.branch = br;
                            burst_pos = Some((t.pos.x as f32, t.pos.y as f32, t.height as f32 + 1.0));
                        }
                        if let Some((bx, by, bz)) = burst_pos {
                            self.spawn_burst(bx, by, bz, 20, 0xFFF5_9E0B);
                        }
                    }
                    self.sfx_queue.push(Sfx::Card);
                    self.phase = self.prev_phase;
                }
                self.update_particles(dt_ui);
                return;
            }
            Phase::GameOver | Phase::Victory => {
                if input.key_space
                    || (input.left_click
                        && self.end_retry_rect().contains(input.mouse_x, input.mouse_y))
                {
                    self.start_new_run();
                } else if input.left_click
                    && self.end_tech_rect().contains(input.mouse_x, input.mouse_y)
                {
                    self.phase = Phase::TechTree;
                }
                self.update_particles(dt_ui);
                return;
            }
            Phase::DraftCard => {
                self.handle_card_input(input);
                self.update_particles(dt_ui);
                return;
            }
            Phase::ExpandPath => {
                self.handle_expand_input(input);
                self.update_particles(dt_ui);
                return;
            }
            Phase::Build | Phase::Wave => {
                self.handle_play_input(input);
            }
        }

        let sim_dt = if self.phase == Phase::Wave {
            dt_ui * self.speed_mult as f32
        } else {
            dt_ui
        };

        // Run simulation in small fixed-like steps for crisp projectiles at 2x/3x speed
        let steps = if self.phase == Phase::Wave {
            self.speed_mult.max(1)
        } else {
            1
        };
        let step_dt = sim_dt / steps as f32;
        for _ in 0..steps {
            self.step_sim(step_dt);
        }
    }

    fn cycle_speed(&mut self) {
        self.speed_mult = match self.speed_mult {
            1 => 2,
            2 => 3,
            _ => 1,
        };
    }

    fn handle_card_input(&mut self, input: &InputState) {
        let count = self.card_choices.len();
        let picked = if input.key_1 && count >= 1 {
            Some(0)
        } else if input.key_2 && count >= 2 {
            Some(1)
        } else if input.key_3 && count >= 3 {
            Some(2)
        } else if input.left_click {
            (0..count).find(|&i| self.card_rect(i, count).contains(input.mouse_x, input.mouse_y))
        } else {
            None
        };

        if let Some(i) = picked {
            let card = self.card_choices[i].clone();
            self.apply_card(card.id);
            self.card_choices.clear();
            self.sfx_queue.push(Sfx::Card);
            self.generate_expand_choices();
            self.phase = Phase::ExpandPath;
        }
    }

    fn handle_expand_input(&mut self, input: &InputState) {
        let count = self.expand_choices.len();
        let picked = if input.key_1 && count >= 1 {
            Some(0)
        } else if input.key_2 && count >= 2 {
            Some(1)
        } else if input.key_3 && count >= 3 {
            Some(2)
        } else if input.left_click {
            (0..count).find(|&i| self.card_rect(i, count).contains(input.mouse_x, input.mouse_y))
        } else {
            None
        };

        if let Some(i) = picked {
            let choice = self.expand_choices[i].clone();
            self.apply_expand(&choice);
            self.expand_choices.clear();
            self.sfx_queue.push(Sfx::Expand);
            self.phase = Phase::Build;
            if choice.split {
                self.say_quip("WHOA. FORKED LANE. MORE GOLD.");
            }
        }
    }

    fn handle_play_input(&mut self, input: &InputState) {
        if input.key_escape {
            self.selected_build = None;
            self.selected_tower = None;
        }

        // Tower hotkeys
        let hotkeys = [
            (input.key_1, 0usize),
            (input.key_2, 1usize),
            (input.key_3, 2usize),
            (input.key_4, 3usize),
        ];
        for (pressed, idx) in hotkeys {
            if pressed && self.unlocked_towers[idx] {
                self.selected_build = Some(TowerKind::ALL[idx]);
                self.selected_tower = None;
            }
        }

        if input.key_upgrade {
            self.upgrade_selected();
        }
        if input.key_sell {
            self.sell_selected();
        }
        if input.key_target {
            if let Some(id) = self.selected_tower {
                if let Some(t) = self.towers.iter_mut().find(|t| t.id == id) {
                    t.target_mode = t.target_mode.next();
                }
            }
        }

        if input.key_space && self.phase == Phase::Build {
            self.start_next_wave();
            return;
        }

        self.hover_tile = self.pick_tile(input.mouse_x, input.mouse_y);

        if input.right_click {
            self.selected_build = None;
            self.selected_tower = None;
        }

        if !input.left_click {
            return;
        }

        // Check bottom HUD buttons first (only when not using external HUD)
        if !self.use_external_ui {
            if self.phase == Phase::Build && self.wave_btn_rect().contains(input.mouse_x, input.mouse_y) {
                self.start_next_wave();
                return;
            }
            for i in 0..4 {
                if self.tower_btn_rect(i).contains(input.mouse_x, input.mouse_y) {
                    if self.unlocked_towers[i] {
                        self.selected_build = Some(TowerKind::ALL[i]);
                        self.selected_tower = None;
                    }
                    return;
                }
            }
            if self.selected_tower.is_some() {
                if self.sel_upgrade_rect().contains(input.mouse_x, input.mouse_y) {
                    self.upgrade_selected();
                    return;
                }
                if self.sel_sell_rect().contains(input.mouse_x, input.mouse_y) {
                    self.sell_selected();
                    return;
                }
                if self.sel_target_rect().contains(input.mouse_x, input.mouse_y) {
                    if let Some(id) = self.selected_tower {
                        if let Some(t) = self.towers.iter_mut().find(|t| t.id == id) {
                            t.target_mode = t.target_mode.next();
                        }
                    }
                    return;
                }
            }
        }

        // Otherwise click inside the 3D tile world
        if let Some(pos) = self.hover_tile {
            if let Some(existing) = self.towers.iter().find(|t| t.pos == pos) {
                self.selected_tower = Some(existing.id);
                self.selected_build = None;
                return;
            }
            if let Some(kind) = self.selected_build {
                self.try_build_tower(kind, pos);
            } else {
                self.selected_tower = None;
            }
        } else {
            self.selected_tower = None;
        }
    }

    pub fn try_build_tower(&mut self, kind: TowerKind, pos: GridPos) -> bool {
        let Some(tile) = self.tiles.get(&pos).cloned() else {
            return false;
        };
        if tile.kind != TileKind::Grass && tile.kind != TileKind::Pine {
            return false;
        }
        if self.towers.iter().any(|t| t.pos == pos) {
            return false;
        }
        let cost = self.tower_cost(kind);
        if self.gold < cost {
            self.spawn_float(pos.x as f32, pos.y as f32, tile.height as f32 + 1.1, "NO GOLD".into(), 0xFFFF_7070);
            return false;
        }

        self.gold -= cost;
        // Clear pine tree if building on top of it
        if let Some(t) = self.tiles.get_mut(&pos) {
            t.kind = TileKind::Grass;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.towers.push(Tower {
            id,
            kind,
            pos,
            height: tile.height,
            level: 1,
            branch: TowerBranch::None,
            invested: cost,
            cooldown: 0.15,
            aim_angle: 0.0,
            recoil: 0.0,
            kills: 0,
            target_mode: TargetMode::First,
            beam_target: None,
            beam_timer: 0.0,
        });
        self.selected_tower = Some(id);
        self.sfx_queue.push(Sfx::Build);
        self.spawn_burst(pos.x as f32, pos.y as f32, tile.height as f32 + 0.5, 14, 0xFF8BE9FF);
        self.spawn_float(
            pos.x as f32,
            pos.y as f32,
            tile.height as f32 + 1.4,
            format!("-{}", cost),
            0xFFFF_D166,
        );
        true
    }

    pub fn upgrade_selected(&mut self) -> bool {
        let Some(id) = self.selected_tower else {
            return false;
        };
        let Some(idx) = self.towers.iter().position(|t| t.id == id) else {
            return false;
        };
        if self.towers[idx].level >= 5 {
            return false;
        }
        let cost = self.upgrade_cost(&self.towers[idx]);
        if self.gold < cost {
            return false;
        }
        self.gold -= cost;
        let t = &mut self.towers[idx];
        t.level += 1;
        t.invested += cost;
        let (tid, tx, ty, tz, lv, has_branch) = (
            t.id,
            t.pos.x as f32,
            t.pos.y as f32,
            t.height as f32,
            t.level,
            t.branch != TowerBranch::None,
        );
        self.sfx_queue.push(Sfx::Upgrade);
        self.spawn_burst(tx, ty, tz + 0.8, 18, 0xFFFF_E066);
        self.spawn_float(tx, ty, tz + 1.7, format!("LV {}!", lv), 0xFFFF_E066);
        if lv == 3 && !has_branch {
            self.prev_phase = self.phase;
            self.branch_tower_id = Some(tid);
            self.phase = Phase::ChooseBranch;
        }
        true
    }

    pub fn sell_selected(&mut self) -> bool {
        let Some(id) = self.selected_tower else {
            return false;
        };
        let Some(idx) = self.towers.iter().position(|t| t.id == id) else {
            return false;
        };
        let t = self.towers.remove(idx);
        let refund = (t.invested as f32 * 0.72) as i32;
        self.gold += refund;
        self.selected_tower = None;
        self.sfx_queue.push(Sfx::Sell);
        self.spawn_float(
            t.pos.x as f32,
            t.pos.y as f32,
            t.height as f32 + 1.2,
            format!("+{}G", refund),
            0xFF90FF90,
        );
        true
    }

    pub fn start_next_wave(&mut self) {
        if self.phase != Phase::Build {
            return;
        }
        self.wave += 1;
        self.phase = Phase::Wave;
        self.spawn_queue.clear();
        self.spawn_timer = 0.25;

        let lanes = self.lanes.len();
        let base_count = 6 + self.wave as usize * 3;
        for i in 0..base_count {
            let lane = i % lanes;
            let kind = if self.wave % 10 == 0 && i == base_count - 1 {
                EnemyKind::Dracula
            } else if self.wave >= 7 && i % 6 == 0 {
                EnemyKind::Knight
            } else if self.wave >= 4 && i % 4 == 0 {
                EnemyKind::Imp
            } else if self.wave >= 2 && i % 3 == 0 {
                EnemyKind::Beetle
            } else {
                EnemyKind::Bat
            };
            let delay = (0.78 - self.wave as f32 * 0.025).max(0.28);
            self.spawn_queue.push((lane, kind, delay));
        }

        // Extra boss wave drama
        if self.wave % 10 == 0 {
            self.say_quip("UM... IS THAT DRACULA?");
        } else if self.wave == 1 || self.rng.chance(0.45) {
            self.say_random_quip();
        }
        self.sfx_queue.push(Sfx::WaveStart);
    }

    fn spawn_enemy(&mut self, lane_idx: usize, kind: EnemyKind) {
        let Some(lane) = self.lanes.get(lane_idx) else {
            return;
        };
        let scale = 1.0 + (self.wave.saturating_sub(1) as f32) * 0.30
            + ((self.wave as f32).powf(1.82) * 0.095);
        let (base_hp, armor, speed, reward, keep_dmg) = match kind {
            EnemyKind::Bat => (56.0, 0.0, 1.68, 4, 8),
            EnemyKind::Beetle => (118.0, 8.0, 1.15, 6, 12),
            EnemyKind::Imp => (86.0, 4.0, 2.02, 7, 10),
            EnemyKind::Knight => (290.0, 22.0, 0.88, 14, 22),
            EnemyKind::Dracula => (1750.0, 24.0, 0.78, 90, 50),
        };
        let max_hp = base_hp * scale;
        let p0 = lane.path[0];
        let z0 = self.tiles.get(&p0).map(|t| t.height as f32).unwrap_or(0.0);
        let id = self.next_id;
        self.next_id += 1;
        self.enemies.push(Enemy {
            id,
            kind,
            lane: lane_idx,
            progress: 0.0,
            hp: max_hp,
            max_hp,
            armor,
            speed,
            reward,
            keep_dmg,
            slow_timer: 0.0,
            slow_factor: 1.0,
            burn_timer: 0.0,
            hit_flash: 0.0,
            bob_phase: self.rng.next_f32() * 6.28,
            x: p0.x as f32,
            y: p0.y as f32,
            z: z0,
        });
    }

    fn step_sim(&mut self, dt: f32) {
        // Spawning
        if self.phase == Phase::Wave && !self.spawn_queue.is_empty() {
            self.spawn_timer -= dt;
            if self.spawn_timer <= 0.0 {
                let (lane, kind, delay) = self.spawn_queue.remove(0);
                self.spawn_enemy(lane, kind);
                self.spawn_timer = delay;
            }
        }

        // Move enemies along their lane paths
        let mut reached_keep: Vec<(usize, i32, f32, f32, f32)> = Vec::new();
        for e in &mut self.enemies {
            e.hit_flash = (e.hit_flash - dt * 5.0).max(0.0);
            e.bob_phase += dt * 7.0;
            if e.slow_timer > 0.0 {
                e.slow_timer -= dt;
                if e.slow_timer <= 0.0 {
                    e.slow_factor = 1.0;
                }
            }
            if let Some(lane) = self.lanes.get(e.lane) {
                let max_prog = (lane.path.len().saturating_sub(1)) as f32;
                e.progress += e.speed * e.slow_factor * dt;
                if e.progress >= max_prog {
                    reached_keep.push((e.id as usize, e.keep_dmg, e.x, e.y, e.z));
                    e.hp = -9999.0;
                } else {
                    let i0 = e.progress.floor() as usize;
                    let i1 = (i0 + 1).min(lane.path.len() - 1);
                    let f = e.progress - i0 as f32;
                    let p0 = lane.path[i0];
                    let p1 = lane.path[i1];
                    let z0 = self.tiles.get(&p0).map(|t| t.height as f32).unwrap_or(0.0);
                    let z1 = self.tiles.get(&p1).map(|t| t.height as f32).unwrap_or(0.0);
                    e.x = p0.x as f32 + (p1.x - p0.x) as f32 * f;
                    e.y = p0.y as f32 + (p1.y - p0.y) as f32 * f;
                    e.z = z0 + (z1 - z0) * f;
                }
            }
        }

        // Apply keep damage
        for (_eid, dmg, ex, ey, ez) in reached_keep {
            self.keep_hp = (self.keep_hp - dmg).max(0);
            self.shake = 10.0;
            self.cube_hurt_timer = 1.0;
            self.sfx_queue.push(Sfx::KeepHit);
            self.spawn_burst(ex, ey, ez + 0.5, 16, 0xFFFF_5A6E);
            self.spawn_float(0.0, 0.0, 4.4, format!("-{}", dmg), 0xFFFF_5A6E);
            if self.keep_hp <= 0 {
                self.finish_run(false);
                return;
            }
        }
        self.enemies.retain(|e| e.hp > 0.0);

        // The Cube defends the Keep as a weak emergency last-line cannon (not a solo carry!)
        self.cube_cooldown -= dt;
        if self.cube_cooldown <= 0.0 && !self.enemies.is_empty() {
            let cube_range = 2.45 + self.mods.range_bonus * 0.2;
            let mut best: Option<(u32, f32, f32, f32, f32)> = None;
            for e in &self.enemies {
                let d2 = e.x * e.x + e.y * e.y;
                if d2 <= cube_range * cube_range {
                    if best.map(|b| d2 < b.4).unwrap_or(true) {
                        best = Some((e.id, e.x, e.y, e.z, d2));
                    }
                }
            }
            if let Some((tid, ex, ey, ez, _)) = best {
                self.cube_angle = ey.atan2(ex);
                self.cube_hop = 1.0;
                self.cube_flash = 1.0;
                self.cube_cooldown = (1.38 / self.mods.cube_rate).max(0.45);
                let dmg = (9.0 + self.wave as f32 * 1.1) * self.mods.dmg_mult;
                self.projectiles.push(Projectile {
                    kind: ProjKind::CubeShard,
                    x: 0.0,
                    y: 0.0,
                    z: 4.15,
                    start_x: 0.0,
                    start_y: 0.0,
                    start_z: 4.15,
                    target_id: tid,
                    tx: ex,
                    ty: ey,
                    tz: ez + 0.35,
                    t: 0.0,
                    duration: 0.22,
                    damage: dmg,
                    splash: 0.0,
                    slow: 0.25 + self.mods.slow_bonus,
                    armor_pierce: 4.0,
                    is_crit: false,
                    tower_id: 0,
                });
                self.sfx_queue.push(Sfx::Shoot);
            }
        }

        // Tower targeting & firing
        let tower_count = self.towers.len();
        for ti in 0..tower_count {
            let (id, kind, pos, height, branch, mode) = {
                let t = &mut self.towers[ti];
                t.recoil = (t.recoil - dt * 5.0).max(0.0);
                t.beam_timer = (t.beam_timer - dt).max(0.0);
                t.cooldown -= dt;
                (t.id, t.kind, t.pos, t.height, t.branch, t.target_mode)
            };
            if self.towers[ti].cooldown > 0.0 || self.enemies.is_empty() {
                continue;
            }
            let range = self.tower_range_for(&self.towers[ti]);
            let target_idx = self.find_target(pos, range, mode);
            let Some(ei) = target_idx else {
                continue;
            };
            let (eid, ex, ey, ez) = {
                let e = &self.enemies[ei];
                (e.id, e.x, e.y, e.z)
            };
            let dx = ex - pos.x as f32;
            let dy = ey - pos.y as f32;
            let angle = dy.atan2(dx);
            let dmg_base = self.tower_damage_for(&self.towers[ti]);
            let is_crit = self.rng.chance(self.mods.crit_chance);
            let dmg = if is_crit { dmg_base * 1.85 } else { dmg_base };

            let next_cd = self.tower_cooldown_for(&self.towers[ti]);
            let t = &mut self.towers[ti];
            t.aim_angle = angle;
            t.recoil = 1.0;
            t.cooldown = next_cd;

            match kind {
                TowerKind::Prism => {
                    t.beam_target = Some((ex, ey, ez + 0.4));
                    t.beam_timer = 0.22;
                    let slow = if branch == TowerBranch::B {
                        0.60
                    } else {
                        0.36 + self.mods.slow_bonus
                    };
                    self.damage_enemy(eid, dmg, 6.0, slow, is_crit, id);
                    self.sfx_queue.push(Sfx::Laser);
                }
                TowerKind::Ballista => {
                    self.projectiles.push(Projectile {
                        kind: ProjKind::IceBolt,
                        x: pos.x as f32,
                        y: pos.y as f32,
                        z: height as f32 + 1.05,
                        start_x: pos.x as f32,
                        start_y: pos.y as f32,
                        start_z: height as f32 + 1.05,
                        target_id: eid,
                        tx: ex,
                        ty: ey,
                        tz: ez + 0.35,
                        t: 0.0,
                        duration: (dx.hypot(dy) / 11.0).clamp(0.10, 0.38),
                        damage: dmg,
                        splash: 0.0,
                        slow: self.mods.slow_bonus,
                        armor_pierce: 2.0,
                        is_crit,
                        tower_id: id,
                    });
                    self.sfx_queue.push(Sfx::Shoot);
                }
                TowerKind::Mortar => {
                    let (extra_splash, extra_slow) = if branch == TowerBranch::A {
                        (0.70, 0.22)
                    } else {
                        (0.0, 0.0)
                    };
                    self.projectiles.push(Projectile {
                        kind: ProjKind::MortarShell,
                        x: pos.x as f32,
                        y: pos.y as f32,
                        z: height as f32 + 1.25,
                        start_x: pos.x as f32,
                        start_y: pos.y as f32,
                        start_z: height as f32 + 1.25,
                        target_id: eid,
                        tx: ex,
                        ty: ey,
                        tz: ez + 0.15,
                        t: 0.0,
                        duration: 0.56,
                        damage: dmg,
                        splash: 1.55 + self.mods.splash_bonus + extra_splash,
                        slow: 0.25 + self.mods.slow_bonus + extra_slow,
                        armor_pierce: 4.0,
                        is_crit,
                        tower_id: id,
                    });
                    self.sfx_queue.push(Sfx::Mortar);
                }
                TowerKind::Shredder => {
                    let pierce = if branch == TowerBranch::B { 56.0 } else { 28.0 };
                    self.projectiles.push(Projectile {
                        kind: ProjKind::ShredDisc,
                        x: pos.x as f32,
                        y: pos.y as f32,
                        z: height as f32 + 0.95,
                        start_x: pos.x as f32,
                        start_y: pos.y as f32,
                        start_z: height as f32 + 0.95,
                        target_id: eid,
                        tx: ex,
                        ty: ey,
                        tz: ez + 0.35,
                        t: 0.0,
                        duration: (dx.hypot(dy) / 9.0).clamp(0.12, 0.34),
                        damage: dmg,
                        splash: 0.0,
                        slow: 0.0,
                        armor_pierce: pierce,
                        is_crit,
                        tower_id: id,
                    });
                    self.sfx_queue.push(Sfx::Shred);
                }
            }
        }

        // Advance projectiles
        let mut landed: Vec<Projectile> = Vec::new();
        for p in &mut self.projectiles {
            if let Some(e) = self.enemies.iter().find(|e| e.id == p.target_id) {
                p.tx = e.x;
                p.ty = e.y;
                p.tz = e.z + 0.35;
            }
            p.t += dt / p.duration.max(0.05);
            let f = p.t.clamp(0.0, 1.0);
            p.x = p.start_x + (p.tx - p.start_x) * f;
            p.y = p.start_y + (p.ty - p.start_y) * f;
            let arc = match p.kind {
                ProjKind::MortarShell => 2.8 * f * (1.0 - f) * 4.0,
                ProjKind::CubeShard => 0.7 * f * (1.0 - f) * 4.0,
                _ => 0.25 * f * (1.0 - f) * 4.0,
            };
            p.z = p.start_z + (p.tz - p.start_z) * f + arc;
            if p.t >= 1.0 {
                landed.push(p.clone());
            }
        }
        self.projectiles.retain(|p| p.t < 1.0);

        for p in landed {
            if p.splash > 0.0 {
                self.shockwaves.push(Shockwave {
                    x: p.tx,
                    y: p.ty,
                    z: p.tz,
                    radius: 0.1,
                    max_radius: p.splash,
                    life: 0.32,
                    max_life: 0.32,
                    color: 0xFF7BE0FF,
                });
                self.spawn_burst(p.tx, p.ty, p.tz, 14, 0xFF7BE0FF);
                let hit_ids: Vec<u32> = self
                    .enemies
                    .iter()
                    .filter(|e| {
                        let d = (e.x - p.tx).hypot(e.y - p.ty);
                        d <= p.splash
                    })
                    .map(|e| e.id)
                    .collect();
                for eid in hit_ids {
                    self.damage_enemy(eid, p.damage, p.armor_pierce, p.slow, p.is_crit, p.tower_id);
                }
                self.shake = self.shake.max(3.5);
            } else {
                self.damage_enemy(
                    p.target_id,
                    p.damage,
                    p.armor_pierce,
                    p.slow,
                    p.is_crit,
                    p.tower_id,
                );
            }
        }

        self.update_particles(dt);

        // Check wave clear
        if self.phase == Phase::Wave && self.spawn_queue.is_empty() && self.enemies.is_empty() {
            let crystal_count = self
                .tiles
                .values()
                .filter(|t| t.kind == TileKind::Crystal)
                .count() as i32;
            let wave_bonus = (20 + self.wave as i32 * 6 + self.lanes.len() as i32 * 10)
                + crystal_count * (3 + self.mods.crystal_bonus);
            self.gold += wave_bonus;
            self.score += self.wave * 100;
            self.spawn_float(
                0.0,
                0.0,
                4.5,
                format!("+{}G WAVE", wave_bonus),
                0xFFFF_E066,
            );

            if self.wave >= MAX_WAVES {
                self.finish_run(true);
            } else {
                self.run_shards += 2 + (self.lanes.len() as u32 / 2);
                self.generate_card_choices();
                self.phase = Phase::DraftCard;
            }
        }
    }

    pub fn finish_run(&mut self, victory: bool) {
        let bonus = if victory { 35 } else { 0 };
        self.run_shards += bonus + self.wave + self.kills / 25;
        self.meta.shards += self.run_shards;
        self.meta.best_wave = self.meta.best_wave.max(self.wave);
        self.meta.total_runs += 1;
        self.meta.total_kills += self.kills;
        self.meta.save();
        if victory {
            self.phase = Phase::Victory;
            self.sfx_queue.push(Sfx::Victory);
            self.say_quip("We won. Nice.");
        } else {
            self.phase = Phase::GameOver;
            self.sfx_queue.push(Sfx::GameOver);
            self.say_quip("At least I kept the shades.");
        }
    }

    fn find_target(&self, pos: GridPos, range: f32, mode: TargetMode) -> Option<usize> {
        let px = pos.x as f32;
        let py = pos.y as f32;
        let r2 = range * range;
        let mut best_idx: Option<usize> = None;
        let mut best_score: f32 = f32::NEG_INFINITY;
        for (i, e) in self.enemies.iter().enumerate() {
            if e.hp <= 0.0 {
                continue;
            }
            let d2 = (e.x - px) * (e.x - px) + (e.y - py) * (e.y - py);
            if d2 > r2 {
                continue;
            }
            let s = match mode {
                TargetMode::First => e.progress,
                TargetMode::Strong => e.hp,
                TargetMode::Close => -d2,
            };
            if s > best_score {
                best_score = s;
                best_idx = Some(i);
            }
        }
        best_idx
    }

    fn damage_enemy(
        &mut self,
        enemy_id: u32,
        raw_dmg: f32,
        armor_pierce: f32,
        slow: f32,
        is_crit: bool,
        tower_id: u32,
    ) {
        let mut died = None;
        if let Some(e) = self.enemies.iter_mut().find(|e| e.id == enemy_id) {
            let eff_armor = (e.armor - armor_pierce).max(0.0);
            let dmg = (raw_dmg - eff_armor * 0.45).max(4.0);
            e.hp -= dmg;
            e.hit_flash = 1.0;
            if slow > 0.0 {
                e.slow_factor = e.slow_factor.min((1.0 - slow).clamp(0.32, 0.95));
                e.slow_timer = 1.8;
            }
            if is_crit || self.rng.chance(0.45) {
                self.floats.push(FloatText {
                    x: e.x,
                    y: e.y,
                    z: e.z + 1.0,
                    vz: 1.4,
                    life: 0.55,
                    max_life: 0.55,
                    text: if is_crit {
                        format!("{}!", dmg as i32)
                    } else {
                        format!("{}", dmg as i32)
                    },
                    color: if is_crit { 0xFFFF_E066 } else { 0xFFFFFFFF },
                });
            }
            if e.hp <= 0.0 {
                died = Some((e.x, e.y, e.z, e.reward));
            } else {
                self.sfx_queue.push(Sfx::Hit);
            }
        }

        if let Some((ex, ey, ez, base_reward)) = died {
            self.enemies.retain(|e| e.id != enemy_id);
            let lane_mult = 1.0 + (self.lanes.len().saturating_sub(1) as f32) * 0.12;
            let gold = (base_reward as f32 * self.mods.gold_mult * lane_mult).round() as i32;
            self.gold += gold;
            self.kills += 1;
            self.score += base_reward as u32 * 5;
            let xp_gain = ((base_reward as f32) * (1.0 + self.meta.up_xp as f32 * 0.20)).round() as u32;
            self.xp += xp_gain;
            while self.xp >= self.xp_next {
                self.xp -= self.xp_next;
                self.run_level += 1;
                self.xp_next = (self.xp_next as f32 * 1.38).round() as u32;
                let bonus_g = 30 + (self.run_level as i32) * 10;
                self.gold += bonus_g;
                self.mods.dmg_mult += 0.06;
                self.spawn_float(
                    0.0,
                    0.0,
                    5.0,
                    format!("LV {}! +{}G +6% DMG", self.run_level, bonus_g),
                    0xFF7C_3AED,
                );
                self.sfx_queue.push(Sfx::Upgrade);
            }
            if tower_id != 0 {
                if let Some(t) = self.towers.iter_mut().find(|t| t.id == tower_id) {
                    t.kills += 1;
                }
            }
            self.sfx_queue.push(Sfx::Kill);
            self.spawn_burst(ex, ey, ez + 0.4, 12, 0xFFB87BFF);
            self.spawn_float(ex, ey, ez + 1.3, format!("+{}", gold), 0xFFFF_D166);
        }
    }

    fn update_particles(&mut self, dt: f32) {
        for p in &mut self.particles {
            p.life -= dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.z += p.vz * dt;
            p.vz -= 6.5 * dt;
        }
        self.particles.retain(|p| p.life > 0.0);

        for f in &mut self.floats {
            f.life -= dt;
            f.z += f.vz * dt;
        }
        self.floats.retain(|f| f.life > 0.0);

        for s in &mut self.shockwaves {
            s.life -= dt;
            let p = 1.0 - (s.life / s.max_life).clamp(0.0, 1.0);
            s.radius = s.max_radius * p;
        }
        self.shockwaves.retain(|s| s.life > 0.0);
    }

    fn spawn_burst(&mut self, x: f32, y: f32, z: f32, count: usize, color: u32) {
        for _ in 0..count {
            let a = self.rng.next_f32() * 6.283;
            let sp = 0.8 + self.rng.next_f32() * 2.2;
            self.particles.push(Particle {
                x,
                y,
                z,
                vx: a.cos() * sp,
                vy: a.sin() * sp,
                vz: 1.5 + self.rng.next_f32() * 2.4,
                life: 0.35 + self.rng.next_f32() * 0.3,
                max_life: 0.65,
                size: 2.0 + self.rng.next_f32() * 2.2,
                color,
            });
        }
    }

    fn spawn_float(&mut self, x: f32, y: f32, z: f32, text: String, color: u32) {
        self.floats.push(FloatText {
            x,
            y,
            z,
            vz: 1.35,
            life: 0.9,
            max_life: 0.9,
            text,
            color,
        });
    }

    fn generate_card_choices(&mut self) {
        let mut pool = vec![
            Card {
                id: CardId::GlobalDamage,
                title: "SHARPER ICE",
                subtitle: "ALL TOWERS",
                stat_line: "+22% DAMAGE",
                accent: 0xFF56CFE1,
            },
            Card {
                id: CardId::GlobalFireRate,
                title: "FAST THAW",
                subtitle: "ALL TOWERS",
                stat_line: "+18% FIRE RATE",
                accent: 0xFF72EFDD,
            },
            Card {
                id: CardId::GlobalRange,
                title: "CLEAR SKIES",
                subtitle: "ALL TOWERS",
                stat_line: "+0.55 RANGE",
                accent: 0xFF90E0EF,
            },
            Card {
                id: CardId::Frostbite,
                title: "FROSTBITE",
                subtitle: "CHILL EFFECT",
                stat_line: "+15% SLOW",
                accent: 0xFF48CAE4,
            },
            Card {
                id: CardId::HighGroundMastery,
                title: "HIGH GROUND",
                subtitle: "ELEVATION",
                stat_line: "+16% DMG/HEIGHT",
                accent: 0xFF80ED99,
            },
            Card {
                id: CardId::CritChance,
                title: "GLINT SHADES",
                subtitle: "CRITICALS",
                stat_line: "+12% CRIT CHANCE",
                accent: 0xFFFFD166,
            },
            Card {
                id: CardId::BountyHunter,
                title: "GOLD RUSH",
                subtitle: "ECONOMY",
                stat_line: "+22% KILL GOLD",
                accent: 0xFFF4A261,
            },
            Card {
                id: CardId::CubeOverdrive,
                title: "COOLER CUBE",
                subtitle: "KEEP HERO",
                stat_line: "+45% CUBE RATE",
                accent: 0xFF00F5D4,
            },
            Card {
                id: CardId::KeepRepair,
                title: "EXTRA ICE",
                subtitle: "FROST KEEP",
                stat_line: "HEAL +35 HP",
                accent: 0xFF9EF01A,
            },
            Card {
                id: CardId::BallistaVolley,
                title: "HEAVY BOLTS",
                subtitle: "BALLISTA",
                stat_line: "+35% BALLISTA DMG",
                accent: 0xFF64DFDF,
            },
            Card {
                id: CardId::CrystalTax,
                title: "CRYSTAL TAX",
                subtitle: "ECONOMY",
                stat_line: "+6G / CRYSTAL",
                accent: 0xFFB87BFF,
            },
        ];

        if self.unlocked_towers[1] {
            pool.push(Card {
                id: CardId::MortarBlast,
                title: "BIG SPLASH",
                subtitle: "MORTAR",
                stat_line: "+0.65 BLAST RADIUS",
                accent: 0xFF4CC9F0,
            });
        }

        // Strongly offer locked towers early so the build unfolds fast!
        let mut choices = Vec::new();
        let locked_order = [
            (
                1,
                Card {
                    id: CardId::UnlockMortar,
                    title: "FROST MORTAR",
                    subtitle: "UNLOCK TOWER [2]",
                    stat_line: "LONG ARC + SPLASH",
                    accent: 0xFF4CC9F0,
                },
            ),
            (
                2,
                Card {
                    id: CardId::UnlockPrism,
                    title: "PRISM LASER",
                    subtitle: "UNLOCK TOWER [3]",
                    stat_line: "SLOWING BEAM",
                    accent: 0xFFC77DFF,
                },
            ),
            (
                3,
                Card {
                    id: CardId::UnlockShredder,
                    title: "CUBE SHREDDER",
                    subtitle: "UNLOCK TOWER [4]",
                    stat_line: "ARMOR PIERCER",
                    accent: 0xFFFF9F1C,
                },
            ),
        ];
        for (idx, card) in locked_order {
            if !self.unlocked_towers[idx] {
                choices.push(card);
                break;
            }
        }

        while choices.len() < 3 && !pool.is_empty() {
            let pick = self.rng.range_usize(pool.len());
            choices.push(pool.swap_remove(pick));
        }
        self.card_choices = choices;
    }

    fn apply_card(&mut self, id: CardId) {
        match id {
            CardId::UnlockMortar => {
                self.unlocked_towers[1] = true;
                self.selected_build = Some(TowerKind::Mortar);
                self.say_quip("MORTAR UNLOCKED. BOOM.");
            }
            CardId::UnlockPrism => {
                self.unlocked_towers[2] = true;
                self.selected_build = Some(TowerKind::Prism);
                self.say_quip("PRISM LASER. SHINY.");
            }
            CardId::UnlockShredder => {
                self.unlocked_towers[3] = true;
                self.selected_build = Some(TowerKind::Shredder);
                self.say_quip("SHREDDER. BYE ARMOR.");
            }
            CardId::GlobalDamage => self.mods.dmg_mult += 0.22,
            CardId::GlobalFireRate => self.mods.rate_mult += 0.18,
            CardId::GlobalRange => self.mods.range_bonus += 0.55,
            CardId::Frostbite => self.mods.slow_bonus = (self.mods.slow_bonus + 0.15).min(0.55),
            CardId::HighGroundMastery => self.mods.elev_bonus += 0.16,
            CardId::CritChance => self.mods.crit_chance = (self.mods.crit_chance + 0.12).min(0.75),
            CardId::BountyHunter => self.mods.gold_mult += 0.22,
            CardId::CubeOverdrive => self.mods.cube_rate += 0.45,
            CardId::KeepRepair => self.keep_hp = (self.keep_hp + 35).min(self.keep_max_hp),
            CardId::BallistaVolley => self.mods.ballista_dmg += 0.35,
            CardId::MortarBlast => self.mods.splash_bonus += 0.65,
            CardId::CrystalTax => self.mods.crystal_bonus += 6,
        }
    }

    fn generate_expand_choices(&mut self) {
        let mut choices = Vec::new();
        let can_split = self.lanes.len() < 4 && self.wave >= 2;
        let count = if self.lanes.len() >= 2 { 3 } else { 2 };

        for i in 0..count {
            let lane_index = i % self.lanes.len();
            let portal = self.lanes[lane_index].portal();
            let split = can_split && i == count - 1;
            let (dx, dy) = DIRS[self.rng.range_usize(4)];
            let label = if split {
                format!("FORK LANE {}", lane_index + 1)
            } else {
                format!("EXTEND LANE {}", lane_index + 1)
            };
            let detail = if split {
                "New portal (+12% gold)".into()
            } else {
                "+2 path tiles & land".into()
            };
            choices.push(ExpandChoice {
                lane_index,
                split,
                label,
                detail,
                preview_dir: (dx, dy),
                portal_pos: portal,
            });
        }
        // Always include one option if fewer
        self.expand_choices = choices;
    }

    fn apply_expand(&mut self, choice: &ExpandChoice) {
        let portal = self.lanes[choice.lane_index].portal();
        // Shorter 2-tile extensions keep lanes readable & tactical, and splits can branch sideways!
        let steps = if choice.split { 3 } else { 2 };
        let new_tiles = self.carve_path_from(portal, steps, choice.split);
        if new_tiles.is_empty() {
            return;
        }

        if choice.split {
            // Keep existing portal tile as Path, branch new lane off it!
            let tail = self.lanes[choice.lane_index].path.clone();
            let mut new_path: Vec<GridPos> = new_tiles.iter().rev().copied().collect();
            new_path.extend_from_slice(&tail);
            if let Some(t) = self.tiles.get_mut(&portal) {
                t.kind = TileKind::Path;
            }
            self.lanes.push(Lane {
                path: new_path,
                split_from: Some(choice.lane_index),
            });
        } else {
            // Cap lane growth at 18 tiles so enemies don't march endlessly off-screen
            if self.lanes[choice.lane_index].path.len() >= 18 {
                if let Some(t) = self.tiles.get_mut(&portal) {
                    t.kind = TileKind::Portal;
                }
                return;
            }
            if let Some(t) = self.tiles.get_mut(&portal) {
                t.kind = TileKind::Path;
            }
            let mut prefix: Vec<GridPos> = new_tiles.iter().rev().copied().collect();
            prefix.extend_from_slice(&self.lanes[choice.lane_index].path);
            self.lanes[choice.lane_index].path = prefix;
        }

        // Reveal rich surrounding terrain around every new tile
        for p in &new_tiles {
            for ox in -2..=2 {
                for oy in -2..=2 {
                    if ox * ox + oy * oy <= 5 {
                        self.reveal_tile_if_empty(p.add(ox, oy));
                    }
                }
            }
        }
        // Guarantee a high ground perch near the new segment
        let tip = *new_tiles.last().unwrap();
        for (dx, dy) in DIRS {
            let side = tip.add(dx, dy);
            if let Some(t) = self.tiles.get_mut(&side) {
                if t.kind == TileKind::Grass {
                    t.height = 2;
                    break;
                }
            }
        }
    }

    fn carve_path_from(&mut self, start: GridPos, steps: usize, allow_sideways: bool) -> Vec<GridPos> {
        let mut out = Vec::new();
        let mut cur = start;
        for _ in 0..steps {
            let mut candidates: Vec<(GridPos, i32)> = Vec::new();
            for (dx, dy) in DIRS {
                let np = cur.add(dx, dy);
                if np == GridPos::new(0, 0) {
                    continue;
                }
                if out.contains(&np) {
                    continue;
                }
                if let Some(t) = self.tiles.get(&np) {
                    if matches!(t.kind, TileKind::Path | TileKind::Portal | TileKind::Keep) {
                        continue;
                    }
                }
                if self.towers.iter().any(|t| t.pos == np) {
                    continue;
                }
                // Mix outward & perpendicular growth across ALL 4 quadrants instead of marching strictly +X/+Y
                let dist_gain = np.dist_sq(GridPos::new(0, 0)) - cur.dist_sq(GridPos::new(0, 0));
                let noise = self.rng.range_i32(-4, 6);
                let score = if allow_sideways { noise } else { dist_gain.clamp(-4, 8) + noise };
                candidates.push((np, score));
            }
            if candidates.is_empty() {
                break;
            }
            candidates.sort_by(|a, b| b.1.cmp(&a.1));
            let next = candidates[0].0;
            let prev_h = self.tiles.get(&cur).map(|t| t.height).unwrap_or(0);
            let h = if self.rng.chance(0.25) {
                (prev_h + self.rng.range_i32(-1, 1)).clamp(0, 1)
            } else {
                prev_h.clamp(0, 1)
            };
            self.tiles.insert(
                next,
                Tile {
                    kind: TileKind::Path,
                    height: h,
                    variant: (self.rng.next_u64() & 3) as u8,
                },
            );
            cur = next;
            out.push(cur);
        }
        if let Some(last) = out.last() {
            if let Some(t) = self.tiles.get_mut(last) {
                t.kind = TileKind::Portal;
            }
        }
        out
    }

    /// Execute a direct HUD action from the UI layer.
    pub fn ui_action(&mut self, action: u32, arg: u32) {
        match action {
            // 1: Start / New Run
            1 => self.start_new_run(),
            // 2: Open Tech Tree
            2 => {
                self.prev_phase = self.phase;
                self.phase = Phase::TechTree;
            }
            // 3: Close Tech Tree -> Title
            3 => {
                self.phase = Phase::Title;
            }
            // 4: Buy Meta Node `arg`
            4 => {
                if let Some(&node) = MetaNode::ALL.get(arg as usize) {
                    if self.meta.buy(node) {
                        self.sfx_queue.push(Sfx::Upgrade);
                    }
                }
            }
            // 5: Select Build Tower `arg` (0..4), or toggle off if already selected
            5 => {
                let idx = arg as usize;
                if idx < 4 && self.unlocked_towers[idx] {
                    let kind = TowerKind::ALL[idx];
                    if self.selected_build == Some(kind) {
                        self.selected_build = None;
                    } else {
                        self.selected_build = Some(kind);
                        self.selected_tower = None;
                    }
                }
            }
            // 6: Start Next Wave
            6 => self.start_next_wave(),
            // 7: Upgrade Selected Tower
            7 => {
                let _ = self.upgrade_selected();
            }
            // 8: Sell Selected Tower
            8 => {
                let _ = self.sell_selected();
            }
            // 9: Cycle Target Mode on Selected Tower
            9 => {
                if let Some(id) = self.selected_tower {
                    if let Some(t) = self.towers.iter_mut().find(|t| t.id == id) {
                        t.target_mode = t.target_mode.next();
                    }
                }
            }
            // 10: Pick Draft Card `arg`
            10 => {
                let i = arg as usize;
                if self.phase == Phase::DraftCard && i < self.card_choices.len() {
                    let card = self.card_choices[i].clone();
                    self.apply_card(card.id);
                    self.card_choices.clear();
                    self.sfx_queue.push(Sfx::Card);
                    self.generate_expand_choices();
                    self.phase = Phase::ExpandPath;
                }
            }
            // 11: Pick Expand Path `arg`
            11 => {
                let i = arg as usize;
                if self.phase == Phase::ExpandPath && i < self.expand_choices.len() {
                    let choice = self.expand_choices[i].clone();
                    self.apply_expand(&choice);
                    self.expand_choices.clear();
                    self.sfx_queue.push(Sfx::Expand);
                    self.phase = Phase::Build;
                    if choice.split {
                        self.say_quip("WHOA. FORKED LANE. MORE GOLD.");
                    }
                }
            }
            // 12: Pick Lv 3 Branch `arg` (0 = A, 1 = B)
            12 => {
                if self.phase == Phase::ChooseBranch {
                    let br = if arg == 0 { TowerBranch::A } else { TowerBranch::B };
                    if let Some(tid) = self.branch_tower_id.take() {
                        let mut burst_pos = None;
                        if let Some(t) = self.towers.iter_mut().find(|t| t.id == tid) {
                            t.branch = br;
                            burst_pos = Some((t.pos.x as f32, t.pos.y as f32, t.height as f32 + 1.0));
                        }
                        if let Some((bx, by, bz)) = burst_pos {
                            self.spawn_burst(bx, by, bz, 20, 0xFFF5_9E0B);
                        }
                    }
                    self.sfx_queue.push(Sfx::Card);
                    self.phase = self.prev_phase;
                }
            }
            // 13: Cycle Speed 1x / 2x / 3x
            13 => self.cycle_speed(),
            // 14: Toggle Mute
            14 => self.muted = !self.muted,
            // 15: Orbit Camera 45 deg (`arg == 0` -> left, `arg == 1` -> right, `arg == 2` -> reset)
            15 => match arg {
                0 => self.camera.yaw -= std::f32::consts::FRAC_PI_4,
                1 => self.camera.yaw += std::f32::consts::FRAC_PI_4,
                _ => {
                    self.camera.target = Vec3::new(1.6, 0.45, 0.6);
                    self.camera.yaw = 0.7854;
                    self.camera.pitch = 0.74;
                    self.camera.distance = if self.is_portrait() { 17.2 } else { 13.0 };
                }
            },
            // 99: Demo showcase helper for visual verification screenshots
            99 => {
                self.start_new_run();
                self.unlocked_towers = [true, true, true, false];
                self.gold = 350;
                let _ = self.try_build_tower(TowerKind::Ballista, GridPos::new(2, -1));
                let _ = self.try_build_tower(TowerKind::Prism, GridPos::new(2, 1));
            }
            _ => {}
        }
    }

    /// Serialize compact HUD & 3D-projected world-overlay state to JSON (zero external crates).
    pub fn hud_json(&self) -> String {
        let vw = self.view_w.max(1) as f32;
        let vh = self.view_h.max(1) as f32;
        let vp = self.camera.view_proj(vw / vh, Vec3::default());

        let phase_str = match self.phase {
            Phase::Title => "title",
            Phase::TechTree => "tech",
            Phase::Build => "build",
            Phase::Wave => "wave",
            Phase::DraftCard => "card",
            Phase::ExpandPath => "expand",
            Phase::ChooseBranch => "branch",
            Phase::GameOver => "gameover",
            Phase::Victory => "victory",
        };

        let sel_build_idx: i32 = match self.selected_build {
            Some(TowerKind::Ballista) => 0,
            Some(TowerKind::Mortar) => 1,
            Some(TowerKind::Prism) => 2,
            Some(TowerKind::Shredder) => 3,
            None => -1,
        };

        let mut s = String::with_capacity(2048);
        s.push_str(&format!(
            "{{\"phase\":\"{}\",\"wave\":{},\"maxWaves\":{},\"gold\":{},\"hp\":{},\"maxHp\":{},\"kills\":{},\"lanes\":{},\"speed\":{},\"muted\":{},\"lv\":{},\"xp\":{},\"xpNext\":{},\"biome\":\"{}\",\"nextWave\":\"{}\",\"shards\":{},\"runShards\":{},\"bestWave\":{},\"selBuild\":{}",
            phase_str,
            self.wave,
            MAX_WAVES,
            self.gold,
            self.keep_hp,
            self.keep_max_hp,
            self.kills,
            self.lanes.len(),
            self.speed_mult,
            self.muted,
            self.run_level,
            self.xp,
            self.xp_next,
            self.biome().name(),
            esc_json(&self.next_wave_summary()),
            self.meta.shards,
            self.run_shards,
            self.meta.best_wave,
            sel_build_idx,
        ));

        // 4 buildable tower slots
        s.push_str(",\"towers\":[");
        for (i, kind) in TowerKind::ALL.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"name\":\"{}\",\"desc\":\"{}\",\"cost\":{},\"unlocked\":{}}}",
                kind.name(),
                kind.short_desc(),
                self.tower_cost(*kind),
                self.unlocked_towers[i]
            ));
        }
        s.push(']');

        // Selected tower inspector
        s.push_str(",\"selTower\":");
        if let Some(tid) = self.selected_tower {
            if let Some(t) = self.towers.iter().find(|t| t.id == tid) {
                let ucost = self.upgrade_cost(t);
                let refund = (t.invested as f32 * 0.72) as i32;
                let dmg = self.tower_damage_for(t);
                let rng = self.tower_range_for(t);
                let br_name = t.branch.label(t.kind);
                s.push_str(&format!(
                    "{{\"name\":\"{}\",\"lv\":{},\"branch\":\"{}\",\"kills\":{},\"dmg\":{:.0},\"rng\":{:.1},\"upCost\":{},\"sellGold\":{},\"mode\":\"{}\"}}",
                    t.kind.name(),
                    t.level,
                    br_name,
                    t.kills,
                    dmg,
                    rng,
                    ucost,
                    refund,
                    t.target_mode.label()
                ));
            } else {
                s.push_str("null");
            }
        } else {
            s.push_str("null");
        }

        // Hover tile 3D projected high-ground tooltip
        s.push_str(",\"hoverTip\":");
        if let (Some(kind), Some(pos)) = (self.selected_build, self.hover_tile) {
            if let Some(tile) = self.tiles.get(&pos) {
                let valid = (tile.kind == TileKind::Grass || tile.kind == TileKind::Pine)
                    && !self.towers.iter().any(|t| t.pos == pos);
                if valid {
                    let wy = tile_top_y(tile.height) + 0.35;
                    if let Some((sx, sy, _)) = vp.project_point(Vec3::new(pos.x as f32, wy, pos.y as f32), vw, vh) {
                        let bonus = (tile.height.max(0) as f32 * self.mods.elev_bonus * 100.0).round() as i32;
                        let rng = self.tower_range(kind, tile.height, 1);
                        s.push_str(&format!(
                            "{{\"x\":{:.1},\"y\":{:.1},\"h\":{},\"bonus\":{},\"rng\":{:.1}}}",
                            sx / vw,
                            sy / vh,
                            tile.height,
                            bonus,
                            rng
                        ));
                    } else {
                        s.push_str("null");
                    }
                } else {
                    s.push_str("null");
                }
            } else {
                s.push_str("null");
            }
        } else {
            s.push_str("null");
        }

        // The Cube 3D projected speech bubble
        s.push_str(",\"quip\":");
        if self.cube_quip_timer > 0.0 && matches!(self.phase, Phase::Build | Phase::Wave) {
            let cy = tile_top_y(3) + 1.15;
            if let Some((sx, sy, _)) = vp.project_point(Vec3::new(0.0, cy, 0.0), vw, vh) {
                s.push_str(&format!(
                    "{{\"x\":{:.3},\"y\":{:.3},\"text\":\"{}\"}}",
                    sx / vw,
                    sy / vh,
                    esc_json(&self.cube_quip)
                ));
            } else {
                s.push_str("null");
            }
        } else {
            s.push_str("null");
        }

        // Draft cards
        s.push_str(",\"cards\":[");
        for (i, c) in self.card_choices.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"title\":\"{}\",\"sub\":\"{}\",\"stat\":\"{}\",\"accent\":\"#{:06X}\"}}",
                esc_json(c.title),
                esc_json(c.subtitle),
                esc_json(c.stat_line),
                c.accent & 0x00FF_FFFF
            ));
        }
        s.push(']');

        // Expand choices
        s.push_str(",\"expands\":[");
        for (i, ch) in self.expand_choices.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"label\":\"{}\",\"detail\":\"{}\",\"split\":{}}}",
                esc_json(&ch.label),
                esc_json(&ch.detail),
                ch.split
            ));
        }
        s.push(']');

        // Lv 3 Branch choices
        s.push_str(",\"branches\":");
        if self.phase == Phase::ChooseBranch {
            let kind = self
                .branch_tower_id
                .and_then(|id| self.towers.iter().find(|t| t.id == id))
                .map(|t| t.kind)
                .unwrap_or(TowerKind::Ballista);
            s.push_str(&format!(
                "[{{\"name\":\"{}\",\"desc\":\"{}\"}},{{\"name\":\"{}\",\"desc\":\"{}\"}}]",
                TowerBranch::A.label(kind),
                TowerBranch::A.desc(kind),
                TowerBranch::B.label(kind),
                TowerBranch::B.desc(kind)
            ));
        } else {
            s.push_str("[]");
        }

        // Tech tree nodes
        s.push_str(",\"metaNodes\":[");
        for (i, node) in MetaNode::ALL.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"name\":\"{}\",\"desc\":\"{}\",\"rank\":{},\"cost\":{},\"accent\":\"#{:06X}\"}}",
                node.name(),
                node.desc(),
                self.meta.rank(*node),
                self.meta.cost(*node),
                node.accent() & 0x00FF_FFFF
            ));
        }
        s.push(']');

        // Damaged / Boss enemy 3D projected health bars
        s.push_str(",\"hpBars\":[");
        let mut first_b = true;
        for e in &self.enemies {
            if e.hp < e.max_hp || e.kind == EnemyKind::Dracula {
                let head_h = if e.kind == EnemyKind::Dracula { 1.15 } else { 0.68 };
                let wy = 0.45 + e.z * 0.42 + head_h;
                if let Some((sx, sy, _)) = vp.project_point(Vec3::new(e.x, wy, e.y), vw, vh) {
                    if !first_b {
                        s.push(',');
                    }
                    first_b = false;
                    s.push_str(&format!(
                        "[{:.3},{:.3},{:.3},{}]",
                        sx / vw,
                        sy / vh,
                        (e.hp / e.max_hp).clamp(0.0, 1.0),
                        if e.kind == EnemyKind::Dracula { 1 } else { 0 }
                    ));
                }
            }
        }
        s.push(']');

        // Floating combat numbers projected in 3D
        s.push_str(",\"floats\":[");
        let mut first_f = true;
        for f in &self.floats {
            let wy = 0.45 + f.z * 0.42;
            if let Some((sx, sy, _)) = vp.project_point(Vec3::new(f.x, wy, f.y), vw, vh) {
                if !first_f {
                    s.push(',');
                }
                first_f = false;
                let a = (f.life / f.max_life).clamp(0.0, 1.0);
                s.push_str(&format!(
                    "[{:.3},{:.3},\"{}\",\"#{:06X}\",{:.2}]",
                    sx / vw,
                    sy / vh,
                    esc_json(&f.text),
                    f.color & 0x00FF_FFFF,
                    a
                ));
            }
        }
        s.push_str("],\"enemiesLeft\":");
        s.push_str(&format!("{}", self.enemies.len() + self.spawn_queue.len()));
        s.push('}');
        s
    }
}

fn esc_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push(' '),
            _ => out.push(c),
        }
    }
    out
}
