use tower_core::*;

fn play_bot_run(seed: u64, buy_meta: bool) -> (u32, i32, i32, usize, usize, u32, bool) {
    let mut g = Game::new(seed);
    if buy_meta {
        g.meta.shards = 200;
        g.meta.buy(MetaNode::Gold);
        g.meta.buy(MetaNode::Damage);
        g.meta.buy(MetaNode::Hp);
    }
    g.start_new_run();

    let mut max_ticks = 60 * 60 * 8; // up to 8 simulated minutes at 60 FPS
    let mut stuck_counter = 0;
    let mut last_wave = g.wave;
    let mut branch_picks = 0;

    while max_ticks > 0 && !matches!(g.phase, Phase::GameOver | Phase::Victory) {
        max_ticks -= 1;
        let mut inp = InputState::default();

        match g.phase {
            Phase::Build => {
                // Bot greedily builds best unlocked tower on highest-elevation grass tile near path
                let mut spots: Vec<(GridPos, i32)> = g
                    .tiles
                    .iter()
                    .filter(|(p, t)| {
                        (t.kind == TileKind::Grass || t.kind == TileKind::Pine)
                            && !g.towers.iter().any(|tw| tw.pos == **p)
                    })
                    .map(|(p, t)| {
                        let near_path = g.lanes.iter().any(|l| {
                            l.path.iter().any(|pp| pp.dist_sq(*p) <= 4)
                        });
                        (*p, t.height * 10 + if near_path { 20 } else { 0 })
                    })
                    .collect();
                spots.sort_by(|a, b| b.1.cmp(&a.1));

                for kind in [TowerKind::Shredder, TowerKind::Prism, TowerKind::Mortar, TowerKind::Ballista] {
                    let idx = match kind {
                        TowerKind::Ballista => 0,
                        TowerKind::Mortar => 1,
                        TowerKind::Prism => 2,
                        TowerKind::Shredder => 3,
                    };
                    if g.unlocked_towers[idx] && g.gold >= g.tower_cost(kind) {
                        if let Some((p, _)) = spots.first() {
                            g.try_build_tower(kind, *p);
                            break;
                        }
                    }
                }
                // Also try upgrading lowest-level tower if rich
                if let Some(tid) = g
                    .towers
                    .iter()
                    .filter(|t| t.level < 5)
                    .min_by_key(|t| t.level)
                    .map(|t| t.id)
                {
                    g.selected_tower = Some(tid);
                    let _ = g.upgrade_selected();
                }
                // Start wave once not in ChooseBranch
                if g.phase == Phase::Build {
                    inp.key_space = true;
                }
            }
            Phase::DraftCard => {
                inp.key_1 = true;
            }
            Phase::ExpandPath => {
                // Always pick last option to test forks!
                if g.expand_choices.len() >= 3 {
                    inp.key_3 = true;
                } else {
                    inp.key_2 = true;
                }
            }
            Phase::ChooseBranch => {
                inp.key_1 = true;
                branch_picks += 1;
            }
            Phase::Wave => {
                // Just let wave simulate at 1x
            }
            _ => {}
        }

        g.update(1.0 / 60.0, &inp);

        if g.wave == last_wave {
            stuck_counter += 1;
        } else {
            last_wave = g.wave;
            stuck_counter = 0;
        }
        if stuck_counter > 60 * 90 {
            println!(
                "  [STUCK?] seed={} wave={} phase={:?} enemies={} lanes={} towers={}",
                seed,
                g.wave,
                g.phase,
                g.enemies.len(),
                g.lanes.len(),
                g.towers.len()
            );
            break;
        }
    }

    println!(
        "seed={:<4} meta={:<5} result={:?} wave={:>2} hp={:>3}/{} gold={:>4} kills={:>3} towers={:>2} lanes={} lv={} shards=+{} branches={}",
        seed,
        buy_meta,
        g.phase,
        g.wave,
        g.keep_hp,
        g.keep_max_hp,
        g.gold,
        g.kills,
        g.towers.len(),
        g.lanes.len(),
        g.run_level,
        g.run_shards,
        branch_picks,
    );
    (
        g.wave,
        g.keep_hp,
        g.gold,
        g.towers.len(),
        g.lanes.len(),
        g.kills,
        g.phase == Phase::Victory,
    )
}

#[test]
fn headless_soak_report() {
    println!("\n=== HEADLESS SOAK TEST (no meta) ===");
    let mut wins = 0;
    for seed in 1..=8 {
        if play_bot_run(seed, false).6 {
            wins += 1;
        }
    }
    println!("Wins (no meta): {}/8", wins);

    println!("\n=== HEADLESS SOAK TEST (with meta upgrades) ===");
    let mut mwins = 0;
    for seed in 1..=4 {
        if play_bot_run(seed + 100, true).6 {
            mwins += 1;
        }
    }
    println!("Wins (with meta): {}/4", mwins);

    // Check path expansion edge cases: what happens over 20 expands?
    println!("\n=== PATH EXPANSION STRESS TEST ===");
    let mut g = Game::new(999);
    g.start_new_run();
    for step in 1..=20 {
        g.wave = step;
        g.phase = Phase::ExpandPath;
        let mut inp = InputState::default();
        // trigger expand choices
        g.phase = Phase::DraftCard;
        g.card_choices.push(Card {
            id: CardId::HealthBane,
            title: "T",
            subtitle: "T",
            stat_line: "T",
            tier: 1,
            accent: 0xFFFFFFFF,
        });
        inp.key_1 = true;
        g.update(0.016, &inp);
        let mut inp2 = InputState::default();
        inp2.key_2 = true;
        g.update(0.016, &inp2);
        let max_len = g.lanes.iter().map(|l| l.path.len()).max().unwrap_or(0);
        let min_len = g.lanes.iter().map(|l| l.path.len()).min().unwrap_or(0);
        if step % 4 == 0 || step == 20 {
            let xs: Vec<i32> = g.tiles.keys().map(|p| p.x).collect();
            let ys: Vec<i32> = g.tiles.keys().map(|p| p.y).collect();
            println!(
                "  after expand {:>2}: tiles={:>3} lanes={} path_len={}..{} bounds=x[{}..{}] y[{}..{}]",
                step,
                g.tiles.len(),
                g.lanes.len(),
                min_len,
                max_len,
                xs.iter().min().unwrap(),
                xs.iter().max().unwrap(),
                ys.iter().min().unwrap(),
                ys.iter().max().unwrap(),
            );
        }
    }
}
