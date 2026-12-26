use std::collections::HashMap;

use crate::math3d::{ray_aabb, Camera3D, Vec3};
use crate::meta::{MetaNode, MetaSave};
use crate::rng::Rng;
use crate::types::*;

pub const SCREEN_W: usize = 1920;
pub const SCREEN_H: usize = 1080;
pub const MAX_WAVES: u32 = 20;

const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

pub fn tile_top_y(height: i32) -> f32 {
    0.45 + (height as f32) * 0.42
}

pub struct Game {
    pub rng: Rng,
    pub phase: Phase,
    pub time: f32,

    pub view_w: usize,
    pub view_h: usize,

    pub camera: Camera3D,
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

    // Progression: in-run XP/level + prerequisite card deck + persistent meta-save
    pub xp: u32,
    pub xp_next: u32,
    pub run_level: u32,
    pub run_shards: u32,
    pub meta: MetaSave,
    pub drafted_cards: Vec<(CardId, &'static str, &'static str, u32)>,
    pub branch_tower_id: Option<u32>,
    pub prev_phase: Phase,

    pub unlocked_towers: [bool; 4],
    pub mods: Modifiers,
    pub card_choices: Vec<Card>,
    pub expand_choices: Vec<ExpandChoice>,

    // Contextual selection (click tile -> build popover; click tower -> inspector popover)
    pub selected_tile: Option<GridPos>,
    pub selected_tower: Option<u32>,
    pub hover_tile: Option<GridPos>,
    pub use_external_ui: bool,

    spawn_queue: Vec<(usize, EnemyKind, f32)>,
    spawn_timer: f32,
    next_id: u32,

    // The Cube — pure mascot atop the central Frost Keep (0, 0)
    pub cube_bob: f32,
    pub cube_hop: f32,
    pub cube_angle: f32,
    pub cube_flash: f32,
    pub cube_quip: String,
    pub cube_quip_timer: f32,
    pub cube_hurt_timer: f32,
    quip_idx: usize,
}

const CUBE_QUIPS: [&str; 10] = [
    "Um... did Ashton send bats?",
    "The Cube is just chill.",
    "Uh, yeah. High ground.",
    "Protecting the hat photo.",
    "Not a stage lamp, bro.",
    "More forks, more gold.",
    "Prank'd ended in 2006.",
    "Cool. Literally.",
    "Um, nice cape, Dracula.",
    "Shields first, then armor.",
];

impl Game {
    pub fn is_portrait(&self) -> bool {
        self.view_h > self.view_w
    }

    pub fn set_viewport(&mut self, w: usize, h: usize) {
        let w = w.max(320);
        let h = h.max(320);
        if self.view_w != w || self.view_h != h {
            self.view_w = w;
            self.view_h = h;
            if self.is_portrait() {
                self.camera.distance = self.camera.distance.max(16.8);
            }
        }
    }

    pub fn new(seed: u64) -> Self {
        let mut g = Self {
            rng: Rng::new(seed),
            phase: Phase::Title,
            time: 0.0,
            view_w: SCREEN_W,
            view_h: SCREEN_H,
            camera: Camera3D::default(),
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
            gold: 130,
            keep_hp: 100,
            keep_max_hp: 100,
            score: 0,
            kills: 0,
            speed_mult: 1,
            muted: false,
            xp: 0,
            xp_next: 75,
            run_level: 1,
            run_shards: 0,
            meta: MetaSave::load(),
            drafted_cards: Vec::new(),
            branch_tower_id: None,
            prev_phase: Phase::Build,
            unlocked_towers: [true, false, false, false],
            mods: Modifiers::default(),
            card_choices: Vec::new(),
            expand_choices: Vec::new(),
            selected_tile: None,
            selected_tower: None,
            hover_tile: None,
            use_external_ui: true,
            spawn_queue: Vec::new(),
            spawn_timer: 0.0,
            next_id: 1,
            cube_bob: 0.0,
            cube_hop: 0.0,
            cube_angle: 0.52,
            cube_flash: 0.0,
            cube_quip: "Um... click a tile to build.".to_string(),
            cube_quip_timer: 4.0,
            cube_hurt_timer: 0.0,
            quip_idx: 0,
        };
        g.reset_world();
        g.phase = Phase::Title;
        g.camera.target = Vec3::new(0.15, 1.25, 0.15);
        g.camera.pitch = 0.42;
        g.camera.distance = 7.6;
        g
    }

    pub fn start_new_run(&mut self) {
        let seed = self.rng.next_u64() ^ 0xCAFE_BABE_1337_0042;
        self.rng = Rng::new(seed);
        self.reset_world();
        self.phase = Phase::Build;
        // Start from Title hero framing so camera eases smoothly out to tactical view
        self.camera.target = Vec3::new(0.15, 1.15, 0.15);
        self.camera.pitch = 0.46;
        self.camera.distance = if self.is_portrait() { 11.2 } else { 8.4 };
        self.cube_quip_timer = 0.0;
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
        self.drafted_cards.clear();

        self.wave = 0;
        self.gold = 135 + (self.meta.up_gold as i32) * 30;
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
        self.mods.dmg_mult += self.meta.up_damage as f32 * 0.10;
        self.mods.elev_bonus += self.meta.up_elev as f32 * 0.08;
        self.selected_tile = None;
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
        self.shake = 0.0;
        self.cube_hop = 0.0;
        self.cube_angle = 0.52;
        self.cube_flash = 0.0;
        self.cube_hurt_timer = 0.0;

        // Central Frost Keep where The Cube sits as pure mascot
        self.tiles.insert(
            GridPos::new(0, 0),
            Tile {
                kind: TileKind::Keep,
                height: 3,
                variant: 0,
            },
        );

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

        let mut path: Vec<GridPos> = initial_path.iter().rev().copied().collect();
        path.push(GridPos::new(0, 0));
        self.lanes.push(Lane {
            path,
            split_from: None,
        });

        for x in -2..=6 {
            for y in -2..=3 {
                let p = GridPos::new(x, y);
                if p.dist_sq(GridPos::new(0, 0)) <= 20 || p.dist_sq(GridPos::new(3, 1)) <= 7 {
                    self.reveal_tile_if_empty(p);
                }
            }
        }
        // Guarantee strong tactical high-ground perches right beside the initial bend
        for hp in [GridPos::new(2, -1), GridPos::new(2, 1), GridPos::new(1, 1)] {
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
        self.cube_quip_timer = 3.6;
        self.sfx_queue.push(Sfx::CubeQuip);
    }

    fn say_random_quip(&mut self) {
        let q = CUBE_QUIPS[self.quip_idx % CUBE_QUIPS.len()];
        self.quip_idx += 1;
        self.say_quip(q);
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
            format!("Wave {} • Dracula Boss", nw)
        } else if nw >= 7 {
            format!("Wave {} • {} Armored + Shielded", nw, total)
        } else if nw >= 4 {
            format!("Wave {} • {} Shielded Imps", nw, total)
        } else if nw >= 2 {
            format!("Wave {} • {} Armored Beetles", nw, total)
        } else {
            format!("Wave {} • {} Bats", nw, total)
        }
    }

    pub fn is_buildable(&self, pos: GridPos) -> bool {
        let Some(tile) = self.tiles.get(&pos) else {
            return false;
        };
        (tile.kind == TileKind::Grass || tile.kind == TileKind::Pine)
            && !self.towers.iter().any(|t| t.pos == pos)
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
        dmg *= 1.0 + (height.max(0) as f32) * self.mods.elev_bonus;
        dmg
    }

    pub fn tower_damage_for(&self, t: &Tower) -> f32 {
        let mut dmg = self.tower_damage(t.kind, t.height, t.level);
        match (t.kind, t.branch) {
            (TowerKind::Ballista, TowerBranch::B) => dmg *= 1.55,
            (TowerKind::Prism, TowerBranch::A) => dmg *= 1.60,
            _ => {}
        }
        dmg
    }

    pub fn tower_multipliers_for(&self, t: &Tower) -> (f32, f32, f32) {
        let (mut hp, mut ar, mut sh) = t.kind.dmg_profile();
        hp *= self.mods.vs_hp_mult;
        ar *= self.mods.vs_armor_mult;
        sh *= self.mods.vs_shield_mult;
        match (t.kind, t.branch) {
            (TowerKind::Mortar, TowerBranch::B) => hp *= 1.70,
            (TowerKind::Prism, TowerBranch::B) => sh *= 1.80,
            (TowerKind::Shredder, TowerBranch::B) => ar *= 1.90,
            _ => {}
        }
        (hp, ar, sh)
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

    pub fn has_card(&self, id: CardId) -> bool {
        self.drafted_cards.iter().any(|c| c.0 == id)
    }

    pub fn update(&mut self, dt_raw: f32, input: &InputState) {
        let dt_ui = dt_raw.min(0.05);
        self.time += dt_ui;
        self.cube_bob = (self.time * 3.0).sin();
        self.cube_hop = (self.cube_hop - dt_ui * 5.0).max(0.0);
        self.cube_flash = (self.cube_flash - dt_ui * 4.0).max(0.0);
        self.cube_hurt_timer = (self.cube_hurt_timer - dt_ui * 3.0).max(0.0);
        self.shake = (self.shake - dt_ui * 24.0).max(0.0);
        if self.cube_quip_timer > 0.0 {
            self.cube_quip_timer = (self.cube_quip_timer - dt_ui).max(0.0);
        }

        // Camera controls
        if self.phase == Phase::Title {
            // Iconic closer hero diorama shot centered on The Cube & Frost Keep
            let goal_t = Vec3::new(0.15, 1.25, 0.15);
            let goal_d = if self.is_portrait() { 10.2 } else { 7.6 };
            let goal_p = 0.42;
            let k = (dt_ui * 5.0).min(1.0);
            self.camera.target.x += (goal_t.x - self.camera.target.x) * k;
            self.camera.target.y += (goal_t.y - self.camera.target.y) * k;
            self.camera.target.z += (goal_t.z - self.camera.target.z) * k;
            self.camera.distance += (goal_d - self.camera.distance) * k;
            self.camera.pitch += (goal_p - self.camera.pitch) * k;
            self.camera.yaw = 0.7854 + (self.time * 0.18).sin() * 0.34;
        } else {
            // Smoothly ease camera from Title close-up out to tactical framing on run start
            if self.wave == 0 && self.towers.is_empty() && self.time < 600.0 && input.scroll.abs() < 0.001 && !input.right_down && input.pan_x == 0.0 && input.pan_y == 0.0 {
                let goal_t = Vec3::new(1.6, 0.45, 0.6);
                let goal_d = if self.is_portrait() { 17.2 } else { 13.0 };
                let goal_p = 0.74;
                let dist_err = (self.camera.distance - goal_d).abs();
                if dist_err > 0.04 {
                    let k = (dt_ui * 4.5).min(1.0);
                    self.camera.target.x += (goal_t.x - self.camera.target.x) * k;
                    self.camera.target.y += (goal_t.y - self.camera.target.y) * k;
                    self.camera.target.z += (goal_t.z - self.camera.target.z) * k;
                    self.camera.distance += (goal_d - self.camera.distance) * k;
                    self.camera.pitch += (goal_p - self.camera.pitch) * k;
                }
            }
            self.camera.yaw += input.orbit_delta;
            self.camera.pitch = (self.camera.pitch + input.pitch_delta).clamp(0.40, 1.22);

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

        match self.phase {
            Phase::Title => {
                self.cube_angle = 0.52 + (self.time * 0.4).sin() * 0.35;
                if input.key_space {
                    self.start_new_run();
                }
                return;
            }
            Phase::TechTree => {
                if input.key_escape {
                    self.phase = Phase::Title;
                }
                return;
            }
            Phase::ChooseBranch => {
                if input.key_1 {
                    self.ui_action(12, 0);
                } else if input.key_2 {
                    self.ui_action(12, 1);
                }
                self.update_particles(dt_ui);
                return;
            }
            Phase::GameOver | Phase::Victory => {
                if input.key_space {
                    self.start_new_run();
                }
                self.update_particles(dt_ui);
                return;
            }
            Phase::DraftCard => {
                if input.key_1 {
                    self.ui_action(10, 0);
                } else if input.key_2 {
                    self.ui_action(10, 1);
                } else if input.key_3 {
                    self.ui_action(10, 2);
                }
                self.update_particles(dt_ui);
                return;
            }
            Phase::ExpandPath => {
                self.hover_tile = self.pick_tile(input.mouse_x, input.mouse_y);
                if input.key_1 {
                    self.ui_action(11, 0);
                } else if input.key_2 {
                    self.ui_action(11, 1);
                } else if input.key_3 {
                    self.ui_action(11, 2);
                } else if input.left_click {
                    if let Some(hp) = self.hover_tile {
                        if let Some(idx) = self
                            .expand_choices
                            .iter()
                            .position(|c| c.anchor_pos == hp || c.portal_pos == hp)
                        {
                            self.ui_action(11, idx as u32);
                        }
                    }
                }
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

    fn handle_play_input(&mut self, input: &InputState) {
        if input.key_escape || input.right_click {
            self.selected_tile = None;
            self.selected_tower = None;
        }

        // Hotkeys [1]-[4]: build directly onto the currently selected tile!
        let hotkeys = [
            (input.key_1, 0usize),
            (input.key_2, 1usize),
            (input.key_3, 2usize),
            (input.key_4, 3usize),
        ];
        for (pressed, idx) in hotkeys {
            if pressed && self.unlocked_towers[idx] {
                if let Some(pos) = self.selected_tile {
                    if self.try_build_tower(TowerKind::ALL[idx], pos) {
                        self.selected_tile = None;
                    }
                }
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

        if input.key_space && self.phase == Phase::Build && (!self.towers.is_empty() || self.wave > 0) {
            self.start_next_wave();
            return;
        }

        self.hover_tile = self.pick_tile(input.mouse_x, input.mouse_y);

        if !input.left_click {
            return;
        }

        // Click on 3D world -> open contextual tower inspector OR contextual build popover!
        if let Some(pos) = self.hover_tile {
            if let Some(existing) = self.towers.iter().find(|t| t.pos == pos) {
                self.selected_tower = Some(existing.id);
                self.selected_tile = None;
            } else if self.is_buildable(pos) {
                if self.selected_tile == Some(pos) {
                    self.selected_tile = None;
                } else {
                    self.selected_tile = Some(pos);
                    self.selected_tower = None;
                }
            } else {
                self.selected_tile = None;
                self.selected_tower = None;
            }
        } else {
            self.selected_tile = None;
            self.selected_tower = None;
        }
    }

    pub fn try_build_tower(&mut self, kind: TowerKind, pos: GridPos) -> bool {
        if !self.is_buildable(pos) {
            return false;
        }
        let tile = self.tiles.get(&pos).cloned().unwrap();
        let cost = self.tower_cost(kind);
        if self.gold < cost {
            self.spawn_float(
                pos.x as f32,
                pos.y as f32,
                tile.height as f32 + 1.1,
                "Not enough gold".into(),
                0xFFF4_3F5E,
            );
            return false;
        }

        self.gold -= cost;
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
        // Keep the board calm after building — don't immediately pop open an upgrade box!
        self.selected_tower = None;
        self.selected_tile = None;
        self.sfx_queue.push(Sfx::Build);
        self.spawn_burst(pos.x as f32, pos.y as f32, tile.height as f32 + 0.5, 14, 0xFF5E_EAD4);
        self.spawn_float(
            pos.x as f32,
            pos.y as f32,
            tile.height as f32 + 1.4,
            format!("-{}g", cost),
            0xFFFDE047,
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
        self.spawn_burst(tx, ty, tz + 0.8, 18, 0xFFFDE047);
        self.spawn_float(tx, ty, tz + 1.7, format!("Lv {}", lv), 0xFFFDE047);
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
            format!("+{}g", refund),
            0xFF4A_DE80,
        );
        true
    }

    pub fn start_next_wave(&mut self) {
        if self.phase != Phase::Build {
            return;
        }
        self.wave += 1;
        self.phase = Phase::Wave;
        self.selected_tile = None;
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
            let delay = (0.76 - self.wave as f32 * 0.024).max(0.28);
            self.spawn_queue.push((lane, kind, delay));
        }

        if self.wave % 10 == 0 {
            self.say_quip("Um... is that Dracula?");
        } else if self.wave == 1 || self.rng.chance(0.35) {
            self.say_random_quip();
        }
        self.sfx_queue.push(Sfx::WaveStart);
    }

    fn spawn_enemy(&mut self, lane_idx: usize, kind: EnemyKind) {
        let Some(lane) = self.lanes.get(lane_idx) else {
            return;
        };
        let scale = 1.0
            + (self.wave.saturating_sub(1) as f32) * 0.26
            + ((self.wave as f32).powf(1.75) * 0.075);

        // True 3-layer defenses: (health, armor_hp, shield_hp, speed, reward, keep_dmg)
        let (hp0, arm0, shd0, speed, reward, keep_dmg) = match kind {
            EnemyKind::Bat => (54.0, 0.0, 0.0, 1.58, 5, 8),
            EnemyKind::Beetle => (74.0, 68.0, 0.0, 1.12, 7, 12),
            EnemyKind::Imp => (58.0, 0.0, 64.0, 1.88, 8, 10),
            EnemyKind::Knight => (165.0, 145.0, 95.0, 0.85, 16, 22),
            EnemyKind::Dracula => (960.0, 620.0, 520.0, 0.74, 100, 50),
        };
        let max_hp = hp0 * scale;
        let max_armor = arm0 * scale;
        let max_shield = shd0 * scale;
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
            armor_hp: max_armor,
            max_armor,
            shield_hp: max_shield,
            max_shield,
            shield_regen_delay: 0.0,
            speed,
            reward,
            keep_dmg,
            slow_timer: 0.0,
            slow_factor: 1.0,
            hit_flash: 0.0,
            bob_phase: self.rng.next_f32() * 6.28,
            x: p0.x as f32,
            y: p0.y as f32,
            z: z0,
        });
    }

    fn step_sim(&mut self, dt: f32) {
        if self.phase == Phase::Wave && !self.spawn_queue.is_empty() {
            self.spawn_timer -= dt;
            if self.spawn_timer <= 0.0 {
                let (lane, kind, delay) = self.spawn_queue.remove(0);
                self.spawn_enemy(lane, kind);
                self.spawn_timer = delay;
            }
        }

        // Advance enemies + shield regeneration
        let mut reached_keep: Vec<(i32, f32, f32, f32)> = Vec::new();
        let mut closest_enemy_dir: Option<(f32, f32, f32)> = None;
        for e in &mut self.enemies {
            e.hit_flash = (e.hit_flash - dt * 5.0).max(0.0);
            e.bob_phase += dt * 7.0;
            if e.slow_timer > 0.0 {
                e.slow_timer -= dt;
                if e.slow_timer <= 0.0 {
                    e.slow_factor = 1.0;
                }
            }
            if e.max_shield > 0.0 && e.shield_hp < e.max_shield {
                e.shield_regen_delay -= dt;
                if e.shield_regen_delay <= 0.0 {
                    e.shield_hp = (e.shield_hp + e.max_shield * 0.07 * dt).min(e.max_shield);
                }
            }

            if let Some(lane) = self.lanes.get(e.lane) {
                let max_prog = (lane.path.len().saturating_sub(1)) as f32;
                e.progress += e.speed * e.slow_factor * dt;
                if e.progress >= max_prog {
                    reached_keep.push((e.keep_dmg, e.x, e.y, e.z));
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
                    let d2 = e.x * e.x + e.y * e.y;
                    if closest_enemy_dir.map(|c| d2 < c.2).unwrap_or(true) {
                        closest_enemy_dir = Some((e.x, e.y, d2));
                    }
                }
            }
        }

        // Pure Mascot Cube smoothly turns his shades to watch the closest approaching enemy!
        if let Some((ex, ey, _)) = closest_enemy_dir {
            let target_ang = ey.atan2(ex);
            let mut diff = target_ang - self.cube_angle;
            while diff > std::f32::consts::PI {
                diff -= std::f32::consts::TAU;
            }
            while diff < -std::f32::consts::PI {
                diff += std::f32::consts::TAU;
            }
            self.cube_angle += diff * (dt * 4.5).min(1.0);
        }

        for (dmg, ex, ey, ez) in reached_keep {
            self.keep_hp = (self.keep_hp - dmg).max(0);
            self.shake = 11.0;
            self.cube_hop = 0.85;
            self.cube_hurt_timer = 1.0;
            self.sfx_queue.push(Sfx::KeepHit);
            self.spawn_burst(ex, ey, ez + 0.5, 16, 0xFFF4_3F5E);
            self.spawn_float(0.0, 0.0, 4.4, format!("-{} HP", dmg), 0xFFF4_3F5E);
            if self.keep_hp <= 0 {
                self.finish_run(false);
                return;
            }
        }
        self.enemies.retain(|e| e.hp > 0.0);

        // Tower targeting & firing (100% of damage comes from YOUR towers!)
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
            let Some(ei) = self.find_target(pos, range, mode) else {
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
            let (m_hp, m_ar, m_sh) = self.tower_multipliers_for(&self.towers[ti]);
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
                        0.55
                    } else {
                        0.34 + self.mods.slow_bonus
                    };
                    self.damage_enemy(eid, dmg, m_hp, m_ar, m_sh, slow, is_crit, id);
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
                        duration: (dx.hypot(dy) / 11.5).clamp(0.09, 0.36),
                        damage: dmg,
                        mult_hp: m_hp,
                        mult_armor: m_ar,
                        mult_shield: m_sh,
                        splash: 0.0,
                        slow: self.mods.slow_bonus,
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
                        duration: 0.54,
                        damage: dmg,
                        mult_hp: m_hp,
                        mult_armor: m_ar,
                        mult_shield: m_sh,
                        splash: 1.55 + self.mods.splash_bonus + extra_splash,
                        slow: 0.22 + self.mods.slow_bonus + extra_slow,
                        is_crit,
                        tower_id: id,
                    });
                    self.sfx_queue.push(Sfx::Mortar);
                }
                TowerKind::Shredder => {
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
                        duration: (dx.hypot(dy) / 9.5).clamp(0.11, 0.32),
                        damage: dmg,
                        mult_hp: m_hp,
                        mult_armor: m_ar,
                        mult_shield: m_sh,
                        splash: 0.0,
                        slow: 0.0,
                        is_crit,
                        tower_id: id,
                    });
                    self.sfx_queue.push(Sfx::Shred);
                }
            }
        }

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
                ProjKind::MortarShell => 2.7 * f * (1.0 - f) * 4.0,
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
                    color: 0xFF38_BDF8,
                });
                self.spawn_burst(p.tx, p.ty, p.tz, 14, 0xFF38_BDF8);
                let hit_ids: Vec<u32> = self
                    .enemies
                    .iter()
                    .filter(|e| (e.x - p.tx).hypot(e.y - p.ty) <= p.splash)
                    .map(|e| e.id)
                    .collect();
                for eid in hit_ids {
                    self.damage_enemy(
                        eid,
                        p.damage,
                        p.mult_hp,
                        p.mult_armor,
                        p.mult_shield,
                        p.slow,
                        p.is_crit,
                        p.tower_id,
                    );
                }
                self.shake = self.shake.max(3.2);
            } else {
                self.damage_enemy(
                    p.target_id,
                    p.damage,
                    p.mult_hp,
                    p.mult_armor,
                    p.mult_shield,
                    p.slow,
                    p.is_crit,
                    p.tower_id,
                );
            }
        }

        self.update_particles(dt);

        if self.phase == Phase::Wave && self.spawn_queue.is_empty() && self.enemies.is_empty() {
            let crystal_count = self
                .tiles
                .values()
                .filter(|t| t.kind == TileKind::Crystal)
                .count() as i32;
            let interest = ((self.gold as f32) * self.mods.interest_rate).round() as i32;
            let wave_bonus = (22 + self.wave as i32 * 6 + self.lanes.len() as i32 * 10)
                + crystal_count * (3 + self.mods.crystal_bonus)
                + interest;
            self.gold += wave_bonus;
            self.score += self.wave * 100;
            self.cube_hop = 1.0; // Cube celebrates wave clear!
            self.spawn_float(
                0.0,
                0.0,
                4.5,
                format!("+{}g Wave", wave_bonus),
                0xFFFDE047,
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
                TargetMode::Strong => e.hp + e.armor_hp + e.shield_hp,
                TargetMode::MostArmor => e.armor_hp * 10.0 + e.progress,
                TargetMode::MostShield => e.shield_hp * 10.0 + e.progress,
                TargetMode::Close => -d2,
            };
            if s > best_score {
                best_score = s;
                best_idx = Some(i);
            }
        }
        best_idx
    }

    /// True 3-layer cascading damage: Shield (Cyan) -> Armor (Amber) -> Health (Red)!
    fn damage_enemy(
        &mut self,
        enemy_id: u32,
        base_dmg: f32,
        mult_hp: f32,
        mult_armor: f32,
        mult_shield: f32,
        slow: f32,
        is_crit: bool,
        tower_id: u32,
    ) {
        let mut died = None;
        if let Some(e) = self.enemies.iter_mut().find(|e| e.id == enemy_id) {
            let mut rem = base_dmg;
            let mut total_dealt = 0.0;
            let mut hit_col = 0xFFFF_FFFF;

            // Layer 1: Shield
            if e.shield_hp > 0.0 && rem > 0.0 {
                let eff = rem * mult_shield;
                let take = eff.min(e.shield_hp);
                e.shield_hp -= take;
                rem -= take / mult_shield.max(0.1);
                total_dealt += take;
                e.shield_regen_delay = 3.6;
                hit_col = 0xFF38_BDF8;
            }
            // Layer 2: Armor
            if e.armor_hp > 0.0 && rem > 0.0 {
                let eff = rem * mult_armor;
                let take = eff.min(e.armor_hp);
                e.armor_hp -= take;
                rem -= take / mult_armor.max(0.1);
                total_dealt += take;
                if hit_col == 0xFFFF_FFFF {
                    hit_col = 0xFFF5_9E0B;
                }
            }
            // Layer 3: Health
            if rem > 0.0 {
                let eff = rem * mult_hp;
                e.hp -= eff;
                total_dealt += eff;
            }

            e.hit_flash = 1.0;
            if slow > 0.0 {
                e.slow_factor = e.slow_factor.min((1.0 - slow).clamp(0.32, 0.95));
                e.slow_timer = 1.8;
            }
            if is_crit || self.rng.chance(0.42) {
                self.floats.push(FloatText {
                    x: e.x,
                    y: e.y,
                    z: e.z + 1.0,
                    vz: 1.4,
                    life: 0.55,
                    max_life: 0.55,
                    text: if is_crit {
                        format!("{}!", total_dealt as i32)
                    } else {
                        format!("{}", total_dealt as i32)
                    },
                    color: if is_crit { 0xFFFDE047 } else { hit_col },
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
            let lane_mult = 1.0 + (self.lanes.len().saturating_sub(1) as f32) * 0.15;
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
                let bonus_g = 25 + (self.run_level as i32) * 8;
                self.gold += bonus_g;
                self.mods.dmg_mult += 0.05;
                self.spawn_float(
                    0.0,
                    0.0,
                    5.0,
                    format!("Lv {} +{}g", self.run_level, bonus_g),
                    0xFFA8_55F7,
                );
                self.sfx_queue.push(Sfx::Upgrade);
            }
            if tower_id != 0 {
                if let Some(t) = self.towers.iter_mut().find(|t| t.id == tower_id) {
                    t.kills += 1;
                }
            }
            self.sfx_queue.push(Sfx::Kill);
            self.spawn_burst(ex, ey, ez + 0.4, 12, 0xFFA8_55F7);
            self.spawn_float(ex, ey, ez + 1.3, format!("+{}g", gold), 0xFFFDE047);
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
            life: 0.85,
            max_life: 0.85,
            text,
            color,
        });
    }

    /// True Prerequisite Card Tree: Tier-2 synergies unlock only once their prerequisite card/tower is drafted!
    fn generate_card_choices(&mut self) {
        let mut pool = vec![
            Card {
                id: CardId::HealthBane,
                title: "Hollow Points",
                subtitle: "Tier I • Health",
                stat_line: "+25% vs Health",
                tier: 1,
                accent: 0xFFF4_3F5E,
            },
            Card {
                id: CardId::ArmorBreaker,
                title: "Rending Steel",
                subtitle: "Tier I • Armor",
                stat_line: "+28% vs Armor",
                tier: 1,
                accent: 0xFFF5_9E0B,
            },
            Card {
                id: CardId::ShieldDisruptor,
                title: "Arc Capacitors",
                subtitle: "Tier I • Shield",
                stat_line: "+28% vs Shield",
                tier: 1,
                accent: 0xFF38_BDF8,
            },
            Card {
                id: CardId::RapidReload,
                title: "Quick Crank",
                subtitle: "Tier I • Speed",
                stat_line: "+18% Fire Rate",
                tier: 1,
                accent: 0xFF5E_EAD4,
            },
            Card {
                id: CardId::HighGroundMastery,
                title: "Vantage Mastery",
                subtitle: "Tier I • Elevation",
                stat_line: "+15% DMG / Height",
                tier: 1,
                accent: 0xFF4A_DE80,
            },
            Card {
                id: CardId::Sightlines,
                title: "Long Sightlines",
                subtitle: "Tier I • Range",
                stat_line: "+0.55 Range",
                tier: 1,
                accent: 0xFF93_C5FD,
            },
            Card {
                id: CardId::CritPrecision,
                title: "Sharp Eye",
                subtitle: "Tier I • Critical",
                stat_line: "+12% Crit Chance",
                tier: 1,
                accent: 0xFFFDE047,
            },
            Card {
                id: CardId::GoldBounty,
                title: "Bounty Ledger",
                subtitle: "Tier I • Economy",
                stat_line: "+22% Kill Gold",
                tier: 1,
                accent: 0xFFFB_923C,
            },
            Card {
                id: CardId::KeepFortify,
                title: "Glacial Masonry",
                subtitle: "Tier I • Keep",
                stat_line: "Repair +35 Keep HP",
                tier: 1,
                accent: 0xFF34_D399,
            },
            Card {
                id: CardId::CrystalTax,
                title: "Crystal Tithe",
                subtitle: "Tier I • Economy",
                stat_line: "+6g / Crystal / Wave",
                tier: 1,
                accent: 0xFFC0_84FC,
            },
        ];

        // Tier II Prerequisite Synergy Cards!
        if self.has_card(CardId::HealthBane) {
            pool.push(Card {
                id: CardId::ExecutionerBolts,
                title: "Executioner",
                subtitle: "Tier II • Synergy",
                stat_line: "+45% vs Health • +10% Crit",
                tier: 2,
                accent: 0xFFFB_7185,
            });
        }
        if self.has_card(CardId::ArmorBreaker) || self.unlocked_towers[3] {
            pool.push(Card {
                id: CardId::ShatterArmor,
                title: "Armor Shatter",
                subtitle: "Tier II • Synergy",
                stat_line: "+50% vs Armor",
                tier: 2,
                accent: 0xFFFB_BF24,
            });
        }
        if self.has_card(CardId::ShieldDisruptor) || self.unlocked_towers[2] {
            pool.push(Card {
                id: CardId::OverloadShields,
                title: "Shield Overload",
                subtitle: "Tier II • Synergy",
                stat_line: "+55% vs Shield",
                tier: 2,
                accent: 0xFF22_D3EE,
            });
        }
        if self.unlocked_towers[1] {
            pool.push(Card {
                id: CardId::CryoSplash,
                title: "Cryo Siege",
                subtitle: "Tier II • Mortar",
                stat_line: "+0.70 Splash • +15% Slow",
                tier: 2,
                accent: 0xFF60_A5FA,
            });
        }
        if self.has_card(CardId::GoldBounty) {
            pool.push(Card {
                id: CardId::WarChestInterest,
                title: "War Chest",
                subtitle: "Tier II • Economy",
                stat_line: "+12% Gold Interest / Wave",
                tier: 2,
                accent: 0xFFFACC15,
            });
        }
        if self.unlocked_towers[1] || self.unlocked_towers[2] {
            pool.push(Card {
                id: CardId::Frostbite,
                title: "Deep Frostbite",
                subtitle: "Tier II • Control",
                stat_line: "+18% Global Slow",
                tier: 2,
                accent: 0xFF5E_EAD4,
            });
        }

        let mut choices = Vec::new();
        let locked_order = [
            (
                1,
                Card {
                    id: CardId::UnlockMortar,
                    title: "Frost Mortar",
                    subtitle: "Unlock Tower",
                    stat_line: "1.55× Health • Splash",
                    tier: 2,
                    accent: 0xFF38_BDF8,
                },
            ),
            (
                2,
                Card {
                    id: CardId::UnlockPrism,
                    title: "Prism Obelisk",
                    subtitle: "Unlock Tower",
                    stat_line: "2.25× Shield • Slow Beam",
                    tier: 2,
                    accent: 0xFFC0_84FC,
                },
            ),
            (
                3,
                Card {
                    id: CardId::UnlockShredder,
                    title: "Brass Shredder",
                    subtitle: "Unlock Tower",
                    stat_line: "2.35× Armor • Rapid Saw",
                    tier: 2,
                    accent: 0xFFF5_9E0B,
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

    fn apply_card(&mut self, card: &Card) {
        self.drafted_cards.push((card.id, card.title, card.stat_line, card.accent));
        match card.id {
            CardId::UnlockMortar => {
                self.unlocked_towers[1] = true;
                self.say_quip("Mortar unlocked. Health melter.");
            }
            CardId::UnlockPrism => {
                self.unlocked_towers[2] = true;
                self.say_quip("Prism unlocked. Bye shields.");
            }
            CardId::UnlockShredder => {
                self.unlocked_towers[3] = true;
                self.say_quip("Shredder unlocked. Bye armor.");
            }
            CardId::HealthBane => self.mods.vs_hp_mult += 0.25,
            CardId::ArmorBreaker => self.mods.vs_armor_mult += 0.28,
            CardId::ShieldDisruptor => self.mods.vs_shield_mult += 0.28,
            CardId::RapidReload => self.mods.rate_mult += 0.18,
            CardId::HighGroundMastery => self.mods.elev_bonus += 0.15,
            CardId::Sightlines => self.mods.range_bonus += 0.55,
            CardId::CritPrecision => self.mods.crit_chance = (self.mods.crit_chance + 0.12).min(0.75),
            CardId::GoldBounty => self.mods.gold_mult += 0.22,
            CardId::KeepFortify => self.keep_hp = (self.keep_hp + 35).min(self.keep_max_hp),
            CardId::ExecutionerBolts => {
                self.mods.vs_hp_mult += 0.45;
                self.mods.crit_chance = (self.mods.crit_chance + 0.10).min(0.75);
            }
            CardId::ShatterArmor => self.mods.vs_armor_mult += 0.50,
            CardId::OverloadShields => self.mods.vs_shield_mult += 0.55,
            CardId::CryoSplash => {
                self.mods.splash_bonus += 0.70;
                self.mods.slow_bonus = (self.mods.slow_bonus + 0.15).min(0.55);
            }
            CardId::WarChestInterest => self.mods.interest_rate += 0.12,
            CardId::Frostbite => self.mods.slow_bonus = (self.mods.slow_bonus + 0.18).min(0.55),
            CardId::CrystalTax => self.mods.crystal_bonus += 6,
        }
    }

    fn best_frontier_dir(&mut self, portal: GridPos, avoid: &[GridPos], prefer_sideways: bool) -> Option<(i32, i32)> {
        let mut cands: Vec<((i32, i32), i32)> = Vec::new();
        for (dx, dy) in DIRS {
            let np = portal.add(dx, dy);
            if np == GridPos::new(0, 0) || avoid.contains(&np) {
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
            let dist_gain = np.dist_sq(GridPos::new(0, 0)) - portal.dist_sq(GridPos::new(0, 0));
            let score = if prefer_sideways {
                -dist_gain.abs() + self.rng.range_i32(-2, 4)
            } else {
                dist_gain.clamp(-4, 8) + self.rng.range_i32(-2, 4)
            };
            cands.push(((dx, dy), score));
        }
        cands.sort_by(|a, b| b.1.cmp(&a.1));
        cands.first().map(|c| c.0)
    }

    fn generate_expand_choices(&mut self) {
        let mut choices = Vec::new();
        let mut used_anchors: Vec<GridPos> = Vec::new();
        let can_split = self.lanes.len() < 4 && self.wave >= 2;
        let count = if self.lanes.len() >= 2 { 3 } else { 2 };

        for i in 0..count {
            let lane_index = i % self.lanes.len();
            let portal = self.lanes[lane_index].portal();
            let split = can_split && i == count - 1;
            let dir = self
                .best_frontier_dir(portal, &used_anchors, split)
                .or_else(|| self.best_frontier_dir(portal, &[], split))
                .unwrap_or((1, 0));
            let anchor_pos = portal.add(dir.0, dir.1);
            used_anchors.push(anchor_pos);

            let label = if split {
                format!("Fork Lane {}", lane_index + 1)
            } else {
                format!("Extend Lane {}", lane_index + 1)
            };
            let detail = if split {
                "+15% Kill Gold".into()
            } else {
                "+2 Tiles".into()
            };
            choices.push(ExpandChoice {
                lane_index,
                split,
                label,
                detail,
                preview_dir: dir,
                portal_pos: portal,
                anchor_pos,
            });
        }
        self.expand_choices = choices;
    }

    fn apply_expand(&mut self, choice: &ExpandChoice) {
        if !choice.split && self.lanes[choice.lane_index].path.len() >= 18 {
            return;
        }
        let portal = self.lanes[choice.lane_index].portal();
        let steps = if choice.split { 3 } else { 2 };
        let new_tiles = self.carve_path_from(portal, choice.preview_dir, steps, choice.split);
        if new_tiles.is_empty() {
            return;
        }

        if choice.split {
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
            if let Some(t) = self.tiles.get_mut(&portal) {
                t.kind = TileKind::Path;
            }
            let mut prefix: Vec<GridPos> = new_tiles.iter().rev().copied().collect();
            prefix.extend_from_slice(&self.lanes[choice.lane_index].path);
            self.lanes[choice.lane_index].path = prefix;
        }

        for p in &new_tiles {
            for ox in -2..=2 {
                for oy in -2..=2 {
                    if ox * ox + oy * oy <= 5 {
                        self.reveal_tile_if_empty(p.add(ox, oy));
                    }
                }
            }
        }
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

    fn carve_path_from(
        &mut self,
        start: GridPos,
        first_dir: (i32, i32),
        steps: usize,
        allow_sideways: bool,
    ) -> Vec<GridPos> {
        let mut out = Vec::new();
        let mut cur = start;
        for step_i in 0..steps {
            let next_opt = if step_i == 0 {
                let first_p = cur.add(first_dir.0, first_dir.1);
                let ok = first_p != GridPos::new(0, 0)
                    && !self
                        .tiles
                        .get(&first_p)
                        .map(|t| matches!(t.kind, TileKind::Path | TileKind::Portal | TileKind::Keep))
                        .unwrap_or(false)
                    && !self.towers.iter().any(|t| t.pos == first_p);
                if ok {
                    Some(first_p)
                } else {
                    None
                }
            } else {
                None
            };

            let next = if let Some(p) = next_opt {
                p
            } else {
                let mut candidates: Vec<(GridPos, i32)> = Vec::new();
                for (dx, dy) in DIRS {
                    let np = cur.add(dx, dy);
                    if np == GridPos::new(0, 0) || out.contains(&np) {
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
                    let dist_gain = np.dist_sq(GridPos::new(0, 0)) - cur.dist_sq(GridPos::new(0, 0));
                    let noise = self.rng.range_i32(-4, 6);
                    let score = if allow_sideways {
                        noise
                    } else {
                        dist_gain.clamp(-4, 8) + noise
                    };
                    candidates.push((np, score));
                }
                if candidates.is_empty() {
                    break;
                }
                candidates.sort_by(|a, b| b.1.cmp(&a.1));
                candidates[0].0
            };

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

    pub fn ui_action(&mut self, action: u32, arg: u32) {
        match action {
            1 => self.start_new_run(),
            2 => {
                self.prev_phase = self.phase;
                self.phase = Phase::TechTree;
            }
            3 => {
                self.phase = match self.prev_phase {
                    Phase::GameOver | Phase::Victory => self.prev_phase,
                    _ => Phase::Title,
                };
            }
            4 => {
                if let Some(&node) = MetaNode::ALL.get(arg as usize) {
                    if self.meta.buy(node) {
                        self.sfx_queue.push(Sfx::Upgrade);
                    }
                }
            }
            // 5: Build tower `arg` (0..4) directly onto `selected_tile`!
            5 => {
                let idx = arg as usize;
                if idx < 4 && self.unlocked_towers[idx] {
                    if let Some(pos) = self.selected_tile {
                        self.try_build_tower(TowerKind::ALL[idx], pos);
                    }
                }
            }
            6 => self.start_next_wave(),
            7 => {
                let _ = self.upgrade_selected();
            }
            8 => {
                let _ = self.sell_selected();
            }
            9 => {
                if let Some(id) = self.selected_tower {
                    if let Some(t) = self.towers.iter_mut().find(|t| t.id == id) {
                        t.target_mode = t.target_mode.next();
                    }
                }
            }
            10 => {
                let i = arg as usize;
                if self.phase == Phase::DraftCard && i < self.card_choices.len() {
                    let card = self.card_choices[i].clone();
                    self.apply_card(&card);
                    self.card_choices.clear();
                    self.sfx_queue.push(Sfx::Card);
                    self.generate_expand_choices();
                    self.phase = Phase::ExpandPath;
                }
            }
            11 => {
                let i = arg as usize;
                if self.phase == Phase::ExpandPath && i < self.expand_choices.len() {
                    let choice = self.expand_choices[i].clone();
                    self.apply_expand(&choice);
                    self.expand_choices.clear();
                    self.sfx_queue.push(Sfx::Expand);
                    self.phase = Phase::Build;
                    if choice.split {
                        self.say_quip("Forked lane. +15% kill gold.");
                    }
                }
            }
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
            13 => self.cycle_speed(),
            14 => self.muted = !self.muted,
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
            // 16: Dismiss contextual popover
            16 => {
                self.selected_tile = None;
                self.selected_tower = None;
            }
            // 99: Demo showcase (clean board + 1 Ballista + clicked high-ground tile contextual popover!)
            99 => {
                self.start_new_run();
                self.unlocked_towers = [true, true, true, false];
                self.gold = 260;
                let _ = self.try_build_tower(TowerKind::Ballista, GridPos::new(2, -1));
                self.selected_tower = None;
                self.selected_tile = Some(GridPos::new(2, 1));
            }
            // 98: Demo on-map Expand Frontier state
            98 => {
                self.start_new_run();
                self.wave = 2;
                let _ = self.try_build_tower(TowerKind::Ballista, GridPos::new(2, -1));
                self.selected_tower = None;
                self.selected_tile = None;
                self.generate_expand_choices();
                self.phase = Phase::ExpandPath;
            }
            _ => {}
        }
    }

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

        let mut s = String::with_capacity(3072);
        s.push_str(&format!(
            "{{\"phase\":\"{}\",\"wave\":{},\"maxWaves\":{},\"gold\":{},\"hp\":{},\"maxHp\":{},\"kills\":{},\"lanes\":{},\"towersBuilt\":{},\"speed\":{},\"muted\":{},\"lv\":{},\"xp\":{},\"xpNext\":{},\"biome\":\"{}\",\"nextWave\":\"{}\",\"shards\":{},\"runShards\":{},\"bestWave\":{},\"enemiesLeft\":{}",
            phase_str,
            self.wave,
            MAX_WAVES,
            self.gold,
            self.keep_hp,
            self.keep_max_hp,
            self.kills,
            self.lanes.len(),
            self.towers.len(),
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
            self.enemies.len() + self.spawn_queue.len(),
        ));

        // Contextual Build Popover (ONLY when an empty buildable tile is clicked!)
        s.push_str(",\"selTile\":");
        if let Some(pos) = self.selected_tile {
            if let Some(tile) = self.tiles.get(&pos) {
                let wy = tile_top_y(tile.height) + 0.15;
                if let Some((sx, sy, _)) = vp.project_point(Vec3::new(pos.x as f32, wy, pos.y as f32), vw, vh) {
                    let bonus = (tile.height.max(0) as f32 * self.mods.elev_bonus * 100.0).round() as i32;
                    s.push_str(&format!(
                        "{{\"x\":{:.3},\"y\":{:.3},\"h\":{},\"bonus\":{},\"options\":[",
                        sx / vw,
                        sy / vh,
                        tile.height,
                        bonus
                    ));
                    let mut first = true;
                    for (i, kind) in TowerKind::ALL.iter().enumerate() {
                        if !self.unlocked_towers[i] {
                            continue;
                        }
                        if !first {
                            s.push(',');
                        }
                        first = false;
                        s.push_str(&format!(
                            "{{\"idx\":{},\"name\":\"{}\",\"role\":\"{}\",\"cost\":{},\"rng\":{:.1}}}",
                            i,
                            kind.name(),
                            kind.role_tag(),
                            self.tower_cost(*kind),
                            self.tower_range(*kind, tile.height, 1)
                        ));
                    }
                    s.push_str("]}");
                } else {
                    s.push_str("null");
                }
            } else {
                s.push_str("null");
            }
        } else {
            s.push_str("null");
        }

        // Contextual Tower Inspector Popover (ONLY when an existing tower is clicked!)
        s.push_str(",\"selTower\":");
        if let Some(tid) = self.selected_tower {
            if let Some(t) = self.towers.iter().find(|t| t.id == tid) {
                let wy = tile_top_y(t.height) + 0.45;
                let (sx, sy) = vp
                    .project_point(Vec3::new(t.pos.x as f32, wy, t.pos.y as f32), vw, vh)
                    .map(|p| (p.0 / vw, p.1 / vh))
                    .unwrap_or((0.5, 0.5));
                let ucost = self.upgrade_cost(t);
                let refund = (t.invested as f32 * 0.72) as i32;
                let dmg = self.tower_damage_for(t);
                let (mhp, mar, msh) = self.tower_multipliers_for(t);
                let rng = self.tower_range_for(t);
                s.push_str(&format!(
                    "{{\"x\":{:.3},\"y\":{:.3},\"name\":\"{}\",\"lv\":{},\"branch\":\"{}\",\"kills\":{},\"dmgHp\":{:.0},\"dmgArm\":{:.0},\"dmgShd\":{:.0},\"rng\":{:.1},\"upCost\":{},\"sellGold\":{},\"mode\":\"{}\"}}",
                    sx,
                    sy,
                    t.kind.name(),
                    t.level,
                    t.branch.label(t.kind),
                    t.kills,
                    dmg * mhp,
                    dmg * mar,
                    dmg * msh,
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

        // Draft cards (with Tier badge)
        s.push_str(",\"cards\":[");
        for (i, c) in self.card_choices.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"title\":\"{}\",\"sub\":\"{}\",\"stat\":\"{}\",\"tier\":{},\"accent\":\"#{:06X}\"}}",
                esc_json(c.title),
                esc_json(c.subtitle),
                esc_json(c.stat_line),
                c.tier,
                c.accent & 0x00FF_FFFF
            ));
        }
        s.push(']');

        // On-Map 3D Frontier Expansion Markers (projected straight onto the 3D board!)
        s.push_str(",\"expands\":[");
        for (i, ch) in self.expand_choices.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            let wy = self
                .tiles
                .get(&ch.anchor_pos)
                .map(|t| tile_top_y(t.height))
                .unwrap_or(0.55)
                + 0.45;
            let (sx, sy) = vp
                .project_point(Vec3::new(ch.anchor_pos.x as f32, wy, ch.anchor_pos.y as f32), vw, vh)
                .map(|p| (p.0 / vw, p.1 / vh))
                .unwrap_or((0.5, 0.5));
            s.push_str(&format!(
                "{{\"x\":{:.3},\"y\":{:.3},\"label\":\"{}\",\"detail\":\"{}\",\"split\":{}}}",
                sx,
                sy,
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

        // Collapsible Deck / Build Stats Drawer
        s.push_str(&format!(
            ",\"stats\":{{\"dmg\":{:.0},\"hp\":{:.0},\"arm\":{:.0},\"shd\":{:.0},\"rate\":{:.0},\"crit\":{:.0},\"elev\":{:.0},\"gold\":{:.0},\"interest\":{:.0}}}",
            self.mods.dmg_mult * 100.0,
            self.mods.vs_hp_mult * 100.0,
            self.mods.vs_armor_mult * 100.0,
            self.mods.vs_shield_mult * 100.0,
            self.mods.rate_mult * 100.0,
            self.mods.crit_chance * 100.0,
            self.mods.elev_bonus * 100.0,
            self.mods.gold_mult * 100.0,
            self.mods.interest_rate * 100.0,
        ));
        s.push_str(",\"deck\":[");
        for (i, (_, title, stat, accent)) in self.drafted_cards.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"title\":\"{}\",\"stat\":\"{}\",\"accent\":\"#{:06X}\"}}",
                esc_json(title),
                esc_json(stat),
                accent & 0x00FF_FFFF
            ));
        }
        s.push(']');

        // Meta Tech Tree nodes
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

        // 3-Layer Enemy Defense Bars (Health Red, Armor Amber, Shield Cyan)
        s.push_str(",\"hpBars\":[");
        let mut first_b = true;
        for e in &self.enemies {
            let damaged = e.hp < e.max_hp || e.armor_hp < e.max_armor || e.shield_hp < e.max_shield;
            if damaged || e.kind == EnemyKind::Dracula || e.max_armor > 0.0 || e.max_shield > 0.0 {
                let head_h = if e.kind == EnemyKind::Dracula { 1.18 } else { 0.68 };
                let wy = 0.45 + e.z * 0.42 + head_h;
                if let Some((sx, sy, _)) = vp.project_point(Vec3::new(e.x, wy, e.y), vw, vh) {
                    if !first_b {
                        s.push(',');
                    }
                    first_b = false;
                    let hp_r = (e.hp / e.max_hp.max(1.0)).clamp(0.0, 1.0);
                    let ar_r = if e.max_armor > 0.0 {
                        (e.armor_hp / e.max_armor).clamp(0.0, 1.0)
                    } else {
                        -1.0
                    };
                    let sh_r = if e.max_shield > 0.0 {
                        (e.shield_hp / e.max_shield).clamp(0.0, 1.0)
                    } else {
                        -1.0
                    };
                    s.push_str(&format!(
                        "[{:.3},{:.3},{:.3},{:.3},{:.3},{}]",
                        sx / vw,
                        sy / vh,
                        hp_r,
                        ar_r,
                        sh_r,
                        if e.kind == EnemyKind::Dracula { 1 } else { 0 }
                    ));
                }
            }
        }
        s.push(']');

        // Floating combat numbers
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
        s.push_str("]}");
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
