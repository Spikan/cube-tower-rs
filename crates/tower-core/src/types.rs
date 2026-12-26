#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GridPos {
    pub x: i32,
    pub y: i32,
}

impl GridPos {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn add(self, dx: i32, dy: i32) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
        }
    }

    pub fn dist_sq(self, other: GridPos) -> i32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileKind {
    Grass,
    Path,
    Keep,
    Portal,
    Crystal,
    Pine,
}

#[derive(Clone, Debug)]
pub struct Tile {
    pub kind: TileKind,
    pub height: i32,
    pub variant: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TowerKind {
    Ballista,
    Mortar,
    Prism,
    Shredder,
}

impl TowerKind {
    pub const ALL: [TowerKind; 4] = [
        TowerKind::Ballista,
        TowerKind::Mortar,
        TowerKind::Prism,
        TowerKind::Shredder,
    ];

    pub fn name(self) -> &'static str {
        match self {
            TowerKind::Ballista => "BALLISTA",
            TowerKind::Mortar => "MORTAR",
            TowerKind::Prism => "PRISM",
            TowerKind::Shredder => "SHREDDER",
        }
    }

    pub fn short_desc(self) -> &'static str {
        match self {
            TowerKind::Ballista => "FAST ICE BOLT",
            TowerKind::Mortar => "FROST SPLASH",
            TowerKind::Prism => "SLOW BEAM",
            TowerKind::Shredder => "ARMOR PIERCE",
        }
    }

    pub fn base_cost(self) -> i32 {
        match self {
            TowerKind::Ballista => 60,
            TowerKind::Mortar => 110,
            TowerKind::Prism => 130,
            TowerKind::Shredder => 160,
        }
    }

    pub fn base_damage(self) -> f32 {
        match self {
            TowerKind::Ballista => 22.0,
            TowerKind::Mortar => 34.0,
            TowerKind::Prism => 16.0,
            TowerKind::Shredder => 46.0,
        }
    }

    pub fn base_range(self) -> f32 {
        match self {
            TowerKind::Ballista => 3.3,
            TowerKind::Mortar => 4.2,
            TowerKind::Prism => 2.9,
            TowerKind::Shredder => 2.5,
        }
    }

    pub fn base_cooldown(self) -> f32 {
        match self {
            TowerKind::Ballista => 0.62,
            TowerKind::Mortar => 1.65,
            TowerKind::Prism => 0.34,
            TowerKind::Shredder => 1.05,
        }
    }

    pub fn hotkey(self) -> &'static str {
        match self {
            TowerKind::Ballista => "1",
            TowerKind::Mortar => "2",
            TowerKind::Prism => "3",
            TowerKind::Shredder => "4",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetMode {
    First,
    Strong,
    Close,
}

impl TargetMode {
    pub fn next(self) -> Self {
        match self {
            TargetMode::First => TargetMode::Strong,
            TargetMode::Strong => TargetMode::Close,
            TargetMode::Close => TargetMode::First,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TargetMode::First => "FIRST",
            TargetMode::Strong => "STRONG",
            TargetMode::Close => "CLOSE",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TowerBranch {
    None,
    A,
    B,
}

impl TowerBranch {
    pub fn label(self, kind: TowerKind) -> &'static str {
        match (kind, self) {
            (TowerKind::Ballista, TowerBranch::A) => "Twin Bolt",
            (TowerKind::Ballista, TowerBranch::B) => "Frost Sniper",
            (TowerKind::Mortar, TowerBranch::A) => "Cryo Blast",
            (TowerKind::Mortar, TowerBranch::B) => "Cluster Bomb",
            (TowerKind::Prism, TowerBranch::A) => "Chain Beam",
            (TowerKind::Prism, TowerBranch::B) => "Deep Freeze",
            (TowerKind::Shredder, TowerBranch::A) => "Saw Storm",
            (TowerKind::Shredder, TowerBranch::B) => "Armor Break",
            _ => "",
        }
    }

    pub fn desc(self, kind: TowerKind) -> &'static str {
        match (kind, self) {
            (TowerKind::Ballista, TowerBranch::A) => "+60% fire rate",
            (TowerKind::Ballista, TowerBranch::B) => "+55% dmg, +1.2 range",
            (TowerKind::Mortar, TowerBranch::A) => "Heavy slow & +0.7 splash",
            (TowerKind::Mortar, TowerBranch::B) => "+65% blast damage",
            (TowerKind::Prism, TowerBranch::A) => "+55% beam dmg",
            (TowerKind::Prism, TowerBranch::B) => "60% freeze slow",
            (TowerKind::Shredder, TowerBranch::A) => "+45% spin rate",
            (TowerKind::Shredder, TowerBranch::B) => "Double armor pierce",
            _ => "",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Biome {
    SunnyMeadow,
    FrostRidge,
    AmberCanyon,
    GothicEclipse,
}

impl Biome {
    pub fn for_wave(wave: u32) -> Self {
        match wave {
            0..=5 => Biome::SunnyMeadow,
            6..=10 => Biome::FrostRidge,
            11..=15 => Biome::AmberCanyon,
            _ => Biome::GothicEclipse,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Biome::SunnyMeadow => "Sunny Meadow",
            Biome::FrostRidge => "Frost Ridge",
            Biome::AmberCanyon => "Amber Canyon",
            Biome::GothicEclipse => "Gothic Eclipse",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Tower {
    pub id: u32,
    pub kind: TowerKind,
    pub pos: GridPos,
    pub height: i32,
    pub level: u32,
    pub branch: TowerBranch,
    pub invested: i32,
    pub cooldown: f32,
    pub aim_angle: f32,
    pub recoil: f32,
    pub kills: u32,
    pub target_mode: TargetMode,
    pub beam_target: Option<(f32, f32, f32)>,
    pub beam_timer: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Bat,
    Beetle,
    Imp,
    Knight,
    Dracula,
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub id: u32,
    pub kind: EnemyKind,
    pub lane: usize,
    /// Progress in tile indices from portal (0.0) toward keep (path.len()-1).
    pub progress: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub armor: f32,
    pub speed: f32,
    pub reward: i32,
    pub keep_dmg: i32,
    pub slow_timer: f32,
    pub slow_factor: f32,
    pub burn_timer: f32,
    pub hit_flash: f32,
    pub bob_phase: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjKind {
    IceBolt,
    MortarShell,
    ShredDisc,
    CubeShard,
}

#[derive(Clone, Debug)]
pub struct Projectile {
    pub kind: ProjKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub start_x: f32,
    pub start_y: f32,
    pub start_z: f32,
    pub target_id: u32,
    pub tx: f32,
    pub ty: f32,
    pub tz: f32,
    pub t: f32,
    pub duration: f32,
    pub damage: f32,
    pub splash: f32,
    pub slow: f32,
    pub armor_pierce: f32,
    pub is_crit: bool,
    pub tower_id: u32,
}

#[derive(Clone, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub color: u32,
}

#[derive(Clone, Debug)]
pub struct FloatText {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vz: f32,
    pub life: f32,
    pub max_life: f32,
    pub text: String,
    pub color: u32,
}

#[derive(Clone, Debug)]
pub struct Shockwave {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub radius: f32,
    pub max_radius: f32,
    pub life: f32,
    pub max_life: f32,
    pub color: u32,
}

#[derive(Clone, Debug)]
pub struct Lane {
    /// Ordered from Portal (index 0) -> Keep (last index, always (0, 0)).
    pub path: Vec<GridPos>,
    pub split_from: Option<usize>,
}

impl Lane {
    pub fn portal(&self) -> GridPos {
        self.path[0]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardId {
    UnlockMortar,
    UnlockPrism,
    UnlockShredder,
    GlobalDamage,
    GlobalFireRate,
    GlobalRange,
    Frostbite,
    HighGroundMastery,
    CritChance,
    BountyHunter,
    CubeOverdrive,
    KeepRepair,
    BallistaVolley,
    MortarBlast,
    CrystalTax,
}

#[derive(Clone, Debug)]
pub struct Card {
    pub id: CardId,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub stat_line: &'static str,
    pub accent: u32,
}

#[derive(Clone, Debug)]
pub struct ExpandChoice {
    pub lane_index: usize,
    pub split: bool,
    pub label: String,
    pub detail: String,
    pub preview_dir: (i32, i32),
    pub portal_pos: GridPos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Title,
    TechTree,
    Build,
    Wave,
    DraftCard,
    ExpandPath,
    ChooseBranch,
    GameOver,
    Victory,
}

#[derive(Clone, Debug)]
pub struct Modifiers {
    pub dmg_mult: f32,
    pub rate_mult: f32,
    pub range_bonus: f32,
    pub elev_bonus: f32,
    pub crit_chance: f32,
    pub slow_bonus: f32,
    pub gold_mult: f32,
    pub splash_bonus: f32,
    pub ballista_dmg: f32,
    pub cube_rate: f32,
    pub crystal_bonus: i32,
}

impl Default for Modifiers {
    fn default() -> Self {
        Self {
            dmg_mult: 1.0,
            rate_mult: 1.0,
            range_bonus: 0.0,
            elev_bonus: 0.22,
            crit_chance: 0.08,
            slow_bonus: 0.0,
            gold_mult: 1.0,
            splash_bonus: 0.0,
            ballista_dmg: 1.0,
            cube_rate: 1.0,
            crystal_bonus: 0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Sfx {
    Shoot,
    Mortar,
    Laser,
    Shred,
    Hit,
    Kill,
    Build,
    Upgrade,
    Sell,
    Card,
    Expand,
    WaveStart,
    KeepHit,
    Victory,
    GameOver,
    CubeQuip,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct InputState {
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub left_click: bool,
    pub right_click: bool,
    pub left_down: bool,
    pub right_down: bool,
    pub drag_dx: f32,
    pub drag_dy: f32,
    pub scroll: f32,
    pub pan_x: f32,
    pub pan_y: f32,
    pub orbit_delta: f32,
    pub pitch_delta: f32,
    pub key_1: bool,
    pub key_2: bool,
    pub key_3: bool,
    pub key_4: bool,
    pub key_space: bool,
    pub key_escape: bool,
    pub key_speed: bool,
    pub key_upgrade: bool,
    pub key_sell: bool,
    pub key_target: bool,
    pub key_restart: bool,
    pub key_center: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x as f32
            && px < (self.x + self.w) as f32
            && py >= self.y as f32
            && py < (self.y + self.h) as f32
    }
}
