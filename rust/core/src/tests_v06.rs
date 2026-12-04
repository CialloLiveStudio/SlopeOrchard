use super::*;
use FruitKind::*;
use MonsterKind::*;

#[test]
fn story_unlocks_recipes_independently_of_master() {
    for id in [LevelId::T1, LevelId::T2, LevelId::T3] {
        let mut g = Orchard::with_progress(id, 2, false);
        assert!(!g.grafting_unlocked() && !g.set_lulucy(true));
        assert_eq!(
            g.available_plants().contains(&SlimeBerry),
            id == LevelId::T3
        );
    }
    for id in [LevelId::T4, LevelId::Sandbox] {
        let mut g = Orchard::with_progress(id, 2, true);
        for master in [Master::Lulucy, Master::Hellhound] {
            assert!(if master == Master::Lulucy {
                g.set_lulucy(true)
            } else {
                g.set_hellhound(true)
            });
            assert_eq!(g.master(), Some(master));
            assert_eq!(g.hound().is_some(), master == Master::Hellhound);
            if id == LevelId::Sandbox {
                for a in FruitKind::SEEDS {
                    for b in FruitKind::SEEDS {
                        assert!(g.equip_plant(0, a) && g.drop_seed(b, 0));
                        assert!(
                            matches!(g.slots[0],Some(SlotItem::Fruit(f)) if Some(f.kind)==a.combine(b))
                        );
                    }
                }
            }
        }
        assert_eq!(g.set_hellhound(false), id == LevelId::Sandbox);
        if id == LevelId::Sandbox {
            assert!(g.master().is_none());
        } else {
            assert!(g.start_battle());
            assert!(!g.set_lulucy(true));
        }
    }
}

fn feed_body(kind: FruitKind, stage: Stage, bat: bool) -> Body {
    let mut b = Body::new(
        900,
        kind,
        stage,
        Point::new(CAULDRON.x, CAULDRON.y + 1.),
        Point::new(0., 180.),
    );
    b.harvested = true;
    b.home_run = bat;
    b
}

#[test]
fn cauldron_uses_downward_mouth_crossing_and_clamps_capture() {
    let old = Point::new(CAULDRON.x, CAULDRON.y - 2.);
    for (kind, stage, gain) in [
        (RedApple, Stage::Small, 0),
        (RedApple, Stage::Mature, 10),
        (SlimeBerry, Stage::Mature, 14),
        (RedApple, Stage::Giant, 20),
        (SlimeBerry, Stage::Giant, 26),
    ] {
        for bat in [false, true] {
            let mut g = Orchard::new(LevelId::T3, 0);
            g.start_battle();
            let mut b = feed_body(kind, stage, bat);
            assert!(g.catch_in_cauldron(&mut b, old));
            assert_eq!(g.cauldron_fill, gain + if bat && gain > 0 { 5 } else { 0 });
            assert!(
                matches!(g.events.back(),Some(VfxEvent::CauldronFeed(_,s,_,bonus)) if *s==stage && *bonus==(bat && gain>0))
            );
        }
    }
    let mut g = Orchard::new(LevelId::T3, 0);
    g.start_battle();
    let mut b = feed_body(BowlingPumpkin, Stage::Giant, false);
    b.harvested = false;
    assert!(!g.catch_in_cauldron(&mut b, old));
    b.harvested = true;
    b.pos.x += 90.;
    assert!(!g.catch_in_cauldron(&mut b, old));
    for _ in 0..4 {
        for _ in 0..300 {
            g.step();
        }
        let mut b = feed_body(SlimeBerry, Stage::Giant, false);
        assert!(g.catch_in_cauldron(&mut b, old));
    }
    assert_eq!((g.cauldron_fill, g.phase), (100, Phase::Victory));
    assert!(matches!(g.events.back(), Some(VfxEvent::CauldronFull(_))));
    assert!(g.next_level() && g.conveyor() && !g.set_lulucy(true));
}

#[test]
fn bat_can_deliver_a_ripe_apple_from_the_uphill_hook() {
    let mut g = Orchard::new(LevelId::T3, 0);
    g.start_battle();
    g.slots[0] = Some(SlotItem::Fruit(Fruit {
        first_crop: false,
        kind: RedApple,
        age: RedApple.mature_ticks(),
    }));
    assert!(g.cut_fruit(0));
    // At this height the flat bat stroke crosses the rim on the way downhill.
    while g.bodies[0].pos.y < 72. {
        g.step();
    }
    assert!(g.trigger_home_run(g.bodies[0].pos));
    for _ in 0..45 {
        g.step();
    }
    assert_eq!(g.cauldron_fill, 15);
    assert!(g
        .events
        .iter()
        .any(|e| matches!(e, VfxEvent::CauldronFeed(_, Stage::Mature, 15, true))));
}

#[test]
fn conveyor_backpressure_invalid_drops_synthesis_and_retry() {
    let mut g = Orchard::with_progress(LevelId::T5, 7, true);
    assert!(!g.can_configure() && !g.equip_plant(0, RedApple) && g.set_lulucy(true));
    g.start_battle();
    for _ in 0..2000 {
        g.dispatch_card();
    }
    assert_eq!(g.cards.len(), 6);
    let count = g.dispatch_count;
    for _ in 0..500 {
        g.dispatch_card();
    }
    assert_eq!(g.dispatch_count, count);
    let apple = g.cards[0].id;
    assert!(!g.plant_card(apple, 3) && !g.plant_card(apple, 6));
    assert!(g.plant_card(apple, 0) && !g.plant_card(apple, 1));
    let pumpkin = g
        .cards
        .iter()
        .find(|c| c.kind == BowlingPumpkin)
        .unwrap()
        .id;
    assert_eq!(g.card_recipe(pumpkin, 0), Some(Pinata));
    assert!(g.plant_card(pumpkin, 0));
    let marble = g.cards.iter().find(|c| c.kind == Pinball).unwrap().id;
    assert!(!g.plant_card(marble, 0) && g.plant_card(marble, 1));
    assert!(!g.swap_plants(0, 1) && !g.remove_plant(0));
    let Some(SlotItem::Fruit(ref mut fruit)) = g.slots[1] else {
        panic!("Expected marble");
    };
    fruit.age = fruit.kind.growth_ticks();
    assert!(g.cut_fruit(1) && g.slots[1].is_none());
    g.phase = Phase::Defeat;
    assert!(g.retry(true));
    assert!(g.cards.len() == 3 && g.slots[0].is_none() && g.master() == Some(Master::Lulucy));
    let mut seen = Vec::new();
    for _ in 0..2500 {
        g.dispatch_card();
        if let Some(c) = g.cards.pop() {
            if !seen.contains(&c.kind) {
                seen.push(c.kind);
            }
        }
    }
    assert_eq!(seen.len(), FruitKind::COUNT);
}

#[test]
fn frog_telegraphs_and_clears_each_roller_in_live_physics() {
    for kind in [BowlingPumpkin, ArmoredPumpkin, Katamari] {
        let mut g = tests::isolated_sandbox();
        g.slots.fill(None);
        g.place_monster(JumpFrog, 330.);
        let mut b = Body::new(
            600,
            kind,
            Stage::Giant,
            Point::new(265., ground(265.) - 12.),
            Point::new(110., 0.),
        );
        b.rolling = true;
        g.bodies.push(b);
        let mut crouched = false;
        let mut crossed = false;
        for _ in 0..100 {
            g.step();
            let m = &g.monsters[0];
            crouched |= m.crouch > 0;
            crossed |= g.bodies.iter().any(|b| b.pos.x >= m.pos.x && m.lift > 18.);
        }
        assert!(crouched && crossed && g.monsters[0].hp == JumpFrog.hp());
        assert!(g.events.iter().any(|e| matches!(e, VfxEvent::FrogJump(_))));
    }
}

#[test]
fn shockwave_bait_and_bubble_counter_frog() {
    let mut g = tests::isolated_sandbox();
    g.slots.fill(None);
    g.place_monster(JumpFrog, 265.);
    g.monsters[0].crouch = 5;
    let mut quake = Body::new(
        80,
        Quake,
        Stage::Mature,
        Point::new(265., ground(265.) - 4.),
        Point::new(0., 200.),
    );
    g.move_body(&mut quake);
    assert!(g.monsters[0].dizzy > 0 && g.monsters[0].crouch == 0);
    g.monsters[0].lift = 40.;
    g.monsters[0].pos.y -= 40.;
    let mut bubble = Body::new(
        81,
        Bubble,
        Stage::Giant,
        g.monsters[0].pos,
        Point::default(),
    );
    g.move_body(&mut bubble);
    assert_eq!(bubble.passengers[0].kind, JumpFrog);
    g.place_monster(JumpFrog, 265.);
    g.baits.push(toys::Bait {
        pos: Point::new(265., ground(265.)),
        stage: Stage::Mature,
        radius: 70.,
        bites: 5,
    });
    for _ in 0..20 {
        g.move_monsters();
    }
    assert!(g.monsters[0].hungry && g.baits[0].bites == 4);
}

#[test]
fn bee_gnaws_ruins_then_dives_and_ignores_ground_slime() {
    let mut g = tests::isolated_sandbox();
    g.slots.fill(None);
    g.slots[5] = Some(RedApple.into());
    g.spawn(FruitBee);
    g.slime_pool(390., 140.);
    let mut gnawed = false;
    for _ in 0..3000 {
        g.step();
        gnawed |= g.monsters.iter().any(|m| m.gnawing == Some(5));
        if g.protagonist.hp < 5 {
            break;
        }
    }
    assert!(
        gnawed
            && g.events
                .iter()
                .any(|e| matches!(e, VfxEvent::FruitRuined(_, RedApple)))
    );
    assert_eq!(g.protagonist.hp, 4);
    g.slots.fill(None);
    g.spawn(FruitBee);
    for _ in 0..1550 {
        g.step();
    }
    assert_eq!(g.protagonist.hp, 3);
}

#[test]
fn chime_and_marbles_ground_bees_for_followup_hits() {
    let mut g = tests::isolated_sandbox();
    g.spawn(FruitBee);
    g.spawn(FruitBee);
    let center = g.slot_snapshot(3).fruit_center;
    g.monsters[0].pos = Point::new(center.x + 27., center.y);
    let hp = g.monsters[0].hp;
    assert!(g.click_cut(center));
    for _ in 0..20 {
        g.advance_sonic_waves();
    }
    assert!(!g.monsters[0].flying && g.monsters[0].dizzy > 0 && g.monsters[0].hp == hp);
    assert!(g.monsters[1].flying && !g.click_cut(center));
    for _ in 0..95 {
        g.move_monsters();
    }
    assert_eq!(g.monsters[0].lift, 0.);
    let pos = g.monsters[1].pos;
    let mut b = Body::new(91, Pinball, Stage::Mature, pos, Point::new(-50., 40.));
    g.move_body(&mut b);
    assert!(!g.monsters[1].flying && g.monsters[1].hp < hp);
    g.spawn(FruitBee);
    assert!(g.trigger_home_run(g.monsters[2].pos));
    assert!(!g.monsters[2].flying && g.monsters[2].hp < hp);
}
