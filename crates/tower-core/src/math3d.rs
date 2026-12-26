#[derive(Clone, Copy, Debug, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn norm(self) -> Self {
        let l = self.len();
        if l > 1e-6 {
            self.scale(1.0 / l)
        } else {
            Self::new(0.0, 1.0, 0.0)
        }
    }
}

/// Column-major 4x4 matrix matching OpenGL / WebGL2 layout.
#[derive(Clone, Copy, Debug)]
pub struct Mat4 {
    pub m: [f32; 16],
}

impl Mat4 {
    pub fn identity() -> Self {
        Self {
            m: [
                1.0, 0.0, 0.0, 0.0, // col 0
                0.0, 1.0, 0.0, 0.0, // col 1
                0.0, 0.0, 1.0, 0.0, // col 2
                0.0, 0.0, 0.0, 1.0, // col 3
            ],
        }
    }

    pub fn mul(self, rhs: Self) -> Self {
        let mut out = [0.0f32; 16];
        for c in 0..4 {
            for r in 0..4 {
                out[c * 4 + r] = self.m[0 * 4 + r] * rhs.m[c * 4 + 0]
                    + self.m[1 * 4 + r] * rhs.m[c * 4 + 1]
                    + self.m[2 * 4 + r] * rhs.m[c * 4 + 2]
                    + self.m[3 * 4 + r] * rhs.m[c * 4 + 3];
            }
        }
        Self { m: out }
    }

    pub fn trs(pos: Vec3, yaw: f32, pitch: f32, roll: f32, scale: Vec3) -> Self {
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        let (sr, cr) = roll.sin_cos();

        // R = Ry(yaw) * Rx(pitch) * Rz(roll)
        let r00 = cy * cr + sy * sp * sr;
        let r10 = cp * sr;
        let r20 = -sy * cr + cy * sp * sr;

        let r01 = -cy * sr + sy * sp * cr;
        let r11 = cp * cr;
        let r21 = sy * sr + cy * sp * cr;

        let r02 = sy * cp;
        let r12 = -sp;
        let r22 = cy * cp;

        Self {
            m: [
                r00 * scale.x,
                r10 * scale.x,
                r20 * scale.x,
                0.0,
                r01 * scale.y,
                r11 * scale.y,
                r21 * scale.y,
                0.0,
                r02 * scale.z,
                r12 * scale.z,
                r22 * scale.z,
                0.0,
                pos.x,
                pos.y,
                pos.z,
                1.0,
            ],
        }
    }

    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Self {
        let f = target.sub(eye).norm();
        let s = f.cross(up).norm();
        let u = s.cross(f);
        Self {
            m: [
                s.x,
                u.x,
                -f.x,
                0.0,
                s.y,
                u.y,
                -f.y,
                0.0,
                s.z,
                u.z,
                -f.z,
                0.0,
                -s.dot(eye),
                -u.dot(eye),
                f.dot(eye),
                1.0,
            ],
        }
    }

    pub fn perspective(fov_y_rad: f32, aspect: f32, near: f32, far: f32) -> Self {
        let f = 1.0 / (fov_y_rad * 0.5).tan();
        let nf = 1.0 / (near - far);
        Self {
            m: [
                f / aspect.max(0.1),
                0.0,
                0.0,
                0.0,
                0.0,
                f,
                0.0,
                0.0,
                0.0,
                0.0,
                (far + near) * nf,
                -1.0,
                0.0,
                0.0,
                (2.0 * far * near) * nf,
                0.0,
            ],
        }
    }

    pub fn ortho(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Self {
        let rl = 1.0 / (right - left);
        let tb = 1.0 / (top - bottom);
        let fn_ = 1.0 / (far - near);
        Self {
            m: [
                2.0 * rl,
                0.0,
                0.0,
                0.0,
                0.0,
                2.0 * tb,
                0.0,
                0.0,
                0.0,
                0.0,
                -2.0 * fn_,
                0.0,
                -(right + left) * rl,
                -(top + bottom) * tb,
                -(far + near) * fn_,
                1.0,
            ],
        }
    }

    pub fn project_point(&self, p: Vec3, vw: f32, vh: f32) -> Option<(f32, f32, f32)> {
        let x = self.m[0] * p.x + self.m[4] * p.y + self.m[8] * p.z + self.m[12];
        let y = self.m[1] * p.x + self.m[5] * p.y + self.m[9] * p.z + self.m[13];
        let z = self.m[2] * p.x + self.m[6] * p.y + self.m[10] * p.z + self.m[14];
        let w = self.m[3] * p.x + self.m[7] * p.y + self.m[11] * p.z + self.m[15];
        if w <= 0.05 {
            return None;
        }
        let ndc_x = x / w;
        let ndc_y = y / w;
        let sx = (ndc_x * 0.5 + 0.5) * vw;
        let sy = (0.5 - ndc_y * 0.5) * vh;
        Some((sx, sy, z / w))
    }
}

#[derive(Clone, Debug)]
pub struct Camera3D {
    pub target: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub fov_y: f32,
}

impl Default for Camera3D {
    fn default() -> Self {
        Self {
            target: Vec3::new(1.5, 0.35, 0.8),
            yaw: 0.7854,   // 45 deg classic isometric-perspective angle
            pitch: 0.74,   // ~42 deg tabletop tilt
            distance: 13.5,
            fov_y: 0.64,   // ~36.6 deg telephoto diorama lens (tactile, low distortion!)
        }
    }
}

impl Camera3D {
    pub fn eye(&self, shake_offset: Vec3) -> Vec3 {
        let cp = self.pitch.cos();
        let sp = self.pitch.sin();
        let offset = Vec3::new(
            self.yaw.cos() * cp * self.distance,
            sp * self.distance,
            self.yaw.sin() * cp * self.distance,
        );
        self.target.add(offset).add(shake_offset)
    }

    pub fn view_proj(&self, aspect: f32, shake_offset: Vec3) -> Mat4 {
        let view = Mat4::look_at(
            self.eye(shake_offset),
            self.target.add(shake_offset),
            Vec3::new(0.0, 1.0, 0.0),
        );
        let proj = Mat4::perspective(self.fov_y, aspect, 0.5, 95.0);
        proj.mul(view)
    }

    pub fn sun_dir(&self) -> Vec3 {
        Vec3::new(-0.56, 0.86, -0.38).norm()
    }

    pub fn sun_view_proj(&self) -> Mat4 {
        let dir = self.sun_dir();
        let r = (self.distance * 0.92).clamp(11.0, 20.0);
        // Snap shadow frustum origin in sun-view space to shadow texel grid to prevent edge shimmer while panning
        let up = Vec3::new(0.0, 1.0, 0.0);
        let right = dir.cross(up).norm();
        let sun_up = right.cross(dir).norm();
        let raw_center = Vec3::new(self.target.x, 0.5, self.target.z);
        let texel_world = (2.0 * r) / 2048.0;
        let rx = (raw_center.dot(right) / texel_world).floor() * texel_world;
        let ry = (raw_center.dot(sun_up) / texel_world).floor() * texel_world;
        let rz = raw_center.dot(dir);
        let center = right
            .scale(rx)
            .add(sun_up.scale(ry))
            .add(dir.scale(rz));
        let eye = center.add(dir.scale(26.0));
        let view = Mat4::look_at(eye, center, up);
        let proj = Mat4::ortho(-r, r, -r, r, 1.0, 58.0);
        proj.mul(view)
    }

    /// Generate a world-space ray `(origin, unit_dir)` from screen pixel `(px, py)` in `(vw, vh)`.
    pub fn screen_ray(&self, px: f32, py: f32, vw: f32, vh: f32) -> (Vec3, Vec3) {
        let ndc_x = (px / vw.max(1.0)) * 2.0 - 1.0;
        let ndc_y = 1.0 - (py / vh.max(1.0)) * 2.0;
        let aspect = vw / vh.max(1.0);
        let eye = self.eye(Vec3::default());
        let forward = self.target.sub(eye).norm();
        let right = forward.cross(Vec3::new(0.0, 1.0, 0.0)).norm();
        let up = right.cross(forward).norm();

        let half_h = (self.fov_y * 0.5).tan();
        let half_w = half_h * aspect;
        let dir = forward
            .add(right.scale(ndc_x * half_w))
            .add(up.scale(ndc_y * half_h))
            .norm();
        (eye, dir)
    }
}

/// Ray vs axis-aligned bounding box intersection; returns `Some(t_near)` if hit.
pub fn ray_aabb(orig: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let mut tmin = f32::NEG_INFINITY;
    let mut tmax = f32::INFINITY;

    for (o, d, mn, mx) in [
        (orig.x, dir.x, min.x, max.x),
        (orig.y, dir.y, min.y, max.y),
        (orig.z, dir.z, min.z, max.z),
    ] {
        if d.abs() < 1e-6 {
            if o < mn || o > mx {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t1 = (mn - o) * inv;
            let mut t2 = (mx - o) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    if tmax >= 0.0 {
        Some(tmin.max(0.0))
    } else {
        None
    }
}
