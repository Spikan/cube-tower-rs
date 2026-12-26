use std::collections::VecDeque;
use tower_core::{render_game, Canvas, Game, InputState, Sfx, SCREEN_H, SCREEN_W};

struct WebState {
    game: Game,
    canvas: Canvas,
    rgba: Vec<u8>,
    sfx_pending: VecDeque<i32>,
}

static mut STATE: Option<WebState> = None;

fn state_mut() -> &'static mut WebState {
    unsafe {
        let ptr = std::ptr::addr_of_mut!(STATE);
        if (*ptr).is_none() {
            *ptr = Some(WebState {
                game: Game::new(0xC0BE_70AE_2026),
                canvas: Canvas::new(SCREEN_W, SCREEN_H),
                rgba: vec![255; SCREEN_W * SCREEN_H * 4],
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
    st.sfx_pending.clear();
}

#[no_mangle]
pub extern "C" fn set_viewport(w: usize, h: usize) {
    let st = state_mut();
    let w = w.clamp(320, 2560);
    let h = h.clamp(320, 2560);
    st.game.set_viewport(w, h);
    st.canvas.resize(w, h);
    st.rgba.resize(w * h * 4, 255);
}

#[no_mangle]
pub extern "C" fn screen_w() -> usize {
    state_mut().canvas.w
}

#[no_mangle]
pub extern "C" fn screen_h() -> usize {
    state_mut().canvas.h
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

    render_game(&st.game, &mut st.canvas);

    // Convert 0xAARRGGBB -> [R, G, B, 255] for HTML5 ImageData
    for (i, &px) in st.canvas.buf.iter().enumerate() {
        let o = i * 4;
        st.rgba[o] = ((px >> 16) & 0xFF) as u8;
        st.rgba[o + 1] = ((px >> 8) & 0xFF) as u8;
        st.rgba[o + 2] = (px & 0xFF) as u8;
        st.rgba[o + 3] = 255;
    }
}

#[no_mangle]
pub extern "C" fn rgba_ptr() -> *const u8 {
    state_mut().rgba.as_ptr()
}

#[no_mangle]
pub extern "C" fn rgba_len() -> usize {
    state_mut().rgba.len()
}

#[no_mangle]
pub extern "C" fn poll_sfx() -> i32 {
    state_mut().sfx_pending.pop_front().unwrap_or(0)
}
