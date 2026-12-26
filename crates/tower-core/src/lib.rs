pub mod font;
pub mod meta;
pub mod render;
pub mod rng;
pub mod sim;
pub mod sprites;
pub mod types;

pub use meta::{MetaNode, MetaSave};
pub use render::{render_game, Canvas};
pub use sim::{Game, SCREEN_H, SCREEN_W};
pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_run_builds_initial_map_and_keep() {
        let mut g = Game::new(42);
        g.start_new_run();
        assert_eq!(g.phase, Phase::Build);
        assert!(g.tiles.contains_key(&GridPos::new(0, 0)));
        assert_eq!(g.lanes.len(), 1);
        assert!(g.lanes[0].path.len() >= 5);
    }

    #[test]
    fn build_upgrade_and_sell_tower_flow() {
        let mut g = Game::new(7);
        g.start_new_run();
        let build_spot = g
            .tiles
            .iter()
            .find(|(_, t)| t.kind == TileKind::Grass)
            .map(|(p, _)| *p)
            .unwrap();
        let start_gold = g.gold;
        assert!(g.try_build_tower(TowerKind::Ballista, build_spot));
        assert!(g.gold < start_gold);
        assert!(g.upgrade_selected());
        assert_eq!(g.towers[0].level, 2);
        assert!(g.sell_selected());
        assert!(g.towers.is_empty());
    }

    #[test]
    fn render_produces_non_empty_frame() {
        let mut g = Game::new(1);
        g.start_new_run();
        let _ = g.try_build_tower(TowerKind::Ballista, GridPos::new(2, -1));
        g.selected_tower = Some(g.towers[0].id);
        let mut c = Canvas::new(SCREEN_W, SCREEN_H);
        render_game(&g, &mut c);
        assert!(c.buf.iter().any(|&p| p != c.buf[0]));
        if let Ok(path) = std::env::var("DUMP_PREVIEW_PPM") {
            let mut out = format!("P6\n{} {}\n255\n", c.w, c.h).into_bytes();
            for p in &c.buf {
                out.push(((p >> 16) & 0xFF) as u8);
                out.push(((p >> 8) & 0xFF) as u8);
                out.push((p & 0xFF) as u8);
            }
            std::fs::write(path, out).unwrap();
        }
        if let Ok(path) = std::env::var("DUMP_PORTRAIT_PPM") {
            g.set_viewport(1080, 1920);
            c.resize(1080, 1920);
            render_game(&g, &mut c);
            let mut out = format!("P6\n{} {}\n255\n", c.w, c.h).into_bytes();
            for p in &c.buf {
                out.push(((p >> 16) & 0xFF) as u8);
                out.push(((p >> 8) & 0xFF) as u8);
                out.push((p & 0xFF) as u8);
            }
            std::fs::write(path, out).unwrap();
        }
    }
}
