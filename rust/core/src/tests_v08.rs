use super::*;
use MonsterKind::*;

#[test]
fn chapter_rosters_and_master_gates() {
    for (i, id) in LevelId::SPRING.into_iter().enumerate() {
        let mut game = Orchard::new(id, 0);
        assert_eq!(id.key(), format!("1-{}", i + 1));
        let waves = game
            .level
            .waves
            .iter()
            .flat_map(|w| w.spawns)
            .flat_map(|g| g.pattern)
            .collect::<Vec<_>>();
        assert_eq!(waves.contains(&&JumpFrog), matches!(i, 6 | 8 | 9));
        assert_eq!(waves.contains(&&FruitBee), matches!(i, 7 | 8 | 9));
        assert_eq!(waves.contains(&&BoarKing), i == 9);
        assert_eq!(game.set_lulucy(true), i >= 5);
        game.start_battle();
        assert_eq!(game.cards.len(), if matches!(i, 4 | 9) { 3 } else { 0 });
    }
}

#[test]
fn brewing_deflects_without_consuming_or_refilling() {
    let mut g = Orchard::new(LevelId::T3, 0);
    g.start_battle();
    let old = Point::new(CAULDRON.x, CAULDRON.y - 2.);
    let mut b = Body::new(
        1,
        FruitKind::SlimeBerry,
        Stage::Mature,
        Point::new(CAULDRON.x, CAULDRON.y + 1.),
        Point::new(0., 100.),
    );
    b.harvested = true;
    assert!(g.catch_in_cauldron(&mut b, old));
    assert!(!g.catch_in_cauldron(&mut b, old));
    assert!(b.velocity.y < 0.);
    assert_eq!((g.cauldron_fill, g.brew_ticks), (14, 300));
    for _ in 0..300 {
        g.step();
    }
    assert_eq!(g.brew_ticks, 0);
}

#[test]
fn kings_armor_breaks_and_giant_bubble_carries_the_same_monster() {
    use FruitKind::{Bubble, Katamari};
    let mut game = tests::isolated_sandbox();
    game.place_monster(BoarKing, 245.);
    let king = &game.monsters[0];
    let (id, pos) = (king.id, king.pos);
    assert_eq!(king.lid_hp, 2);
    assert!(king.hp > IronBoar.hp());
    let mut ball = Body::new(901, Katamari, Stage::Giant, pos, Point::new(50., 0.));
    ball.rolling = true;
    assert!(!game.move_body(&mut ball));
    assert_eq!(game.monsters[0].lid_hp, 0);
    let mut bubble = Body::new(902, Bubble, Stage::Giant, pos, Point::new(0., 60.));
    assert!(game.move_body(&mut bubble));
    assert_eq!(bubble.passengers[0].id, id);
}
