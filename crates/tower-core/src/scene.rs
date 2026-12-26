use crate::math3d::{Mat4, Vec3};
use crate::meshes::MeshId;
use crate::sim::{tile_top_y, Game};
use crate::types::*;

/// 24 floats per 3D instance:
/// `[m0..m15 (Mat4), r, g, b, tint_mix, em_r, em_g, em_b, roughness]`
pub const INSTANCE_FLOATS: usize = 24;

/// 8 floats per dynamic point light:
/// `[x, y, z, radius, r, g, b, intensity]`
pub const LIGHT_FLOATS: usize = 8;
pub const MAX_POINT_LIGHTS: usize = 28;

pub struct Scene3D {
    /// Per-MeshId flat `f32` instance buffers (`count = vec.len() / INSTANCE_FLOATS`)
    pub mesh_instances: Vec<Vec<f32>>,
    /// Flat `f32` dynamic point-light buffer (`count = lights.len() / LIGHT_FLOATS`)
    pub lights: Vec<f32>,
    /// Uniform header (44 floats):
    /// `[0..16] view_proj`, `[16..32] sun_view_proj`,
    /// `[32..35] eye_pos`, `[35] time`,
    /// `[36..39] sun_dir`, `[39] biome_id`,
    /// `[40..43] sky_zenith`, `[43] light_count`
    /// `[44..47] sky_horizon`, `[47] water_level`
    pub globals: [f32; 48],
}

impl Default for Scene3D {
    fn default() -> Self {
        Self::new()
    }
}

impl Scene3D {
    pub fn new() -> Self {
        Self {
            mesh_instances: (0..MeshId::COUNT).map(|_| Vec::with_capacity(256)).collect(),
            lights: Vec::with_capacity(MAX_POINT_LIGHTS * LIGHT_FLOATS),
            globals: [0.0; 48],
        }
    }

    #[inline]
    fn push_inst(
        &mut self,
        mesh: MeshId,
        mat: Mat4,
        tint: [f32; 4],
        emissive: [f32; 3],
        roughness: f32,
    ) {
        let b = &mut self.mesh_instances[mesh as usize];
        b.extend_from_slice(&mat.m);
        b.extend_from_slice(&tint);
        b.extend_from_slice(&[emissive[0], emissive[1], emissive[2], roughness]);
    }

    #[inline]
    fn push_light(&mut self, pos: Vec3, radius: f32, col: [f32; 3], intensity: f32) {
        if self.lights.len() / LIGHT_FLOATS >= MAX_POINT_LIGHTS {
            return;
        }
        self.lights.extend_from_slice(&[
            pos.x, pos.y, pos.z, radius, col[0], col[1], col[2], intensity,
        ]);
    }

    pub fn build(&mut self, game: &Game) {
        for b in &mut self.mesh_instances {
            b.clear();
        }
        self.lights.clear();

        let aspect = (game.view_w as f32) / (game.view_h.max(1) as f32);
        let shake = if game.shake > 0.05 {
            Vec3::new(
                (game.time * 67.0).sin() * game.shake * 0.018,
                (game.time * 83.0).cos() * game.shake * 0.014,
                (game.time * 73.0).sin() * game.shake * 0.018,
            )
        } else {
            Vec3::default()
        };

        let vp = game.camera.view_proj(aspect, shake);
        let sun_vp = game.camera.sun_view_proj();
        let eye = game.camera.eye(shake);
        let sun_dir = game.camera.sun_dir();
        let biome = game.biome();

        let (biome_id, sky_z, sky_h, biome_tint) = match biome {
            Biome::SunnyMeadow => (
                0.0,
                [0.14, 0.34, 0.62],
                [0.58, 0.76, 0.90],
                [1.0, 1.0, 1.0, 0.0],
            ),
            Biome::FrostRidge => (
                1.0,
                [0.10, 0.24, 0.46],
                [0.52, 0.72, 0.86],
                [0.78, 0.92, 1.0, 0.38],
            ),
            Biome::AmberCanyon => (
                2.0,
                [0.34, 0.16, 0.22],
                [0.88, 0.54, 0.32],
                [0.95, 0.68, 0.42, 0.34],
            ),
            Biome::GothicEclipse => (
                3.0,
                [0.05, 0.03, 0.11],
                [0.24, 0.12, 0.34],
                [0.32, 0.24, 0.48, 0.48],
            ),
        };

        // 1. Terrain blocks & props
        for (pos, tile) in &game.tiles {
            let wx = pos.x as f32;
            let wz = pos.y as f32;
            let wy = tile_top_y(tile.height);

            let is_guide = game.phase == Phase::Build
                && game.wave == 0
                && game.towers.is_empty()
                && game.selected_tile.is_none()
                && *pos == GridPos::new(2, -1);
            let is_selected = game.selected_tile == Some(*pos)
                && matches!(game.phase, Phase::Build | Phase::Wave);
            let is_hover = game.hover_tile == Some(*pos)
                && matches!(game.phase, Phase::Build | Phase::Wave);
            let tint = biome_tint;
            let mut em = [0.0, 0.0, 0.0];
            if is_selected {
                em = if tile.height >= 2 {
                    [0.45, 0.36, 0.08]
                } else {
                    [0.12, 0.44, 0.56]
                };
            } else if is_guide {
                let p = (game.time * 3.4).sin() * 0.5 + 0.5;
                em = [0.35 + p * 0.30, 0.28 + p * 0.22, 0.06];
            } else if is_hover {
                let buildable = (tile.kind == TileKind::Grass || tile.kind == TileKind::Pine)
                    && !game.towers.iter().any(|t| t.pos == *pos);
                if buildable {
                    em = if tile.height >= 2 {
                        [0.30, 0.25, 0.08]
                    } else {
                        [0.14, 0.30, 0.38]
                    };
                } else {
                    em = [0.16, 0.20, 0.26];
                }
            }

            let base_mesh = match tile.kind {
                TileKind::Keep => MeshId::TerrainKeep,
                TileKind::Path | TileKind::Portal => MeshId::TerrainPath,
                TileKind::Grass | TileKind::Pine | TileKind::Crystal => {
                    if tile.height >= 2 {
                        MeshId::TerrainHigh
                    } else {
                        MeshId::TerrainGrass
                    }
                }
            };
            // Slight deterministic 90-deg rotation on grass/path blocks to break repetition
            let yaw = if matches!(tile.kind, TileKind::Grass | TileKind::Path) {
                (tile.variant as f32) * std::f32::consts::FRAC_PI_2
            } else {
                0.0
            };
            let mat = Mat4::trs(Vec3::new(wx, wy, wz), yaw, 0.0, 0.0, Vec3::new(1.0, 1.0, 1.0));
            self.push_inst(base_mesh, mat, tint, em, 0.78);

            match tile.kind {
                TileKind::Keep => {
                    self.push_light(Vec3::new(wx, wy + 0.55, wz), 3.4, [0.22, 0.85, 1.0], 1.45);
                }
                TileKind::Portal => {
                    let pulse = (game.time * 3.5).sin() * 0.15 + 1.0;
                    // Face portal archway toward the next tile in its lane
                    let mut p_yaw = 0.0;
                    for lane in &game.lanes {
                        if lane.path.first() == Some(pos) && lane.path.len() >= 2 {
                            let nxt = lane.path[1];
                            let dx = (nxt.x - pos.x) as f32;
                            let dz = (nxt.y - pos.y) as f32;
                            p_yaw = dx.atan2(dz);
                            break;
                        }
                    }
                    let pm = Mat4::trs(
                        Vec3::new(wx, wy, wz),
                        p_yaw,
                        0.0,
                        0.0,
                        Vec3::new(1.0, 1.0, 1.0),
                    );
                    self.push_inst(
                        MeshId::PortalArch,
                        pm,
                        [1.0, 1.0, 1.0, 0.0],
                        [0.42 * pulse, 0.16 * pulse, 0.78 * pulse],
                        0.45,
                    );
                    self.push_light(
                        Vec3::new(wx, wy + 0.45, wz),
                        3.2,
                        [0.72, 0.25, 1.0],
                        1.7 * pulse,
                    );
                }
                TileKind::Pine => {
                    let sway = (game.time * 1.8 + wx * 0.7 + wz * 1.1).sin() * 0.035;
                    let sc = 0.92 + (tile.variant as f32) * 0.06;
                    let pm = Mat4::trs(
                        Vec3::new(wx, wy, wz),
                        tile.variant as f32 * 1.1,
                        sway,
                        sway * 0.7,
                        Vec3::new(sc, sc, sc),
                    );
                    self.push_inst(MeshId::PropPine, pm, tint, [0.0, 0.0, 0.0], 0.85);
                }
                TileKind::Crystal => {
                    let glow = (game.time * 2.8 + wx).sin() * 0.2 + 0.9;
                    let pm = Mat4::trs(
                        Vec3::new(wx, wy, wz),
                        tile.variant as f32 * 0.9,
                        0.0,
                        0.0,
                        Vec3::new(1.0, 1.0, 1.0),
                    );
                    self.push_inst(
                        MeshId::PropCrystal,
                        pm,
                        [1.0, 1.0, 1.0, 0.0],
                        [0.25 * glow, 0.95 * glow, 1.25 * glow],
                        0.15,
                    );
                    self.push_light(
                        Vec3::new(wx, wy + 0.35, wz),
                        2.4,
                        [0.2, 0.9, 1.0],
                        1.0 * glow,
                    );
                }
                _ => {}
            }
        }

        // 2. 3D Range Ring preview on selected tower OR clicked buildable tile
        let ring_spec = if let Some(id) = game.selected_tower {
            game.towers.iter().find(|t| t.id == id).map(|t| {
                (
                    t.pos,
                    t.height,
                    game.tower_range_for(t),
                    [0.30, 0.92, 1.0],
                )
            })
        } else if let Some(pos) = game.selected_tile {
            game.tiles.get(&pos).map(|tile| {
                let col = if tile.height >= 2 {
                    [0.98, 0.84, 0.28]
                } else {
                    [0.35, 0.95, 0.80]
                };
                (
                    pos,
                    tile.height,
                    game.tower_range(TowerKind::Ballista, tile.height, 1),
                    col,
                )
            })
        } else {
            None
        };
        if let Some((rp, rh, radius, rcol)) = ring_spec {
            let wy = tile_top_y(rh) + 0.03;
            let rm = Mat4::trs(
                Vec3::new(rp.x as f32, wy, rp.y as f32),
                0.0,
                0.0,
                0.0,
                Vec3::new(radius, 1.0, radius),
            );
            self.push_inst(
                MeshId::RangeRing,
                rm,
                [rcol[0], rcol[1], rcol[2], 1.0],
                [rcol[0] * 0.32, rcol[1] * 0.32, rcol[2] * 0.32],
                0.3,
            );
        }

        // 2B. On-Map 3D Frontier Expansion Beacons during ExpandPath!
        if game.phase == Phase::ExpandPath {
            let pulse = (game.time * 4.2).sin() * 0.5 + 0.5;
            for ch in &game.expand_choices {
                let wy = game
                    .tiles
                    .get(&ch.anchor_pos)
                    .map(|t| tile_top_y(t.height))
                    .unwrap_or(0.55)
                    + 0.06;
                let (col, em) = if ch.split {
                    ([0.82, 0.45, 1.0], [1.1 + pulse * 0.6, 0.45, 1.8 + pulse * 0.7])
                } else {
                    ([0.30, 0.88, 1.0], [0.35, 1.15 + pulse * 0.5, 1.7 + pulse * 0.6])
                };
                let rad = 0.46 + pulse * 0.08;
                let bm = Mat4::trs(
                    Vec3::new(ch.anchor_pos.x as f32, wy, ch.anchor_pos.y as f32),
                    0.0,
                    0.0,
                    0.0,
                    Vec3::new(rad, 1.0, rad),
                );
                self.push_inst(
                    MeshId::RangeRing,
                    bm,
                    [col[0], col[1], col[2], 1.0],
                    em,
                    0.15,
                );
                // Floating crystal beacon pillar hovering above the expansion spot
                let pm = Mat4::trs(
                    Vec3::new(ch.anchor_pos.x as f32, wy + 0.25 + pulse * 0.12, ch.anchor_pos.y as f32),
                    game.time * 2.2,
                    0.0,
                    0.0,
                    Vec3::new(0.42, 0.42, 0.42),
                );
                self.push_inst(
                    MeshId::ProjectileShard,
                    pm,
                    [col[0], col[1], col[2], 1.0],
                    em,
                    0.1,
                );
                self.push_light(
                    Vec3::new(ch.anchor_pos.x as f32, wy + 0.6, ch.anchor_pos.y as f32),
                    3.2,
                    col,
                    1.6 + pulse * 0.6,
                );
            }
        }

        // 2C. First-time Wave 0 subtle golden pulse on ONE prime starter plateau so player immediately knows where to click!
        if game.phase == Phase::Build && game.wave == 0 && game.towers.is_empty() && game.selected_tile.is_none() {
            let guide_pos = GridPos::new(2, -1);
            if let Some(tile) = game.tiles.get(&guide_pos) {
                let pulse = (game.time * 3.4).sin() * 0.5 + 0.5;
                let wy = tile_top_y(tile.height) + 0.04;
                let rad = 0.42 + pulse * 0.12;
                let gm = Mat4::trs(
                    Vec3::new(guide_pos.x as f32, wy, guide_pos.y as f32),
                    0.0,
                    0.0,
                    0.0,
                    Vec3::new(rad, 1.0, rad),
                );
                self.push_inst(
                    MeshId::RangeRing,
                    gm,
                    [1.0, 0.86, 0.30, 1.0],
                    [1.2 + pulse * 0.8, 0.95 + pulse * 0.5, 0.20],
                    0.15,
                );
                // Floating golden beacon crystal hovering cleanly above the recommended starter plateau
                let pm = Mat4::trs(
                    Vec3::new(guide_pos.x as f32, wy + 0.38 + pulse * 0.14, guide_pos.y as f32),
                    game.time * 2.2,
                    0.0,
                    0.0,
                    Vec3::new(0.36, 0.36, 0.36),
                );
                self.push_inst(
                    MeshId::ProjectileShard,
                    pm,
                    [1.0, 0.88, 0.32, 1.0],
                    [1.6 + pulse * 0.6, 1.2 + pulse * 0.4, 0.25],
                    0.1,
                );
                self.push_light(
                    Vec3::new(guide_pos.x as f32, wy + 0.65, guide_pos.y as f32),
                    2.8,
                    [1.0, 0.84, 0.28],
                    1.2 + pulse * 0.6,
                );
            }
        }

        // 3. The Cube — physical 3D translucent refractive Ice Cube + 3D matte-black wayfarer shades (NO mouth!)
        {
            let keep_y = tile_top_y(3) + 0.18;
            let bob = game.cube_bob * 0.035;
            let hop = game.cube_hop * 0.22;
            let stretch = 1.0 + game.cube_hop * 0.14;
            let squash = 1.0 - game.cube_hop * 0.08;
            // Convert 2D grid angle (dx, dz) -> OpenGL Y-rotation so +X faces target
            let yaw = -game.cube_angle;
            let pitch = game.cube_hop * 0.16;
            let c_pos = Vec3::new(0.0, keep_y + bob + hop, 0.0);
            let cm = Mat4::trs(
                c_pos,
                yaw,
                0.0,
                pitch,
                Vec3::new(squash * 1.08, stretch * 1.08, squash * 1.08),
            );
            let hurt = game.cube_hurt_timer.clamp(0.0, 1.0);
            let flash = game.cube_flash.clamp(0.0, 1.0);
            let tint = if hurt > 0.05 {
                [1.0, 0.28, 0.35, hurt * 0.7]
            } else {
                [0.72, 0.94, 1.0, 0.0]
            };
            let em = [flash * 0.45, flash * 0.55, flash * 0.65];
            self.push_inst(MeshId::TheCubeBody, cm, tint, em, 0.05);
            self.push_inst(
                MeshId::TheCubeShades,
                cm,
                [1.0, 1.0, 1.0, 0.0],
                [0.0, 0.0, 0.0],
                0.14,
            );
        }

        // 4. Sculpted 3D Towers (static plinth + rotating recoiling 3D turret head!)
        for t in &game.towers {
            let wx = t.pos.x as f32;
            let wz = t.pos.y as f32;
            let wy = tile_top_y(t.height);
            let is_sel = game.selected_tower == Some(t.id);
            let base_em = if is_sel {
                [0.35, 0.28, 0.06]
            } else if t.branch != TowerBranch::None {
                [0.14, 0.06, 0.26]
            } else {
                [0.0, 0.0, 0.0]
            };
            let bm = Mat4::trs(Vec3::new(wx, wy, wz), 0.0, 0.0, 0.0, Vec3::new(1.0, 1.0, 1.0));
            self.push_inst(MeshId::TowerBase, bm, [1.0, 1.0, 1.0, 0.0], base_em, 0.65);

            // Turret yaw & recoil along aim vector
            let rec = t.recoil * 0.075;
            let rx = wx - t.aim_angle.cos() * rec;
            let rz = wz - t.aim_angle.sin() * rec;
            let lv_scale = 1.0 + (t.level.saturating_sub(1) as f32) * 0.055;
            let yaw = match t.kind {
                TowerKind::Prism => game.time * 1.6 + t.id as f32,
                TowerKind::Shredder => game.time * 9.0 + t.id as f32,
                _ => -t.aim_angle,
            };
            let tm = Mat4::trs(
                Vec3::new(rx, wy, rz),
                yaw,
                0.0,
                0.0,
                Vec3::new(lv_scale, lv_scale, lv_scale),
            );
            let (t_mesh, t_em, rough) = match t.kind {
                TowerKind::Ballista => (MeshId::TurretBallista, [0.20, 0.65, 0.90], 0.42),
                TowerKind::Mortar => (MeshId::TurretMortar, [0.18, 0.55, 0.85], 0.36),
                TowerKind::Prism => (MeshId::TurretPrism, [0.48, 0.18, 0.85], 0.18),
                TowerKind::Shredder => (MeshId::TurretShredder, [0.45, 0.28, 0.05], 0.28),
            };
            self.push_inst(t_mesh, tm, [1.0, 1.0, 1.0, 0.0], t_em, rough);

            // Active Prism 3D laser beam cylinder + impact point light
            if t.beam_timer > 0.0 {
                if let Some((tx, tz_grid, tz_elev)) = t.beam_target {
                    let p0 = Vec3::new(wx, wy + 0.62, wz);
                    let p1 = Vec3::new(tx, tile_top_y(0) + tz_elev * 0.42, tz_grid);
                    let d = p1.sub(p0);
                    let dist = d.len().max(0.05);
                    let mid = p0.add(d.scale(0.5));
                    let byaw = -d.z.atan2(d.x);
                    let bpitch = (d.y / dist).clamp(-0.99, 0.99).asin();
                    let a = (t.beam_timer / 0.22).clamp(0.0, 1.0);
                    let lm = Mat4::trs(
                        mid,
                        byaw,
                        0.0,
                        bpitch,
                        Vec3::new(dist * 1.18, 0.20 * a, 0.20 * a),
                    );
                    self.push_inst(
                        MeshId::ProjectileShard,
                        lm,
                        [0.85, 0.45, 1.0, 1.0],
                        [1.8 * a, 0.7 * a, 2.6 * a],
                        0.1,
                    );
                    self.push_light(p1, 2.2, [0.78, 0.32, 1.0], 1.8 * a);
                }
            }
        }

        // 5. Sculpted 3D Enemies oriented along their exact movement direction!
        for e in &game.enemies {
            let wy = 0.45 + e.z * 0.42;
            let bob = e.bob_phase.sin().abs() * 0.06;
            // Compute forward tangent along lane
            let mut eyaw = 0.0;
            if let Some(lane) = game.lanes.get(e.lane) {
                let i0 = (e.progress.floor() as usize).min(lane.path.len().saturating_sub(1));
                let i1 = (i0 + 1).min(lane.path.len().saturating_sub(1));
                let p0 = lane.path[i0];
                let p1 = lane.path[i1];
                let dx = (p1.x - p0.x) as f32;
                let dz = (p1.y - p0.y) as f32;
                if dx.abs() + dz.abs() > 0.01 {
                    eyaw = -dz.atan2(dx);
                }
            }
            let roll = if e.kind == EnemyKind::Bat {
                (e.bob_phase * 2.0).sin() * 0.22
            } else {
                (e.bob_phase).sin() * 0.06
            };
            let sc = if e.kind == EnemyKind::Dracula { 1.28 } else { 1.0 };
            let em_mat = Mat4::trs(
                Vec3::new(e.x, wy + bob, e.y),
                eyaw,
                0.0,
                roll,
                Vec3::new(sc, sc, sc),
            );
            let tint = if e.hit_flash > 0.15 {
                [1.0, 1.0, 1.0, 0.85]
            } else if e.slow_timer > 0.0 {
                [0.42, 0.86, 1.0, 0.58]
            } else {
                [1.0, 1.0, 1.0, 0.0]
            };
            let em = if e.hit_flash > 0.15 {
                [1.2, 1.2, 1.2]
            } else if e.kind == EnemyKind::Dracula {
                [0.35, 0.04, 0.12]
            } else {
                [0.0, 0.0, 0.0]
            };
            let mesh = match e.kind {
                EnemyKind::Bat => MeshId::EnemyBat,
                EnemyKind::Beetle => MeshId::EnemyBeetle,
                EnemyKind::Imp => MeshId::EnemyImp,
                EnemyKind::Knight => MeshId::EnemyKnight,
                EnemyKind::Dracula => MeshId::EnemyDracula,
            };
            self.push_inst(mesh, em_mat, tint, em, 0.48);
            if e.kind == EnemyKind::Dracula {
                self.push_light(Vec3::new(e.x, wy + 0.6, e.y), 2.8, [1.0, 0.12, 0.28], 1.5);
            }
        }

        // 6. 3D Projectiles + Dynamic Lights
        for p in &game.projectiles {
            let py = 0.45 + p.z * 0.42;
            let dx = p.tx - p.start_x;
            let dz = p.ty - p.start_y;
            let yaw = -dz.atan2(dx);
            let (col, em, sc, l_int) = match p.kind {
                ProjKind::IceBolt => ([0.45, 0.92, 1.0, 1.0], [0.8, 1.8, 2.4], Vec3::new(0.55, 0.32, 0.32), 0.9),
                ProjKind::MortarShell => ([0.25, 0.78, 1.0, 1.0], [0.7, 1.5, 2.2], Vec3::new(0.52, 0.52, 0.52), 1.4),
                ProjKind::ShredDisc => ([1.0, 0.68, 0.15, 1.0], [2.0, 1.2, 0.2], Vec3::new(0.55, 0.16, 0.55), 0.8),
            };
            let pm = Mat4::trs(Vec3::new(p.x, py, p.y), yaw, 0.0, 0.0, sc);
            self.push_inst(MeshId::ProjectileShard, pm, col, em, 0.15);
            self.push_light(Vec3::new(p.x, py, p.y), 1.9, [col[0], col[1], col[2]], l_int);
        }

        // 7. 3D Shockwave rings
        for s in &game.shockwaves {
            let sy = 0.45 + s.z * 0.42;
            let a = (s.life / s.max_life).clamp(0.0, 1.0);
            let sm = Mat4::trs(
                Vec3::new(s.x, sy, s.y),
                0.0,
                0.0,
                0.0,
                Vec3::new(s.radius.max(0.05), 1.0, s.radius.max(0.05)),
            );
            self.push_inst(
                MeshId::RangeRing,
                sm,
                [0.4, 0.9, 1.0, 1.0],
                [1.4 * a, 2.2 * a, 2.8 * a],
                0.1,
            );
        }

        // 8. 3D Particles
        for p in &game.particles {
            let py = 0.45 + p.z * 0.42;
            let a = (p.life / p.max_life).clamp(0.0, 1.0);
            let r = ((p.color >> 16) & 0xFF) as f32 / 255.0;
            let g = ((p.color >> 8) & 0xFF) as f32 / 255.0;
            let b = (p.color & 0xFF) as f32 / 255.0;
            let sc = 0.11 * p.size * a;
            let pm = Mat4::trs(
                Vec3::new(p.x, py, p.y),
                game.time * 4.0,
                0.0,
                0.0,
                Vec3::new(sc, sc, sc),
            );
            self.push_inst(
                MeshId::ProjectileShard,
                pm,
                [r, g, b, 1.0],
                [r * 1.8 * a, g * 1.8 * a, b * 1.8 * a],
                0.2,
            );
        }

        // Pack 48-float uniform header
        self.globals[0..16].copy_from_slice(&vp.m);
        self.globals[16..32].copy_from_slice(&sun_vp.m);
        self.globals[32] = eye.x;
        self.globals[33] = eye.y;
        self.globals[34] = eye.z;
        self.globals[35] = game.time;
        self.globals[36] = sun_dir.x;
        self.globals[37] = sun_dir.y;
        self.globals[38] = sun_dir.z;
        self.globals[39] = biome_id;
        self.globals[40] = sky_z[0];
        self.globals[41] = sky_z[1];
        self.globals[42] = sky_z[2];
        self.globals[43] = (self.lights.len() / LIGHT_FLOATS) as f32;
        self.globals[44] = sky_h[0];
        self.globals[45] = sky_h[1];
        self.globals[46] = sky_h[2];
        self.globals[47] = -0.04; // water_level
    }
}
