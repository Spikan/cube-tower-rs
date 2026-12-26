use std::collections::VecDeque;
use tower_core::{
    build_all_meshes, Game, InputState, MeshData, MeshId, MetaSave, Scene3D, Sfx, INSTANCE_FLOATS,
    LIGHT_FLOATS,
};

struct WebState {
    game: Game,
    scene: Scene3D,
    meshes: Vec<MeshData>,
    hud_bytes: Vec<u8>,
    meta_export_buf: Vec<u8>,
    meta_import_buf: [u8; 1024],
    sfx_pending: VecDeque<i32>,
}

static mut STATE: Option<WebState> = None;

fn state_mut() -> &'static mut WebState {
    unsafe {
        let ptr = std::ptr::addr_of_mut!(STATE);
        if (*ptr).is_none() {
            let mut game = Game::new(0xC0BE_70AE_2026);
            game.use_external_ui = true;
            let meta_export_buf = game.meta.to_save_string().into_bytes();
            *ptr = Some(WebState {
                game,
                scene: Scene3D::new(),
                meshes: build_all_meshes(),
                hud_bytes: Vec::with_capacity(4096),
                meta_export_buf,
                meta_import_buf: [0u8; 1024],
                sfx_pending: VecDeque::with_capacity(32),
            });
        }
        (*ptr).as_mut().unwrap()
    }
}

fn sfx_code(s: Sfx) -> i32 {
    match s {
        Sfx::Shoot => 1,
        Sfx::Mortar => 2,
        Sfx::Laser => 3,
        Sfx::Shred => 4,
        Sfx::Hit => 5,
        Sfx::Kill => 6,
        Sfx::Build => 7,
        Sfx::Upgrade => 8,
        Sfx::Sell => 9,
        Sfx::Card => 10,
        Sfx::Expand => 11,
        Sfx::WaveStart => 12,
        Sfx::KeepHit => 13,
        Sfx::Victory => 14,
        Sfx::GameOver => 15,
        Sfx::CubeQuip => 16,
    }
}

#[no_mangle]
pub extern "C" fn init(seed: u32) {
    let st = state_mut();
    st.game = Game::new((seed as u64) ^ 0x9E37_79B9_7F4A_7C15);
    st.game.use_external_ui = true;
    st.sfx_pending.clear();
    st.scene.build(&st.game);
    st.hud_bytes = st.game.hud_json().into_bytes();
}

#[no_mangle]
pub extern "C" fn set_viewport(w: usize, h: usize) {
    let st = state_mut();
    st.game.set_viewport(w.clamp(320, 3840), h.clamp(320, 3840));
}

#[no_mangle]
pub extern "C" fn ui_action(action: u32, arg: u32) {
    let st = state_mut();
    st.game.ui_action(action, arg);
}

#[no_mangle]
pub extern "C" fn mesh_count() -> usize {
    MeshId::COUNT
}

#[no_mangle]
pub extern "C" fn mesh_verts_ptr(id: usize) -> *const f32 {
    state_mut().meshes[id].verts.as_ptr()
}

#[no_mangle]
pub extern "C" fn mesh_verts_len(id: usize) -> usize {
    state_mut().meshes[id].verts.len()
}

#[no_mangle]
pub extern "C" fn mesh_indices_ptr(id: usize) -> *const u16 {
    state_mut().meshes[id].indices.as_ptr()
}

#[no_mangle]
pub extern "C" fn mesh_indices_len(id: usize) -> usize {
    state_mut().meshes[id].indices.len()
}

#[no_mangle]
pub extern "C" fn step(
    dt: f32,
    mx: f32,
    my: f32,
    drag_dx: f32,
    drag_dy: f32,
    scroll: f32,
    pan_x: f32,
    pan_y: f32,
    orbit_delta: f32,
    pitch_delta: f32,
    flags: u32,
) {
    let st = state_mut();
    let bit = |b: u32| (flags & (1 << b)) != 0;
    let input = InputState {
        mouse_x: mx,
        mouse_y: my,
        left_click: bit(0),
        right_click: bit(1),
        left_down: bit(2),
        right_down: bit(3),
        drag_dx,
        drag_dy,
        scroll,
        pan_x,
        pan_y,
        orbit_delta,
        pitch_delta,
        key_1: bit(4),
        key_2: bit(5),
        key_3: bit(6),
        key_4: bit(7),
        key_space: bit(8),
        key_escape: bit(9),
        key_speed: bit(10),
        key_upgrade: bit(11),
        key_sell: bit(12),
        key_target: bit(13),
        key_restart: bit(14),
        key_center: bit(15),
    };

    st.game.update(dt.clamp(0.0, 0.05), &input);

    let events = st.game.take_sfx();
    if !st.game.muted {
        for s in events {
            if st.sfx_pending.len() < 32 {
                st.sfx_pending.push_back(sfx_code(s));
            }
        }
    }

    st.scene.build(&st.game);
    st.hud_bytes = st.game.hud_json().into_bytes();
}

#[no_mangle]
pub extern "C" fn globals_ptr() -> *const f32 {
    state_mut().scene.globals.as_ptr()
}

#[no_mangle]
pub extern "C" fn globals_len() -> usize {
    state_mut().scene.globals.len()
}

#[no_mangle]
pub extern "C" fn inst_ptr(mesh_id: usize) -> *const f32 {
    state_mut().scene.mesh_instances[mesh_id].as_ptr()
}

#[no_mangle]
pub extern "C" fn inst_count(mesh_id: usize) -> usize {
    state_mut().scene.mesh_instances[mesh_id].len() / INSTANCE_FLOATS
}

#[no_mangle]
pub extern "C" fn lights_ptr() -> *const f32 {
    state_mut().scene.lights.as_ptr()
}

#[no_mangle]
pub extern "C" fn lights_len() -> usize {
    state_mut().scene.lights.len()
}

#[no_mangle]
pub extern "C" fn light_count() -> usize {
    state_mut().scene.lights.len() / LIGHT_FLOATS
}

#[no_mangle]
pub extern "C" fn hud_ptr() -> *const u8 {
    state_mut().hud_bytes.as_ptr()
}

#[no_mangle]
pub extern "C" fn hud_len() -> usize {
    state_mut().hud_bytes.len()
}

#[no_mangle]
pub extern "C" fn poll_sfx() -> i32 {
    state_mut().sfx_pending.pop_front().unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn meta_export_ptr() -> *const u8 {
    let st = state_mut();
    st.meta_export_buf = st.game.meta.to_save_string().into_bytes();
    st.meta_export_buf.as_ptr()
}

#[no_mangle]
pub extern "C" fn meta_export_len() -> usize {
    state_mut().meta_export_buf.len()
}

#[no_mangle]
pub extern "C" fn meta_import_buf_ptr() -> *mut u8 {
    state_mut().meta_import_buf.as_mut_ptr()
}

#[no_mangle]
pub extern "C" fn meta_import_apply(len: usize) {
    let st = state_mut();
    let n = len.min(st.meta_import_buf.len());
    if let Ok(s) = std::str::from_utf8(&st.meta_import_buf[..n]) {
        st.game.meta = MetaSave::parse_str(s);
        st.hud_bytes = st.game.hud_json().into_bytes();
    }
}
