use crate::math3d::Vec3;

/// Material tags interpreted by the GPU PBR fragment shader for procedural micro-detail & BRDF.
pub const MAT_ROCK: f32 = 0.0;
pub const MAT_GRASS: f32 = 1.0;
pub const MAT_STONE: f32 = 2.0;
pub const MAT_WOOD: f32 = 3.0;
pub const MAT_METAL: f32 = 4.0;
pub const MAT_ICE: f32 = 5.0;
pub const MAT_EMISSIVE: f32 = 6.0;
pub const MAT_FOLIAGE: f32 = 7.0;
pub const MAT_SHADES: f32 = 8.0;

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshId {
    TerrainGrass = 0,
    TerrainHigh = 1,
    TerrainPath = 2,
    TerrainKeep = 3,
    PortalArch = 4,
    PropPine = 5,
    PropCrystal = 6,
    TheCubeBody = 7,
    TheCubeShades = 8,
    TowerBase = 9,
    TurretBallista = 10,
    TurretMortar = 11,
    TurretPrism = 12,
    TurretShredder = 13,
    EnemyBat = 14,
    EnemyBeetle = 15,
    EnemyImp = 16,
    EnemyKnight = 17,
    EnemyDracula = 18,
    ProjectileShard = 19,
    RangeRing = 20,
}

impl MeshId {
    pub const COUNT: usize = 21;
}

/// 10 floats per vertex: `[px, py, pz, nx, ny, nz, r, g, b, mat_id]`
pub struct MeshData {
    pub verts: Vec<f32>,
    pub indices: Vec<u16>,
}

impl MeshData {
    pub fn new() -> Self {
        Self {
            verts: Vec::new(),
            indices: Vec::new(),
        }
    }

    fn push_v(&mut self, p: Vec3, n: Vec3, col: [f32; 3], mat: f32) -> u16 {
        let idx = (self.verts.len() / 10) as u16;
        self.verts.extend_from_slice(&[
            p.x, p.y, p.z, n.x, n.y, n.z, col[0], col[1], col[2], mat,
        ]);
        idx
    }

    fn push_quad(&mut self, p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, col: [f32; 3], mat: f32) {
        let n = p1.sub(p0).cross(p2.sub(p0)).norm();
        let i0 = self.push_v(p0, n, col, mat);
        let i1 = self.push_v(p1, n, col, mat);
        let i2 = self.push_v(p2, n, col, mat);
        let i3 = self.push_v(p3, n, col, mat);
        self.indices.extend_from_slice(&[i0, i1, i2, i0, i2, i3]);
    }

    fn push_tri(&mut self, p0: Vec3, p1: Vec3, p2: Vec3, col: [f32; 3], mat: f32) {
        let n = p1.sub(p0).cross(p2.sub(p0)).norm();
        let i0 = self.push_v(p0, n, col, mat);
        let i1 = self.push_v(p1, n, col, mat);
        let i2 = self.push_v(p2, n, col, mat);
        self.indices.extend_from_slice(&[i0, i1, i2]);
    }

    /// Add a 3D chamfered/bevelled box centered at `c` with half-extents `h` and bevel `b`.
    fn add_chamfer_box(&mut self, c: Vec3, h: Vec3, b: f32, col: [f32; 3], mat: f32) {
        let b = b.min(h.x * 0.45).min(h.y * 0.45).min(h.z * 0.45);
        let ix = h.x - b;
        let iy = h.y - b;
        let iz = h.z - b;

        // 24 corner vertices (4 per primary face) + 12 edge bevels + 8 corner tris
        let v = |sx: f32, sy: f32, sz: f32, fx: f32, fy: f32, fz: f32| {
            Vec3::new(
                c.x + sx * ix + fx * b,
                c.y + sy * iy + fy * b,
                c.z + sz * iz + fz * b,
            )
        };

        // 6 primary faces (CCW outward)
        // +Y top
        self.push_quad(
            v(-1.0, 1.0, -1.0, 0.0, 1.0, 0.0),
            v(-1.0, 1.0, 1.0, 0.0, 1.0, 0.0),
            v(1.0, 1.0, 1.0, 0.0, 1.0, 0.0),
            v(1.0, 1.0, -1.0, 0.0, 1.0, 0.0),
            col,
            mat,
        );
        // -Y bottom
        self.push_quad(
            v(-1.0, -1.0, 1.0, 0.0, -1.0, 0.0),
            v(-1.0, -1.0, -1.0, 0.0, -1.0, 0.0),
            v(1.0, -1.0, -1.0, 0.0, -1.0, 0.0),
            v(1.0, -1.0, 1.0, 0.0, -1.0, 0.0),
            col,
            mat,
        );
        // +Z front
        self.push_quad(
            v(-1.0, -1.0, 1.0, 0.0, 0.0, 1.0),
            v(1.0, -1.0, 1.0, 0.0, 0.0, 1.0),
            v(1.0, 1.0, 1.0, 0.0, 0.0, 1.0),
            v(-1.0, 1.0, 1.0, 0.0, 0.0, 1.0),
            col,
            mat,
        );
        // -Z back
        self.push_quad(
            v(1.0, -1.0, -1.0, 0.0, 0.0, -1.0),
            v(-1.0, -1.0, -1.0, 0.0, 0.0, -1.0),
            v(-1.0, 1.0, -1.0, 0.0, 0.0, -1.0),
            v(1.0, 1.0, -1.0, 0.0, 0.0, -1.0),
            col,
            mat,
        );
        // +X right
        self.push_quad(
            v(1.0, -1.0, 1.0, 1.0, 0.0, 0.0),
            v(1.0, -1.0, -1.0, 1.0, 0.0, 0.0),
            v(1.0, 1.0, -1.0, 1.0, 0.0, 0.0),
            v(1.0, 1.0, 1.0, 1.0, 0.0, 0.0),
            col,
            mat,
        );
        // -X left
        self.push_quad(
            v(-1.0, -1.0, -1.0, -1.0, 0.0, 0.0),
            v(-1.0, -1.0, 1.0, -1.0, 0.0, 0.0),
            v(-1.0, 1.0, 1.0, -1.0, 0.0, 0.0),
            v(-1.0, 1.0, -1.0, -1.0, 0.0, 0.0),
            col,
            mat,
        );

        if b > 0.001 {
            // Top 4 bevel strips
            self.push_quad(
                v(-1.0, 1.0, 1.0, 0.0, 1.0, 0.0),
                v(-1.0, 1.0, 1.0, 0.0, 0.0, 1.0),
                v(1.0, 1.0, 1.0, 0.0, 0.0, 1.0),
                v(1.0, 1.0, 1.0, 0.0, 1.0, 0.0),
                col,
                mat,
            );
            self.push_quad(
                v(1.0, 1.0, -1.0, 0.0, 1.0, 0.0),
                v(1.0, 1.0, -1.0, 0.0, 0.0, -1.0),
                v(-1.0, 1.0, -1.0, 0.0, 0.0, -1.0),
                v(-1.0, 1.0, -1.0, 0.0, 1.0, 0.0),
                col,
                mat,
            );
            self.push_quad(
                v(1.0, 1.0, 1.0, 0.0, 1.0, 0.0),
                v(1.0, 1.0, 1.0, 1.0, 0.0, 0.0),
                v(1.0, 1.0, -1.0, 1.0, 0.0, 0.0),
                v(1.0, 1.0, -1.0, 0.0, 1.0, 0.0),
                col,
                mat,
            );
            self.push_quad(
                v(-1.0, 1.0, -1.0, 0.0, 1.0, 0.0),
                v(-1.0, 1.0, -1.0, -1.0, 0.0, 0.0),
                v(-1.0, 1.0, 1.0, -1.0, 0.0, 0.0),
                v(-1.0, 1.0, 1.0, 0.0, 1.0, 0.0),
                col,
                mat,
            );
            // Vertical 4 bevel strips
            self.push_quad(
                v(1.0, -1.0, 1.0, 0.0, 0.0, 1.0),
                v(1.0, -1.0, 1.0, 1.0, 0.0, 0.0),
                v(1.0, 1.0, 1.0, 1.0, 0.0, 0.0),
                v(1.0, 1.0, 1.0, 0.0, 0.0, 1.0),
                col,
                mat,
            );
            self.push_quad(
                v(1.0, -1.0, -1.0, 1.0, 0.0, 0.0),
                v(1.0, -1.0, -1.0, 0.0, 0.0, -1.0),
                v(1.0, 1.0, -1.0, 0.0, 0.0, -1.0),
                v(1.0, 1.0, -1.0, 1.0, 0.0, 0.0),
                col,
                mat,
            );
            self.push_quad(
                v(-1.0, -1.0, -1.0, 0.0, 0.0, -1.0),
                v(-1.0, -1.0, -1.0, -1.0, 0.0, 0.0),
                v(-1.0, 1.0, -1.0, -1.0, 0.0, 0.0),
                v(-1.0, 1.0, -1.0, 0.0, 0.0, -1.0),
                col,
                mat,
            );
            self.push_quad(
                v(-1.0, -1.0, 1.0, -1.0, 0.0, 0.0),
                v(-1.0, -1.0, 1.0, 0.0, 0.0, 1.0),
                v(-1.0, 1.0, 1.0, 0.0, 0.0, 1.0),
                v(-1.0, 1.0, 1.0, -1.0, 0.0, 0.0),
                col,
                mat,
            );
        }
    }

    fn add_box(&mut self, c: Vec3, h: Vec3, col: [f32; 3], mat: f32) {
        self.add_chamfer_box(c, h, 0.0, col, mat);
    }

    /// Add an N-sided cylinder / cone / frustum along Y (or arbitrary axis via basis).
    fn add_frustum(
        &mut self,
        base: Vec3,
        axis: Vec3,
        len: f32,
        r0: f32,
        r1: f32,
        sides: usize,
        rot_offset: f32,
        col: [f32; 3],
        mat: f32,
    ) {
        let up = axis.norm();
        let ref_v = if up.y.abs() < 0.9 {
            Vec3::new(0.0, 1.0, 0.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let u = up.cross(ref_v).norm();
        let v = up.cross(u).norm();
        let top_c = base.add(up.scale(len));

        for i in 0..sides {
            let a0 = rot_offset + (i as f32 / sides as f32) * std::f32::consts::TAU;
            let a1 = rot_offset + ((i + 1) as f32 / sides as f32) * std::f32::consts::TAU;
            let d0 = u.scale(a0.cos()).add(v.scale(a0.sin()));
            let d1 = u.scale(a1.cos()).add(v.scale(a1.sin()));

            let b0 = base.add(d0.scale(r0));
            let b1 = base.add(d1.scale(r0));
            let t0 = top_c.add(d0.scale(r1));
            let t1 = top_c.add(d1.scale(r1));

            self.push_quad(b0, b1, t1, t0, col, mat);
            if r1 > 0.001 {
                self.push_tri(top_c, t0, t1, col, mat);
            }
            if r0 > 0.001 {
                self.push_tri(base, b1, b0, col, mat);
            }
        }
    }
}

/// Build all 21 procedural 3D meshes once at startup.
pub fn build_all_meshes() -> Vec<MeshData> {
    let mut out = Vec::with_capacity(MeshId::COUNT);

    // 0: TerrainGrass — layered rock cliff rising from Y=-2.2 to Y=-0.09 + overhanging beveled lush turf cap (Y=-0.09..0.0)
    {
        let mut m = MeshData::new();
        m.add_chamfer_box(
            Vec3::new(0.0, -1.15, 0.0),
            Vec3::new(0.475, 1.07, 0.475),
            0.03,
            [0.39, 0.36, 0.33],
            MAT_ROCK,
        );
        // Subtle darker lower bedrock skirt
        m.add_box(
            Vec3::new(0.0, -1.75, 0.0),
            Vec3::new(0.485, 0.55, 0.485),
            [0.27, 0.26, 0.25],
            MAT_ROCK,
        );
        // Overhanging rich emerald moss/grass turf cap
        m.add_chamfer_box(
            Vec3::new(0.0, -0.045, 0.0),
            Vec3::new(0.498, 0.055, 0.498),
            0.025,
            [0.30, 0.56, 0.22],
            MAT_GRASS,
        );
        out.push(m);
    }

    // 1: TerrainHigh — tall slate cliff + carved sunlit warm-limestone highland battlement rim!
    {
        let mut m = MeshData::new();
        m.add_chamfer_box(
            Vec3::new(0.0, -1.12, 0.0),
            Vec3::new(0.48, 1.08, 0.48),
            0.03,
            [0.42, 0.45, 0.49],
            MAT_ROCK,
        );
        // Sunlit highland moss interior
        m.add_box(
            Vec3::new(0.0, -0.035, 0.0),
            Vec3::new(0.46, 0.04, 0.46),
            [0.44, 0.62, 0.26],
            MAT_GRASS,
        );
        // Chiseled warm-limestone parapet curbs around all 4 edges so High Ground is unmistakable!
        let curb_c = [0.83, 0.78, 0.66];
        for s in [-0.445, 0.445] {
            m.add_box(Vec3::new(s, -0.015, 0.0), Vec3::new(0.052, 0.042, 0.495), curb_c, MAT_STONE);
            m.add_box(Vec3::new(0.0, -0.015, s), Vec3::new(0.40, 0.042, 0.052), curb_c, MAT_STONE);
        }
        out.push(m);
    }

    // 2: TerrainPath — sandstone foundation + recessed mortar bed + 3x3 sculpted 3D cobblestone pavers!
    {
        let mut m = MeshData::new();
        m.add_box(
            Vec3::new(0.0, -1.12, 0.0),
            Vec3::new(0.485, 1.09, 0.485),
            [0.46, 0.37, 0.28],
            MAT_ROCK,
        );
        // Mortar road bed
        m.add_box(
            Vec3::new(0.0, -0.03, 0.0),
            Vec3::new(0.49, 0.025, 0.49),
            [0.52, 0.44, 0.34],
            MAT_STONE,
        );
        // 3x3 slightly varied 3D sandstone pavers
        for gx in -1i32..=1 {
            for gz in -1i32..=1 {
                let shade = 0.74 + ((gx * 7 + gz * 13).abs() % 5) as f32 * 0.025;
                m.add_chamfer_box(
                    Vec3::new(gx as f32 * 0.29, -0.005, gz as f32 * 0.29),
                    Vec3::new(0.132, 0.022, 0.132),
                    0.01,
                    [shade, shade * 0.90, shade * 0.74],
                    MAT_STONE,
                );
            }
        }
        out.push(m);
    }

    // 3: TerrainKeep — tiered frost-marble citadel monument + glowing cyan arcane ring
    {
        let mut m = MeshData::new();
        m.add_box(
            Vec3::new(0.0, -1.15, 0.0),
            Vec3::new(0.49, 1.15, 0.49),
            [0.55, 0.68, 0.78],
            MAT_STONE,
        );
        m.add_frustum(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            0.14,
            0.46,
            0.40,
            8,
            0.39,
            [0.82, 0.91, 0.96],
            MAT_STONE,
        );
        m.add_frustum(
            Vec3::new(0.0, 0.14, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            0.05,
            0.36,
            0.35,
            16,
            0.0,
            [0.25, 0.85, 1.0],
            MAT_EMISSIVE,
        );
        out.push(m);
    }

    // 4: PortalArch — gothic obsidian stone pillars + glowing violet rift disc
    {
        let mut m = MeshData::new();
        let obs = [0.16, 0.13, 0.22];
        m.add_frustum(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.06, 0.44, 0.40, 8, 0.0, obs, MAT_STONE);
        m.add_box(Vec3::new(-0.28, 0.36, 0.0), Vec3::new(0.065, 0.32, 0.065), obs, MAT_STONE);
        m.add_box(Vec3::new(0.28, 0.36, 0.0), Vec3::new(0.065, 0.32, 0.065), obs, MAT_STONE);
        m.add_box(Vec3::new(0.0, 0.70, 0.0), Vec3::new(0.36, 0.065, 0.08), obs, MAT_STONE);
        // Glowing violet portal core
        m.add_box(
            Vec3::new(0.0, 0.36, 0.0),
            Vec3::new(0.21, 0.28, 0.025),
            [0.68, 0.28, 1.0],
            MAT_EMISSIVE,
        );
        out.push(m);
    }

    // 5: PropPine — realistic 4-tier alpine spruce tree
    {
        let mut m = MeshData::new();
        m.add_frustum(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.24, 0.065, 0.045, 6, 0.0, [0.34, 0.21, 0.12], MAT_WOOD);
        let tiers = [
            (0.16, 0.34, 0.30, 0.0, [0.11, 0.32, 0.18]),
            (0.34, 0.30, 0.25, 0.4, [0.14, 0.38, 0.21]),
            (0.50, 0.26, 0.19, 0.8, [0.17, 0.44, 0.24]),
            (0.64, 0.24, 0.13, 0.2, [0.21, 0.50, 0.27]),
        ];
        for (y, h, r, rot, col) in tiers {
            m.add_frustum(Vec3::new(0.0, y, 0.0), Vec3::new(0.0, 1.0, 0.0), h, r, 0.01, 7, rot, col, MAT_FOLIAGE);
        }
        out.push(m);
    }

    // 6: PropCrystal — 3 angled glowing cyan crystal spires
    {
        let mut m = MeshData::new();
        let specs = [
            (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.05, 1.0, 0.02), 0.52, 0.11),
            (Vec3::new(0.13, 0.0, 0.08), Vec3::new(0.32, 0.94, 0.15), 0.36, 0.08),
            (Vec3::new(-0.12, 0.0, -0.06), Vec3::new(-0.28, 0.95, -0.18), 0.32, 0.075),
        ];
        for (base, dir, len, r) in specs {
            let mid = base.add(dir.norm().scale(len * 0.68));
            m.add_frustum(base, dir, len * 0.68, r * 0.85, r, 6, 0.2, [0.35, 0.88, 1.0], MAT_ICE);
            m.add_frustum(mid, dir, len * 0.32, r, 0.005, 6, 0.2, [0.65, 0.96, 1.0], MAT_EMISSIVE);
        }
        out.push(m);
    }

    // 7: TheCubeBody — bevelled 3D physical translucent Ice Cube (NO mouth!)
    {
        let mut m = MeshData::new();
        // Build smooth-ish rounded bevelled ice cube centered at Y=0.38
        let c = Vec3::new(0.0, 0.38, 0.0);
        let h = 0.34;
        // Subdivided box projected slightly toward rounded superellipsoid for gorgeous specular wet-ice highlights!
        let n = 5i32;
        let normals = [
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
        ];
        let round_pt = |u: f32, v: f32, fnrm: Vec3, fu: Vec3, fv: Vec3| -> (Vec3, Vec3) {
            let raw = fnrm.add(fu.scale(u)).add(fv.scale(v));
            let sph = raw.norm();
            let edge = (u.abs().max(v.abs()) - 0.72).max(0.0) / 0.28;
            let e2 = edge * edge;
            let pos = Vec3::new(
                raw.x * (1.0 - 0.14 * e2) + sph.x * 0.05 * e2,
                raw.y * (1.0 - 0.14 * e2) + sph.y * 0.05 * e2,
                raw.z * (1.0 - 0.14 * e2) + sph.z * 0.05 * e2,
            );
            let nrm = fnrm.scale(1.0 - 0.65 * e2).add(sph.scale(0.65 * e2)).norm();
            (c.add(pos.scale(h)), nrm)
        };
        let ice_col = [0.76, 0.94, 1.0];
        for fnrm in normals {
            let ref_up = if fnrm.y.abs() < 0.9 {
                Vec3::new(0.0, 1.0, 0.0)
            } else {
                Vec3::new(0.0, 0.0, 1.0)
            };
            // fu x fv = fnrm -> (i0, i1, i2) is guaranteed CCW outward!
            let fu = ref_up.cross(fnrm).norm();
            let fv = fnrm.cross(fu).norm();
            let base_idx = (m.verts.len() / 10) as u16;
            for iy in 0..=n {
                let v = (iy as f32 / n as f32) * 2.0 - 1.0;
                for ix in 0..=n {
                    let u = (ix as f32 / n as f32) * 2.0 - 1.0;
                    let (p, nrm) = round_pt(u, v, fnrm, fu, fv);
                    m.push_v(p, nrm, ice_col, MAT_ICE);
                }
            }
            let stride = (n + 1) as u16;
            for iy in 0..n as u16 {
                for ix in 0..n as u16 {
                    let i0 = base_idx + iy * stride + ix;
                    let i1 = i0 + 1;
                    let i2 = i0 + stride + 1;
                    let i3 = i0 + stride;
                    m.indices.extend_from_slice(&[i0, i1, i2, i0, i2, i3]);
                }
            }
        }
        out.push(m);
    }

    // 8: TheCubeShades — sculpted 3D Wayfarer Sunglasses facing +X (angled rims, arched bridge, silver pins, temple arms, ZERO mouth!)
    {
        let mut m = MeshData::new();
        let frame = [0.025, 0.028, 0.035];
        let lens = [0.01, 0.02, 0.035];
        let glint = [0.75, 0.88, 0.96];
        let silver = [0.88, 0.90, 0.95];
        let fx = 0.348;
        let fy = 0.435;
        // Arched nose bridge + top brow bar
        m.add_chamfer_box(Vec3::new(fx, fy + 0.074, 0.0), Vec3::new(0.026, 0.020, 0.345), 0.008, frame, MAT_SHADES);
        m.add_chamfer_box(Vec3::new(fx + 0.004, fy + 0.048, 0.0), Vec3::new(0.022, 0.014, 0.048), 0.005, frame, MAT_SHADES);
        for s in [-1.0f32, 1.0] {
            let cz = s * 0.182;
            // Upper & tapered lower wayfarer rim
            m.add_chamfer_box(Vec3::new(fx, fy + 0.012, cz), Vec3::new(0.024, 0.068, 0.128), 0.014, frame, MAT_SHADES);
            m.add_chamfer_box(Vec3::new(fx, fy - 0.032, cz + s * 0.006), Vec3::new(0.023, 0.044, 0.106), 0.014, frame, MAT_SHADES);
            // Glossy dark polarized lens + subtle diagonal sky-glint bar
            m.add_chamfer_box(Vec3::new(fx + 0.010, fy + 0.002, cz), Vec3::new(0.018, 0.058, 0.104), 0.010, lens, MAT_SHADES);
            m.add_frustum(
                Vec3::new(fx + 0.029, fy - 0.038, cz - 0.035),
                Vec3::new(0.0, 0.78, 0.62),
                0.095,
                0.009,
                0.009,
                4,
                0.0,
                glint,
                MAT_METAL,
            );
            // Iconic silver corner rivet
            m.add_box(Vec3::new(fx + 0.024, fy + 0.058, s * 0.298), Vec3::new(0.008, 0.007, 0.016), silver, MAT_METAL);
            // Wraparound temple arm + ear curve
            m.add_chamfer_box(Vec3::new(0.03, fy + 0.058, s * 0.348), Vec3::new(0.32, 0.021, 0.016), 0.005, frame, MAT_SHADES);
            m.add_frustum(
                Vec3::new(-0.28, fy + 0.058, s * 0.348),
                Vec3::new(-0.65, -0.75, 0.0),
                0.09,
                0.019,
                0.012,
                5,
                0.0,
                frame,
                MAT_SHADES,
            );
        }
        out.push(m);
    }

    // 9: TowerBase — carved octagonal stone & iron foundation plinth
    {
        let mut m = MeshData::new();
        m.add_frustum(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.11, 0.39, 0.35, 8, 0.39, [0.46, 0.50, 0.55], MAT_STONE);
        m.add_frustum(Vec3::new(0.0, 0.11, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.05, 0.33, 0.30, 8, 0.39, [0.62, 0.66, 0.71], MAT_STONE);
        out.push(m);
    }

    // 10: TurretBallista — rotating 3D timber & steel crossbow + curved limbs + glowing ice bolt (aims along +X)
    {
        let mut m = MeshData::new();
        let wood = [0.36, 0.22, 0.12];
        let steel = [0.52, 0.57, 0.63];
        // Pivot post & main stock
        m.add_frustum(Vec3::new(0.0, 0.15, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.14, 0.13, 0.11, 8, 0.0, steel, MAT_METAL);
        m.add_box(Vec3::new(0.04, 0.31, 0.0), Vec3::new(0.32, 0.055, 0.065), wood, MAT_WOOD);
        m.add_box(Vec3::new(0.24, 0.32, 0.0), Vec3::new(0.06, 0.07, 0.095), steel, MAT_METAL);
        // Curved bow limbs swept back from front bracket
        for s in [-1.0f32, 1.0] {
            m.add_frustum(
                Vec3::new(0.24, 0.32, s * 0.07),
                Vec3::new(-0.38, 0.0, s * 0.92),
                0.34,
                0.042,
                0.022,
                6,
                0.0,
                wood,
                MAT_WOOD,
            );
            // Bowstring back to trigger nut
            m.add_frustum(
                Vec3::new(0.11, 0.33, s * 0.38),
                Vec3::new(-0.30, 0.0, -s * 0.37),
                0.47,
                0.009,
                0.009,
                4,
                0.0,
                [0.78, 0.72, 0.60],
                MAT_WOOD,
            );
        }
        // Loaded glowing crystal ice bolt pointing +X
        m.add_frustum(
            Vec3::new(-0.10, 0.365, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            0.42,
            0.024,
            0.032,
            6,
            0.0,
            [0.35, 0.88, 1.0],
            MAT_ICE,
        );
        m.add_frustum(
            Vec3::new(0.32, 0.365, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            0.18,
            0.052,
            0.004,
            6,
            0.0,
            [0.55, 0.95, 1.0],
            MAT_EMISSIVE,
        );
        out.push(m);
    }

    // 11: TurretMortar — heavy cast-iron mortar cannon angled 52 deg upward toward +X
    {
        let mut m = MeshData::new();
        let iron = [0.20, 0.24, 0.30];
        let brass = [0.72, 0.56, 0.28];
        for s in [-0.15, 0.15] {
            m.add_box(Vec3::new(-0.02, 0.23, s), Vec3::new(0.14, 0.09, 0.04), iron, MAT_METAL);
        }
        let dir = Vec3::new(0.62, 0.78, 0.0).norm();
        let base = Vec3::new(-0.06, 0.20, 0.0);
        m.add_frustum(base, dir, 0.38, 0.16, 0.19, 12, 0.0, iron, MAT_METAL);
        // Brass reinforcing band & glowing cryo muzzle core
        m.add_frustum(base.add(dir.scale(0.32)), dir, 0.07, 0.205, 0.205, 12, 0.0, brass, MAT_METAL);
        m.add_frustum(base.add(dir.scale(0.37)), dir, 0.03, 0.13, 0.12, 12, 0.0, [0.30, 0.85, 1.0], MAT_EMISSIVE);
        out.push(m);
    }

    // 12: TurretPrism — obsidian prongs + levitating amethyst octahedron crystal
    {
        let mut m = MeshData::new();
        let obs = [0.18, 0.14, 0.26];
        for a in [0.0f32, 2.094, 4.188] {
            m.add_frustum(
                Vec3::new(a.cos() * 0.18, 0.15, a.sin() * 0.18),
                Vec3::new(-a.cos() * 0.18, 0.85, -a.sin() * 0.18),
                0.28,
                0.045,
                0.015,
                5,
                0.0,
                obs,
                MAT_STONE,
            );
        }
        // Floating octahedron crystal centered around Y=0.58
        let cy = Vec3::new(0.0, 0.58, 0.0);
        m.add_frustum(cy, Vec3::new(0.0, 1.0, 0.0), 0.24, 0.15, 0.005, 6, 0.0, [0.78, 0.40, 1.0], MAT_EMISSIVE);
        m.add_frustum(cy, Vec3::new(0.0, -1.0, 0.0), 0.22, 0.15, 0.005, 6, 0.0, [0.62, 0.24, 0.95], MAT_EMISSIVE);
        out.push(m);
    }

    // 13: TurretShredder — industrial dark-steel housing + 8-tooth gleaming brass saw rotor
    {
        let mut m = MeshData::new();
        m.add_frustum(Vec3::new(0.0, 0.15, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.14, 0.20, 0.17, 10, 0.0, [0.24, 0.27, 0.32], MAT_METAL);
        let brass = [0.92, 0.65, 0.18];
        m.add_frustum(Vec3::new(0.0, 0.29, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.035, 0.32, 0.31, 12, 0.0, brass, MAT_METAL);
        for i in 0..8 {
            let a = (i as f32 / 8.0) * std::f32::consts::TAU;
            m.add_frustum(
                Vec3::new(a.cos() * 0.28, 0.305, a.sin() * 0.28),
                Vec3::new((a + 0.35).cos(), 0.0, (a + 0.35).sin()),
                0.13,
                0.045,
                0.005,
                4,
                0.0,
                [1.0, 0.80, 0.30],
                MAT_METAL,
            );
        }
        m.add_frustum(Vec3::new(0.0, 0.32, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.05, 0.09, 0.07, 8, 0.0, [0.95, 0.90, 0.75], MAT_EMISSIVE);
        out.push(m);
    }

    // 14: EnemyBat — 3D violet vampire bat with swept wings & glowing eyes
    {
        let mut m = MeshData::new();
        let body = [0.26, 0.14, 0.38];
        let wing = [0.38, 0.18, 0.56];
        m.add_frustum(Vec3::new(-0.10, 0.28, 0.0), Vec3::new(1.0, 0.1, 0.0), 0.22, 0.09, 0.07, 7, 0.0, body, MAT_STONE);
        for s in [-1.0f32, 1.0] {
            // Ears
            m.add_frustum(Vec3::new(0.08, 0.35, s * 0.045), Vec3::new(0.2, 1.0, s * 0.3), 0.10, 0.025, 0.003, 4, 0.0, body, MAT_STONE);
            // Swept bat wings
            m.push_tri(
                Vec3::new(0.04, 0.31, s * 0.06),
                Vec3::new(-0.08, 0.38, s * 0.38),
                Vec3::new(-0.14, 0.27, s * 0.18),
                wing,
                MAT_STONE,
            );
            m.push_tri(
                Vec3::new(0.04, 0.31, s * 0.06),
                Vec3::new(-0.14, 0.27, s * 0.18),
                Vec3::new(-0.08, 0.38, s * 0.38),
                wing,
                MAT_STONE,
            );
            // Glowing crimson eyes
            m.add_box(Vec3::new(0.13, 0.32, s * 0.035), Vec3::new(0.015, 0.015, 0.015), [1.0, 0.2, 0.35], MAT_EMISSIVE);
        }
        out.push(m);
    }

    // 15: EnemyBeetle — armored metallic slate scarab beetle
    {
        let mut m = MeshData::new();
        let shell = [0.25, 0.32, 0.38];
        m.add_chamfer_box(Vec3::new(-0.02, 0.14, 0.0), Vec3::new(0.22, 0.11, 0.17), 0.05, shell, MAT_METAL);
        m.add_chamfer_box(Vec3::new(0.18, 0.11, 0.0), Vec3::new(0.09, 0.07, 0.11), 0.03, [0.16, 0.20, 0.24], MAT_METAL);
        for s in [-1.0f32, 1.0] {
            m.add_frustum(Vec3::new(0.24, 0.09, s * 0.06), Vec3::new(1.0, 0.1, -s * 0.35), 0.12, 0.022, 0.004, 4, 0.0, [0.85, 0.88, 0.92], MAT_METAL);
        }
        out.push(m);
    }

    // 16: EnemyImp — horned crimson cinder fiend
    {
        let mut m = MeshData::new();
        let skin = [0.82, 0.18, 0.20];
        m.add_chamfer_box(Vec3::new(0.0, 0.18, 0.0), Vec3::new(0.11, 0.14, 0.10), 0.03, skin, MAT_STONE);
        m.add_chamfer_box(Vec3::new(0.05, 0.36, 0.0), Vec3::new(0.10, 0.095, 0.095), 0.035, skin, MAT_STONE);
        for s in [-1.0f32, 1.0] {
            m.add_frustum(Vec3::new(0.05, 0.44, s * 0.065), Vec3::new(-0.3, 1.0, s * 0.45), 0.15, 0.032, 0.004, 5, 0.0, [1.0, 0.72, 0.15], MAT_EMISSIVE);
        }
        out.push(m);
    }

    // 17: EnemyKnight — heavy plate-armored crusader with shield & crimson visor
    {
        let mut m = MeshData::new();
        let plate = [0.52, 0.56, 0.62];
        let dark = [0.22, 0.24, 0.28];
        m.add_chamfer_box(Vec3::new(0.0, 0.24, 0.0), Vec3::new(0.13, 0.20, 0.15), 0.03, plate, MAT_METAL);
        m.add_frustum(Vec3::new(0.0, 0.44, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.18, 0.11, 0.10, 8, 0.0, plate, MAT_METAL);
        // Glowing visor slit
        m.add_box(Vec3::new(0.10, 0.53, 0.0), Vec3::new(0.02, 0.018, 0.075), [1.0, 0.18, 0.28], MAT_EMISSIVE);
        // Tower shield on left (+Z) & broadsword on right (-Z)
        m.add_chamfer_box(Vec3::new(0.08, 0.26, 0.18), Vec3::new(0.13, 0.19, 0.03), 0.01, dark, MAT_METAL);
        m.add_box(Vec3::new(0.14, 0.34, -0.18), Vec3::new(0.20, 0.025, 0.02), [0.85, 0.90, 0.96], MAT_METAL);
        out.push(m);
    }

    // 18: EnemyDracula — towering gothic vampire lord with high collar & sweeping crimson-lined cloak
    {
        let mut m = MeshData::new();
        let cloak = [0.10, 0.07, 0.16];
        let crimson = [0.68, 0.08, 0.18];
        // Flared gothic cloak
        m.add_frustum(Vec3::new(-0.04, 0.02, 0.0), Vec3::new(0.05, 1.0, 0.0), 0.68, 0.32, 0.14, 10, 0.0, cloak, MAT_STONE);
        // Inner crimson breastplate & high collar
        m.add_box(Vec3::new(0.06, 0.44, 0.0), Vec3::new(0.11, 0.22, 0.13), crimson, MAT_STONE);
        m.add_frustum(Vec3::new(-0.02, 0.62, 0.0), Vec3::new(-0.2, 1.0, 0.0), 0.22, 0.15, 0.22, 7, 0.45, crimson, MAT_STONE);
        // Pale head & glowing crimson eyes
        m.add_chamfer_box(Vec3::new(0.04, 0.75, 0.0), Vec3::new(0.10, 0.11, 0.10), 0.04, [0.92, 0.92, 0.95], MAT_STONE);
        m.add_box(Vec3::new(0.145, 0.77, 0.0), Vec3::new(0.015, 0.020, 0.065), [1.0, 0.12, 0.28], MAT_EMISSIVE);
        out.push(m);
    }

    // 19: ProjectileShard — faceted crystal diamond / bolt oriented along +X
    {
        let mut m = MeshData::new();
        m.add_frustum(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 0.5, 0.18, 0.01, 6, 0.0, [1.0, 1.0, 1.0], MAT_EMISSIVE);
        m.add_frustum(Vec3::new(0.0, 0.0, 0.0), Vec3::new(-1.0, 0.0, 0.0), 0.35, 0.18, 0.01, 6, 0.0, [1.0, 1.0, 1.0], MAT_EMISSIVE);
        out.push(m);
    }

    // 20: RangeRing — crisp, refined 64-segment thin tactical perimeter ring
    {
        let mut m = MeshData::new();
        let segs = 64usize;
        let r_in = 0.991f32;
        let r_out = 1.0f32;
        let nrm = Vec3::new(0.0, 1.0, 0.0);
        let col = [0.45, 0.85, 0.95];
        for i in 0..segs {
            // Dashed tactical ring (draw 2 of every 3 segments? No, subtle dashed every other segment looks super crisp!)
            if i % 2 == 1 {
                continue;
            }
            let a0 = (i as f32 / segs as f32) * std::f32::consts::TAU;
            let a1 = ((i as f32 + 0.72) / segs as f32) * std::f32::consts::TAU;
            let p0 = Vec3::new(a0.cos() * r_in, 0.03, a0.sin() * r_in);
            let p1 = Vec3::new(a0.cos() * r_out, 0.03, a0.sin() * r_out);
            let p2 = Vec3::new(a1.cos() * r_out, 0.03, a1.sin() * r_out);
            let p3 = Vec3::new(a1.cos() * r_in, 0.03, a1.sin() * r_in);
            let i0 = m.push_v(p0, nrm, col, MAT_EMISSIVE);
            let i1 = m.push_v(p1, nrm, col, MAT_EMISSIVE);
            let i2 = m.push_v(p2, nrm, col, MAT_EMISSIVE);
            let i3 = m.push_v(p3, nrm, col, MAT_EMISSIVE);
            m.indices.extend_from_slice(&[i0, i1, i2, i0, i2, i3]);
        }
        out.push(m);
    }

    out
}
