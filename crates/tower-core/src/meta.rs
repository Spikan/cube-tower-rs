use std::fs;
use std::path::Path;

/// Persistent cross-run progression saved to disk (desktop) or localStorage (web).
#[derive(Clone, Debug, Default)]
pub struct MetaSave {
    pub shards: u32,
    pub best_wave: u32,
    pub total_runs: u32,
    pub total_kills: u32,
    /// Permanent upgrade ranks (0..=5 each)
    pub up_gold: u32,      // +30 starting gold / rank
    pub up_hp: u32,        // +20 keep max HP / rank
    pub up_damage: u32,    // +10% global tower damage / rank
    pub up_xp: u32,        // +20% XP gain / rank
    pub up_elev: u32,      // +8% high-ground bonus / rank
    pub up_discount: u32,  // -6% tower cost / rank
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaNode {
    Gold,
    Hp,
    Damage,
    Xp,
    Elev,
    Discount,
}

impl MetaNode {
    pub const ALL: [MetaNode; 6] = [
        MetaNode::Gold,
        MetaNode::Hp,
        MetaNode::Damage,
        MetaNode::Xp,
        MetaNode::Elev,
        MetaNode::Discount,
    ];

    pub fn name(self) -> &'static str {
        match self {
            MetaNode::Gold => "Starting Gold",
            MetaNode::Hp => "Keep Armor",
            MetaNode::Damage => "Frost Power",
            MetaNode::Xp => "Fast Learner",
            MetaNode::Elev => "Vantage Point",
            MetaNode::Discount => "Bulk Supply",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            MetaNode::Gold => "+30g starting gold per rank",
            MetaNode::Hp => "+20 Max Keep HP per rank",
            MetaNode::Damage => "+10% all tower damage",
            MetaNode::Xp => "+20% run XP gain",
            MetaNode::Elev => "+8% high-ground damage bonus",
            MetaNode::Discount => "-6% tower build cost",
        }
    }

    pub fn accent(self) -> u32 {
        match self {
            MetaNode::Gold => 0xFFF5_9E0B,
            MetaNode::Hp => 0xFF10_B981,
            MetaNode::Damage => 0xFF0E_A5E9,
            MetaNode::Xp => 0xFF8B_5CF6,
            MetaNode::Elev => 0xFF5E_EAD4,
            MetaNode::Discount => 0xFFEC_4899,
        }
    }
}

impl MetaSave {
    const SAVE_PATH: &'static str = "cube_tower_save.txt";

    pub fn rank(&self, node: MetaNode) -> u32 {
        match node {
            MetaNode::Gold => self.up_gold,
            MetaNode::Hp => self.up_hp,
            MetaNode::Damage => self.up_damage,
            MetaNode::Xp => self.up_xp,
            MetaNode::Elev => self.up_elev,
            MetaNode::Discount => self.up_discount,
        }
    }

    pub fn cost(&self, node: MetaNode) -> u32 {
        let r = self.rank(node);
        25 + r * 35
    }

    pub fn buy(&mut self, node: MetaNode) -> bool {
        let r = self.rank(node);
        if r >= 5 {
            return false;
        }
        let c = self.cost(node);
        if self.shards < c {
            return false;
        }
        self.shards -= c;
        match node {
            MetaNode::Gold => self.up_gold += 1,
            MetaNode::Hp => self.up_hp += 1,
            MetaNode::Damage => self.up_damage += 1,
            MetaNode::Xp => self.up_xp += 1,
            MetaNode::Elev => self.up_elev += 1,
            MetaNode::Discount => self.up_discount += 1,
        }
        self.save();
        true
    }

    pub fn parse_str(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.lines() {
            let mut parts = line.split('=');
            let (Some(k), Some(v)) = (parts.next(), parts.next()) else {
                continue;
            };
            let Ok(n) = v.trim().parse::<u32>() else {
                continue;
            };
            match k.trim() {
                "shards" => s.shards = n,
                "best_wave" => s.best_wave = n,
                "total_runs" => s.total_runs = n,
                "total_kills" => s.total_kills = n,
                "up_gold" => s.up_gold = n.min(5),
                "up_hp" => s.up_hp = n.min(5),
                "up_damage" => s.up_damage = n.min(5),
                "up_xp" => s.up_xp = n.min(5),
                "up_elev" | "up_cube" => s.up_elev = n.min(5),
                "up_discount" => s.up_discount = n.min(5),
                _ => {}
            }
        }
        s
    }

    pub fn to_save_string(&self) -> String {
        format!(
            "shards={}\nbest_wave={}\ntotal_runs={}\ntotal_kills={}\nup_gold={}\nup_hp={}\nup_damage={}\nup_xp={}\nup_elev={}\nup_discount={}\n",
            self.shards,
            self.best_wave,
            self.total_runs,
            self.total_kills,
            self.up_gold,
            self.up_hp,
            self.up_damage,
            self.up_xp,
            self.up_elev,
            self.up_discount,
        )
    }

    pub fn load() -> Self {
        if let Ok(text) = fs::read_to_string(Path::new(Self::SAVE_PATH)) {
            Self::parse_str(&text)
        } else {
            Self::default()
        }
    }

    pub fn save(&self) {
        let _ = fs::write(Self::SAVE_PATH, self.to_save_string());
    }
}
