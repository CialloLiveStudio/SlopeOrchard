use slope_orchard_core::{
    balance::{meets_target, run, Strategy, CONFIGS, SEED_COUNT},
    LevelId, Phase,
};
fn main() {
    println!(
        "{SEED_COUNT} seeds per configuration (0..{})",
        SEED_COUNT - 1
    );
    println!("Level | Strategy | Win % | Mean HP | Mean banked G | Grafts | Replants | FirstEnemy(s) | FirstThreat(s) | Plants@20s | MeanClearSec");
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
        let earliest = |field: fn(&slope_orchard_core::balance::Outcome) -> Option<u32>| {
            runs.iter()
                .filter_map(field)
                .min()
                .map(slope_orchard_core::balance::seconds)
        };
        let enemy = earliest(|r| r.first_enemy_tick);
        let threat = earliest(|r| r.first_threat_tick);
        let samples: Vec<_> = runs.iter().filter_map(|r| r.plants_at_20).collect();
        let plants = (!samples.is_empty())
            .then(|| samples.iter().sum::<usize>() as f32 / samples.len() as f32);
        let show = |value: Option<f32>| value.map_or_else(|| "-".into(), |v| format!("{v:.2}"));
        let clears: Vec<_> = runs.iter().filter(|r| r.phase == Phase::Victory).collect();
        let clear = (!clears.is_empty()).then(|| {
            clears
                .iter()
                .map(|r| slope_orchard_core::balance::seconds(r.elapsed))
                .sum::<f32>()
                / clears.len() as f32
        });
        if cfg.level == LevelId::T1 && !clear.is_some_and(|v| (55.0..=65.0).contains(&v)) {
            println!("[WARN] wolf recruitment time missed");
            warns += 1;
        }
        if cfg.level == LevelId::T3 && !clears.is_empty() {
            let feeds = clears.iter().map(|r| r.feeds).sum::<u32>() as f32 / clears.len() as f32;
            println!(
                "Cauldron {} mean successful feeds: {feeds:.2}",
                cfg.strategy.name()
            );
            if !(6.0..=9.0).contains(&feeds) {
                println!("[WARN] cauldron feed count missed");
                warns += 1;
            }
        }
        if cfg.level == LevelId::T3
            && cfg.strategy == Strategy::Skilled
            && !clear.is_some_and(|v| v > 45. && v < 90.)
        {
            println!("[WARN] cauldron clear time missed");
            warns += 1;
        }
        if cfg.level == LevelId::Bees && cfg.strategy != Strategy::Idle && replants == 0 {
            println!("[WARN] no replants");
            warns += 1;
        }
        println!(
            "{} | {} | {:.2} | {:.2} | {:.2} | {} | {} | {} | {} | {} | {}",
            cfg.level.key(),
            if cfg.level.late() && cfg.strategy == Strategy::Skilled {
                "Skilled + Hellhound"
            } else {
                cfg.strategy.name()
            },
            win,
            hp,
            gold,
            grafts,
            replants,
            show(enemy),
            show(threat),
            show(plants),
            show(clear)
        );
        if matches!(
            cfg.level,
            LevelId::T2 | LevelId::Heavy | LevelId::T3 | LevelId::T4
        ) && (runs.iter().any(|r| {
            r.first_enemy_tick.is_none()
                || r.first_threat_tick.is_none()
                || r.plants_at_20.is_none()
        }) || enemy.is_none_or(|t| t < 5.)
            || threat.is_none_or(|t| t < 22.)
            || (!matches!(cfg.strategy, Strategy::Idle | Strategy::StarterOnly)
                && plants.is_none_or(|p| p < 2.5)))
        {
            println!("[WARN] opening tempo missed");
            warns += 1;
        }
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
            assert!(
                first.first_damage_tick.is_none_or(|t| t >= 15 * 120),
                "{config:?} {:?}",
                first.first_damage_tick
            );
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
