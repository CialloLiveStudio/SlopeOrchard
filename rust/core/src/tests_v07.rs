use super::*;
use FruitKind::*;

fn start(id: LevelId) -> Orchard {
    let mut g = Orchard::new(id, 7);
    assert!(g.start_battle());
    g
}
fn ticks(g: &mut Orchard, n: u32) {
    for _ in 0..n {
        g.step();
    }
}
fn close(x: f32, y: f32) {
    assert!((x - y).abs() < 0.002, "{x} vs {y}");
}
fn fruit(g: &mut Orchard, slot: usize, kind: FruitKind, age: u32) {
    g.slots[slot] = Some(SlotItem::Fruit(Fruit {
        first_crop: false,
        kind,
        age,
    }));
}

#[test]
fn warmup_and_finale_follow_battle_time_even_on_an_empty_field() {
    for id in [LevelId::T2, LevelId::T3, LevelId::T4] {
        let mut g = start(id);
        let mut opening = vec![];
        let mut last_middle = 0;
        let mut first_frog = None;
        let mut first_bee = None;
        let mut banner_frames = 0;
        for tick in 0..68 * 120 {
            g.step();
            for m in g.monsters.drain(..) {
                if tick < 22 * 120 {
                    assert_eq!(m.kind, MonsterKind::GreenSlime);
                    opening.push(tick);
                } else if tick < 65 * 120 {
                    last_middle = tick;
                    match m.kind {
                        MonsterKind::JumpFrog => {
                            first_frog.get_or_insert(tick);
                        }
                        MonsterKind::FruitBee => {
                            first_bee.get_or_insert(tick);
                        }
                        _ => {}
                    }
                } else {
                    assert!(tick >= 65 * 120 + 264);
                }
            }
            if id == LevelId::T4 && (22 * 120 - 264..22 * 120).contains(&tick) {
                assert!(g.huge_wave_banner_ticks() > 0);
            } else if (65 * 120..65 * 120 + 264).contains(&tick) {
                assert_eq!(g.huge_wave_banner_ticks(), 65 * 120 + 264 - tick);
                banner_frames += 1;
            } else {
                assert_eq!(g.huge_wave_banner_ticks(), 0);
            }
        }
        assert_eq!(opening.len(), 3);
        assert!(opening[0] >= 600 && opening[2] <= 20 * 120);
        assert!(opening
            .windows(2)
            .all(|p| (720..=840).contains(&(p[1] - p[0]))));
        assert!((780..=960).contains(&(65 * 120 - last_middle)));
        assert_eq!(banner_frames, 264);
        assert!(g.spawned[0] > 0);
        if id == LevelId::T4 {
            assert!((3600..3660).contains(&first_frog.unwrap()));
            assert!((5520..5580).contains(&first_bee.unwrap()));
        }
    }
}

#[test]
fn live_planting_starts_at_38_percent_for_the_first_crop_only() {
    for kind in FruitKind::SEEDS {
        let mut g = start(LevelId::T4);
        assert!(matches!(g.slots[0], Some(SlotItem::Fruit(f)) if f.growth() == 0.));
        ticks(&mut g, 360);
        assert!(g.plant_seed_card(kind, 1));
        let Some(SlotItem::Fruit(f)) = g.slots[1] else {
            panic!()
        };
        close(f.growth(), 0.38);
        assert!((180..=300).contains(&f.mature_ticks()));
        ticks(&mut g, f.mature_ticks() - 1);
        assert!(matches!(g.slots[1], Some(SlotItem::Fruit(f)) if f.stage() == Stage::Small));
        g.step();
        assert!(matches!(g.slots[1], Some(SlotItem::Fruit(f)) if f.stage() == Stage::Mature));
        assert!(g.cut_fruit(1));
        assert!(
            matches!(g.slots[1], Some(SlotItem::Fruit(f)) if f.growth() == 0. && f.mature_ticks() == kind.mature_ticks())
        );
        let mut sandbox = Orchard::new(LevelId::Sandbox, 0);
        assert!(sandbox.equip_plant(0, kind));
        assert!(matches!(sandbox.slots[0], Some(SlotItem::Fruit(f)) if f.growth() == 0.38));
    }
}

#[test]
fn basket_accepts_a_grazing_uphill_slash() {
    let mut g = start(LevelId::T2);
    // Offset perpendicular to this up-left trajectory.
    for (offset, caught) in [(17., true), (17.5, false)] {
        let d = offset / 2.0_f32.sqrt();
        let mid = Point::new(BASKET.x + d, BASKET.y - d);
        let old = Point::new(mid.x + 5., mid.y + 5.);
        let mut body = Body::new(
            1,
            RedApple,
            Stage::Mature,
            Point::new(mid.x - 5., mid.y - 5.),
            Point::new(-100., -100.),
        );
        body.harvested = true;
        assert_eq!(g.catch_basket(&mut body, old), caught);
    }
    assert_eq!(g.stage_gold, 10);
}

#[test]
fn openings_cards_and_progress_gates() {
    let g = start(LevelId::T1);
    assert_eq!(g.slots.iter().flatten().count(), 4);
    assert!(g
        .slots
        .iter()
        .flatten()
        .all(|s| matches!(s,SlotItem::Fruit(f) if f.kind==RedApple)));
    assert!(!g.basket_enabled() && !g.hybrid_craft_enabled() && !g.garden_enabled());
    for id in [LevelId::T2, LevelId::T3, LevelId::T4] {
        let mut g = start(id);
        assert!(matches!(g.slots[0],Some(SlotItem::Fruit(f)) if f.kind==RedApple));
        assert!(g.slots[1..].iter().all(Option::is_none));
        assert_eq!(g.seed_cards().map(|s| s.cooldown_rem), [0., 1.5, 3., 0.]);
        assert_eq!(g.seed_cards().map(|s| s.cooldown_max), [5., 8., 12., 7.]);
        assert_eq!(g.plant_seed_card(SlimeBerry, 1), id != LevelId::T2);
        assert_eq!(g.hybrid_craft_enabled(), id == LevelId::T4);
    }
    let g = Orchard::with_progress(LevelId::T2, 0, true);
    assert!(!g.hybrid_craft_enabled() && !g.seed_cards()[3].ready);
    let g = start(LevelId::T5);
    assert!(g.conveyor() && g.basket_enabled() && !g.garden_enabled() && !g.hybrid_craft_enabled());
}

#[test]
fn free_cards_are_independent_and_drag_scales_the_entire_simulation() {
    let mut g = start(LevelId::T3);
    assert!(!g.plant_seed_card(RedApple, 0) && !g.plant_seed_card(Quake, 1));
    g.set_card_drag_active(true);
    ticks(&mut g, 120);
    assert_eq!(g.elapsed, 42);
    fruit(&mut g, 0, RedApple, 240);
    assert!(g.click_cut(g.slot_snapshot(0).fruit_center));
    assert!(g.card_drag_active && g.bodies.len() == 1);
    assert!(g.plant_seed_card(RedApple, 1));
    assert!(!g.card_drag_active && !g.plant_seed_card(RedApple, 2));
    assert!(g.plant_seed_card(SlimeBerry, 2));
    ticks(&mut g, 599);
    assert!(!g.seed_cards()[0].ready);
    ticks(&mut g, 1);
    assert!(g.seed_cards()[0].ready && !g.seed_cards()[3].ready);
}

#[test]
fn live_graft_spends_one_core_restores_health_and_caps_growth_for_all_recipes() {
    for a in FruitKind::SEEDS {
        for b in FruitKind::SEEDS {
            let mut g = start(LevelId::T4);
            ticks(&mut g, 720);
            fruit(&mut g, 0, a, a.growth_ticks());
            g.vine_hp[0] = 1.;
            let recipe = a.combine(b).unwrap();
            assert_eq!(g.preview_graft(PlantSource::Seed(b), 0), Some(recipe));
            assert!(!g.merge(PlantSource::Seed(b), 0));
            assert!(!g.graft_seed_card(b, 0));
            g.inspiration = 200.;
            assert!(g.graft_seed_card(b, 0));
            close(g.inspiration, 100.);
            assert!(
                matches!(g.slots[0],Some(SlotItem::Fruit(f)) if f.kind==recipe && f.growth()==0.5)
            );
            assert_eq!(g.slot_snapshot(0).vine_hp, 100.);
            assert!(!g.seed_cards()[b as usize].ready);
            assert!(!g.graft_seed_card(a, 0) && g.preview_seed_graft(a, 0).is_none());
            assert!(matches!(g.events.back(),Some(VfxEvent::Synthesis(_,k)) if *k==recipe));
        }
    }
    let mut g = Orchard::new(LevelId::Sandbox, 1);
    fruit(&mut g, 0, RedApple, 120);
    assert!(g.graft_seed_card(SlimeBerry, 0));
    assert!(matches!(g.slots[0],Some(SlotItem::Fruit(f)) if f.growth()==0.25));
    assert!(g.seed_cards().iter().all(|c| c.ready));
}

#[test]
fn inspiration_passive_gain_independent_intervals_and_cap() {
    let mut g = start(LevelId::T4);
    ticks(&mut g, 120);
    close(g.inspiration, 1.8);
    fn tricks(g: &mut Orchard) {
        for (t, amount) in [
            (Trick::Chime, 10.),
            (Trick::Bat, 12.),
            (Trick::Combo, 8.),
            (Trick::Zoom, 15.),
            (Trick::Oil, 10.),
        ] {
            let old = g.inspiration;
            g.trick(t);
            close(g.inspiration, old + amount);
        }
    }
    tricks(&mut g);
    ticks(&mut g, 47);
    let old = g.inspiration;
    for t in [
        Trick::Chime,
        Trick::Bat,
        Trick::Combo,
        Trick::Zoom,
        Trick::Oil,
    ] {
        g.trick(t);
    }
    close(g.inspiration, old);
    g.step();
    tricks(&mut g);
    g.inspiration = 199.99;
    g.step();
    assert_eq!(g.snapshot().cores, 2);
    close(g.inspiration, 200.);
}

#[test]
fn chime_batted_combo_kills_and_oil_use_actual_collision_events() {
    let mut g = start(LevelId::T4);
    assert!(g.equip_chime(3));
    assert!(g.click_cut(g.slot_snapshot(3).fruit_center));
    close(g.inspiration, 10.);
    for _ in 0..2 {
        g.place_monster(MonsterKind::GreenSlime, 330.);
        let m = g.monsters.last_mut().unwrap();
        m.hp = 1;
        m.fragile = true;
    }
    let mut b = Body::new(
        99,
        RedApple,
        Stage::Giant,
        g.monsters[0].pos,
        Point::new(100., 0.),
    );
    b.home_run = true;
    g.bodies.push(b);
    g.step();
    close(g.inspiration, 10. + 12. + 8. + 4. + 10. + 1.8 * DT);
    assert_eq!(g.stats.assists.detonations, 2);
}

#[test]
fn angled_apple_charges_zoom_without_companion_damage() {
    let mut g = start(LevelId::T4);
    let pos = g.hound().unwrap().pos;
    g.bodies.push(Body::new(
        99,
        RedApple,
        Stage::Mature,
        pos,
        Point::new(2., 1.),
    ));
    g.step();
    close(g.inspiration, 15. + 1.8 * DT);
    assert_eq!(g.stats.assists.zoomies, 1);
}

#[test]
fn bees_destroy_hybrid_vines_and_interrupted_gnawing_recovers() {
    let mut g = tests::isolated_sandbox();
    fruit(&mut g, 5, Quake, 0);
    g.spawn(MonsterKind::FruitBee);
    g.monsters[0].pos = Point::new(SLOTS[5] + 7., TRELLIS_Y);
    ticks(&mut g, 120);
    let hp = g.slot_snapshot(5).vine_hp;
    close(hp, 100. - 100. / 7.5);
    assert!(g.slot_snapshot(5).is_being_gnawed);
    assert!(g.trigger_home_run(g.monsters[0].pos));
    ticks(&mut g, 240);
    close(g.slot_snapshot(5).vine_hp, hp);
    assert!(!g.slot_snapshot(5).is_being_gnawed);
    ticks(&mut g, 120);
    close(g.slot_snapshot(5).vine_hp, (hp + 15.).min(100.));
    ticks(&mut g, 120);
    close(g.slot_snapshot(5).vine_hp, 100.);
    g.spawn(MonsterKind::FruitBee);
    g.monsters.last_mut().unwrap().pos = Point::new(SLOTS[5] + 7., TRELLIS_Y);
    ticks(&mut g, 899);
    assert!(g.slots[5].is_some());
    g.step();
    assert!(g.slots[5].is_none());
    assert!(g
        .events
        .iter()
        .any(|e| matches!(e, VfxEvent::VineWithered(_))));
    assert!(g.plant_seed_card(RedApple, 5));
    close(g.slot_snapshot(5).vine_hp, 100.);
}

#[test]
fn shears_only_remove_vines_and_recover_after_180_ticks() {
    let mut g = start(LevelId::T2);
    assert!(!g.use_shears(1) && !g.use_shears(usize::MAX));
    g.set_card_drag_active(true);
    assert!(g.use_shears(0) && !g.card_drag_active && g.slots[0].is_none());
    assert!(matches!(g.events.back(), Some(VfxEvent::VineSheared(_))));
    assert!(g.plant_seed_card(RedApple, 0));
    ticks(&mut g, 179);
    assert!(!g.use_shears(0));
    g.step();
    assert!(g.use_shears(0));
    let mut g = Orchard::new(LevelId::Sandbox, 5);
    assert!(g.use_shears(0) && g.use_shears(1) && !g.use_shears(3));
}

#[test]
fn cut_and_return_to_basket_prices_rejection_and_settlement() {
    for (kind, stage, gold) in [
        (RedApple, Stage::Small, 0),
        (RedApple, Stage::Mature, 10),
        (ArmoredPumpkin, Stage::Mature, 15),
        (RedApple, Stage::Giant, 30),
        (Candy, Stage::Giant, 45),
    ] {
        let mut g = start(LevelId::T4);
        let age = match stage {
            Stage::Small => kind.hanging_ticks(),
            Stage::Mature => kind.mature_ticks(),
            Stage::Giant => kind.growth_ticks(),
        };
        fruit(&mut g, 0, kind, age);
        let center = g.slot_snapshot(0).fruit_center;
        assert_eq!(
            g.slash_cut(
                Point::new(center.x + 5., center.y + 5.),
                center,
                -MAX_CUT_VX
            ),
            1
        );
        assert!(g.bodies[0].velocity.y < 0.);
        for _ in 0..120 {
            g.step();
            if g.events
                .iter()
                .any(|e| matches!(e,VfxEvent::Basket(_,s,n) if *s==stage && *n==gold))
            {
                break;
            }
        }
        assert!(g.events.iter().any(|e| matches!(e, VfxEvent::Basket(..))));
        assert_eq!(g.stage_gold, gold);
        close(g.inspiration, g.elapsed as f32 * 1.8 * DT);
        if gold == 0 {
            assert!(g.bodies[0].velocity.x > 0. && g.bodies[0].velocity.y < 0.);
        } else {
            assert!(g.bodies.is_empty());
        }
        assert_eq!(g.result_gold_earned(), 0);
        g.phase = Phase::Victory;
        assert_eq!(g.result_gold_earned(), gold);
        g.phase = Phase::Defeat;
        assert_eq!(g.result_gold_earned(), gold / 2);
    }
    let mut g = start(LevelId::T2);
    fruit(&mut g, 5, RedApple, 240);
    g.cut_fruit(5);
    let mut aim = g.bodies[0].pos;
    aim.x -= 8.;
    assert!(g.trigger_home_run(aim));
    ticks(&mut g, 120);
    assert_eq!(g.stage_gold, 10);
}
