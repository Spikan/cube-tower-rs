pub mod math3d;
pub mod meshes;
pub mod meta;
pub mod rng;
pub mod scene;
pub mod sim;
pub mod types;

pub use math3d::{ray_aabb, Camera3D, Mat4, Vec3};
pub use meshes::{build_all_meshes, MeshData, MeshId};
pub use meta::{MetaNode, MetaSave};
pub use scene::{Scene3D, INSTANCE_FLOATS, LIGHT_FLOATS, MAX_POINT_LIGHTS};
pub use sim::{tile_top_y, Game, SCREEN_H, SCREEN_W};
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
        g.selected_tower = Some(g.towers[0].id);
        assert!(g.upgrade_selected());
        assert_eq!(g.towers[0].level, 2);
        assert!(g.sell_selected());
        assert!(g.towers.is_empty());
    }

    #[test]
    fn meshes_and_3d_scene_pack_cleanly() {
        let meshes = build_all_meshes();
        assert_eq!(meshes.len(), MeshId::COUNT);
        for (i, m) in meshes.iter().enumerate() {
            assert!(!m.verts.is_empty(), "mesh {} empty verts", i);
            assert!(!m.indices.is_empty(), "mesh {} empty indices", i);
        }
        let mut g = Game::new(1);
        g.start_new_run();
        let _ = g.try_build_tower(TowerKind::Ballista, GridPos::new(2, -1));
        let mut scene = Scene3D::new();
        scene.build(&g);
        let total_instances: usize = scene
            .mesh_instances
            .iter()
            .map(|v| v.len() / INSTANCE_FLOATS)
            .sum();
        assert!(total_instances > 20);
        let hud = g.hud_json();
        assert!(hud.contains("\"phase\":\"build\""));
    }
}
