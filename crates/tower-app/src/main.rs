use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Window, WindowOptions};
use tower_core::{render_game, Canvas, Game, InputState, Sfx, SCREEN_H, SCREEN_W};

struct Voice {
    freq: f32,
    end_freq: f32,
    t: f32,
    dur: f32,
    amp: f32,
    noise: f32,
    phase: f32,
    soft_lpf: f32,
}

struct AudioEngine {
    voices: Vec<Voice>,
    sample_rate: f32,
    rng: u32,
}

impl AudioEngine {
    fn new(sample_rate: f32) -> Self {
        Self {
            voices: Vec::with_capacity(32),
            sample_rate,
            rng: 0x1234_5678,
        }
    }

    fn trigger(&mut self, sfx: Sfx) {
        if self.voices.len() > 24 {
            self.voices.remove(0);
        }
        // Smooth modern acoustic-like plucks, soft filtered thumps & warm chimes
        let v = match sfx {
            Sfx::Shoot => Voice { freq: 520.0, end_freq: 210.0, t: 0.0, dur: 0.075, amp: 0.09, noise: 0.10, phase: 0.0, soft_lpf: 0.0 },
            Sfx::Mortar => Voice { freq: 145.0, end_freq: 46.0, t: 0.0, dur: 0.24, amp: 0.18, noise: 0.25, phase: 0.0, soft_lpf: 0.0 },
            Sfx::Laser => Voice { freq: 760.0, end_freq: 440.0, t: 0.0, dur: 0.09, amp: 0.06, noise: 0.02, phase: 0.0, soft_lpf: 0.0 },
            Sfx::Shred => Voice { freq: 340.0, end_freq: 170.0, t: 0.0, dur: 0.09, amp: 0.08, noise: 0.22, phase: 0.0, soft_lpf: 0.0 },
            Sfx::Hit => Voice { freq: 260.0, end_freq: 130.0, t: 0.0, dur: 0.045, amp: 0.05, noise: 0.12, phase: 0.0, soft_lpf: 0.0 },
            Sfx::Kill => Voice { freq: 440.0, end_freq: 660.0, t: 0.0, dur: 0.12, amp: 0.10, noise: 0.04, phase: 0.0, soft_lpf: 0.0 },
            Sfx::Build => Voice { freq: 330.0, end_freq: 495.0, t: 0.0, dur: 0.11, amp: 0.12, noise: 0.02, phase: 0.0, soft_lpf: 0.0 },
            Sfx::Upgrade => Voice { freq: 440.0, end_freq: 880.0, t: 0.0, dur: 0.22, amp: 0.12, noise: 0.0, phase: 0.0, soft_lpf: 0.0 },
            Sfx::Sell => Voice { freq: 540.0, end_freq: 360.0, t: 0.0, dur: 0.12, amp: 0.09, noise: 0.0, phase: 0.0, soft_lpf: 0.0 },
            Sfx::Card => Voice { freq: 523.25, end_freq: 783.99, t: 0.0, dur: 0.18, amp: 0.11, noise: 0.0, phase: 0.0, soft_lpf: 0.0 },
            Sfx::Expand => Voice { freq: 293.66, end_freq: 440.0, t: 0.0, dur: 0.22, amp: 0.12, noise: 0.04, phase: 0.0, soft_lpf: 0.0 },
            Sfx::WaveStart => Voice { freq: 196.0, end_freq: 293.66, t: 0.0, dur: 0.28, amp: 0.14, noise: 0.02, phase: 0.0, soft_lpf: 0.0 },
            Sfx::KeepHit => Voice { freq: 130.0, end_freq: 44.0, t: 0.0, dur: 0.28, amp: 0.20, noise: 0.24, phase: 0.0, soft_lpf: 0.0 },
            Sfx::Victory => Voice { freq: 523.25, end_freq: 1046.5, t: 0.0, dur: 0.50, amp: 0.14, noise: 0.0, phase: 0.0, soft_lpf: 0.0 },
            Sfx::GameOver => Voice { freq: 220.0, end_freq: 90.0, t: 0.0, dur: 0.45, amp: 0.14, noise: 0.06, phase: 0.0, soft_lpf: 0.0 },
            Sfx::CubeQuip => Voice { freq: 240.0, end_freq: 215.0, t: 0.0, dur: 0.08, amp: 0.05, noise: 0.0, phase: 0.0, soft_lpf: 0.0 },
        };
        self.voices.push(v);
    }

    fn next_sample(&mut self) -> f32 {
        let mut out = 0.0;
        let dt = 1.0 / self.sample_rate;
        let mut i = 0;
        while i < self.voices.len() {
            let v = &mut self.voices[i];
            if v.t >= v.dur {
                self.voices.swap_remove(i);
                continue;
            }
            let p = v.t / v.dur;
            let f = v.freq + (v.end_freq - v.freq) * p;
            v.phase += f * dt;
            // Warm sine + subtle 2nd harmonic instead of harsh 8-bit square wave
            let tau = std::f32::consts::TAU;
            let tone = (v.phase * tau).sin() * 0.8 + (v.phase * tau * 2.0).sin() * 0.2;
            self.rng ^= self.rng << 13;
            self.rng ^= self.rng >> 17;
            self.rng ^= self.rng << 5;
            let raw_nz = (self.rng as f32 / u32::MAX as f32) * 2.0 - 1.0;
            v.soft_lpf += (raw_nz - v.soft_lpf) * 0.18;
            // Smooth attack + exponential decay envelope
            let attack = (p / 0.06).min(1.0);
            let decay = (1.0 - p).powf(1.8);
            let env = attack * decay;
            out += (tone * (1.0 - v.noise) + v.soft_lpf * v.noise) * v.amp * env;
            v.t += dt;
            i += 1;
        }
        out.clamp(-0.65, 0.65)
    }
}

fn start_audio() -> Option<(Arc<Mutex<AudioEngine>>, cpal::Stream)> {
    let host = cpal::default_host();
    let device = host.default_output_device()?;
    let config = device.default_output_config().ok()?;
    let sample_rate = config.sample_rate().0 as f32;
    let channels = config.channels() as usize;
    let engine = Arc::new(Mutex::new(AudioEngine::new(sample_rate)));
    let eng_cb = Arc::clone(&engine);

    let stream = device
        .build_output_stream(
            &config.into(),
            move |data: &mut [f32], _| {
                if let Ok(mut e) = eng_cb.lock() {
                    for frame in data.chunks_mut(channels) {
                        let s = e.next_sample();
                        for sample in frame.iter_mut() {
                            *sample = s;
                        }
                    }
                }
            },
            |_err| {},
            None,
        )
        .ok()?;
    stream.play().ok()?;
    Some((engine, stream))
}

fn main() {
    let mut window = Window::new(
        "Cube Tower",
        SCREEN_W,
        SCREEN_H,
        WindowOptions {
            resize: true,
            ..WindowOptions::default()
        },
    )
    .expect("failed to create window");

    window.set_target_fps(60);

    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0xC0BE_70AE_2026);

    let mut game = Game::new(seed);
    let mut canvas = Canvas::new(SCREEN_W, SCREEN_H);
    let audio = start_audio();

    let mut last_frame = Instant::now();
    let mut prev_left = false;
    let mut prev_right = false;
    let mut prev_mx = SCREEN_W as f32 * 0.5;
    let mut prev_my = SCREEN_H as f32 * 0.5;

    while window.is_open() {
        let now = Instant::now();
        let dt = now.duration_since(last_frame).as_secs_f32().clamp(0.0, 0.05);
        last_frame = now;

        let (mx, my) = window
            .get_mouse_pos(MouseMode::Clamp)
            .unwrap_or((prev_mx, prev_my));
        let left_down = window.get_mouse_down(MouseButton::Left);
        let right_down = window.get_mouse_down(MouseButton::Right);
        let scroll = window.get_scroll_wheel().map(|(_, y)| y).unwrap_or(0.0);

        let pan_x = (if window.is_key_down(Key::D) || window.is_key_down(Key::Right) {
            1.0
        } else {
            0.0
        }) - (if window.is_key_down(Key::A) || window.is_key_down(Key::Left) {
            1.0
        } else {
            0.0
        });
        let pan_y = (if window.is_key_down(Key::S) || window.is_key_down(Key::Down) {
            1.0
        } else {
            0.0
        }) - (if window.is_key_down(Key::W) || window.is_key_down(Key::Up) {
            1.0
        } else {
            0.0
        });

        let input = InputState {
            mouse_x: mx,
            mouse_y: my,
            left_click: left_down && !prev_left,
            right_click: right_down && !prev_right,
            left_down,
            right_down,
            drag_dx: mx - prev_mx,
            drag_dy: my - prev_my,
            scroll,
            pan_x,
            pan_y,
            key_1: window.is_key_pressed(Key::Key1, KeyRepeat::No),
            key_2: window.is_key_pressed(Key::Key2, KeyRepeat::No),
            key_3: window.is_key_pressed(Key::Key3, KeyRepeat::No),
            key_4: window.is_key_pressed(Key::Key4, KeyRepeat::No),
            key_space: window.is_key_pressed(Key::Space, KeyRepeat::No),
            key_escape: window.is_key_pressed(Key::Escape, KeyRepeat::No),
            key_speed: window.is_key_pressed(Key::F, KeyRepeat::No),
            key_upgrade: window.is_key_pressed(Key::U, KeyRepeat::No),
            key_sell: window.is_key_pressed(Key::X, KeyRepeat::No),
            key_target: window.is_key_pressed(Key::T, KeyRepeat::No),
            key_restart: window.is_key_pressed(Key::R, KeyRepeat::No),
            key_center: window.is_key_pressed(Key::C, KeyRepeat::No),
        };

        prev_left = left_down;
        prev_right = right_down;
        prev_mx = mx;
        prev_my = my;

        game.update(dt, &input);

        let sfx_events = game.take_sfx();
        if !game.muted {
            if let Some((ref eng, _)) = audio {
                if let Ok(mut e) = eng.lock() {
                    for s in sfx_events {
                        e.trigger(s);
                    }
                }
            }
        }

        render_game(&game, &mut canvas);
        window
            .update_with_buffer(&canvas.buf, SCREEN_W, SCREEN_H)
            .expect("failed to present frame");
    }
}
