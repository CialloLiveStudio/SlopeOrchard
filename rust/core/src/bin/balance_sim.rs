use slope_orchard_core::{
    balance::{meets_target, run, Strategy, CONFIGS, SEED_COUNT},
    LevelId, Phase,
};
fn main() {
    println!(
        "{SEED_COUNT} seeds per configuration (0..{})",
        SEED_COUNT - 1
    );
    println!("Level | Strategy | Win % | Mean HP | Mean stage G | Grafts | Replants");
    let mut safe_hp = 0.;
    let mut greedy_hp = 0.;
    let mut warns = 0;
    let jobs = CONFIGS.map(|cfg| {
        std::thread::spawn(move || {
            (
                cfg,
                (0..SEED_COUNT)
                    .map(|seed| run(cfg, seed))
                    .collect::<Vec<_>>(),
            )
        })
    });
    for job in jobs {
        let (cfg, runs) = job.join().unwrap();
        let n = runs.len() as f32;
        let win = runs.iter().filter(|r| r.phase == Phase::Victory).count() as f32 * 100. / n;
        let hp = runs.iter().map(|r| r.hp as f32).sum::<f32>() / n;
        let gold = runs.iter().map(|r| r.gold as f32).sum::<f32>() / n;
        let grafts = runs.iter().map(|r| r.grafts).sum::<u32>();
        let replants = runs.iter().map(|r| r.replants).sum::<u32>();
        println!(
            "{:?} | {} | {:.2} | {:.2} | {:.2} | {} | {}",
            cfg.level,
            if cfg.level == LevelId::T4 && cfg.strategy == Strategy::Skilled {
                "Skilled + Hellhound"
            } else {
                cfg.strategy.name()
            },
            win,
            hp,
            gold,
            grafts,
            replants
        );
        if !meets_target(cfg.level, cfg.strategy, win, hp, gold)
            || runs
                .iter()
                .any(|r| !matches!(r.phase, Phase::Victory | Phase::Defeat))
        {
            println!("[WARN] target missed or unfinished run");
            warns += 1;
        }
        if cfg.level == LevelId::T4
            && matches!(
                cfg.strategy,
                Strategy::Greedy | Strategy::Skilled | Strategy::Lulucy
            )
            && (grafts == 0 || replants == 0)
        {
            println!("[WARN] no field graft or no replacement for a withered vine");
            warns += 1;
        }
        if cfg.level == LevelId::T4 {
            match cfg.strategy {
                Strategy::Greedy => greedy_hp = hp,
                Strategy::Skilled => safe_hp = hp,
                _ => {}
            }
        }
    }
    if greedy_hp >= safe_hp {
        println!("[WARN] Greedy-Harvest HP must be lower than Skilled");
        warns += 1;
    }
    println!("Warnings: {warns}");
    if warns > 0 {
        std::process::exit(1);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use slope_orchard_core::balance::Outcome;

    #[test]
    fn balance_sim_smoke() {
        assert!(SEED_COUNT >= 128);
        for config in CONFIGS
            .into_iter()
            .filter(|c| c.level == LevelId::T5 || c.strategy == Strategy::Skilled)
        {
            let first = run(config, 7);
            let repeat = run(config, 7);
            assert!(matches!(first.phase, Phase::Victory | Phase::Defeat));
            assert!(first.first_damage_tick.is_none_or(|t| t >= 15 * 120));
            assert_eq!(first.phase, repeat.phase);
            assert_eq!(first.hp, repeat.hp);
            assert_eq!(first.first_damage_tick, repeat.first_damage_tick);
            assert_eq!(
                first.max_concurrent_monsters,
                repeat.max_concurrent_monsters
            );
            let contributions =
                |outcome: Outcome| outcome.contributions.map(|c| (c.damage, c.kills));
            assert_eq!(contributions(first), contributions(repeat));
            assert!(first.max_concurrent_monsters > 0);
        }
    }
}
