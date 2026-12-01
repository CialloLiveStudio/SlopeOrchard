use crate::{
    ground, CombatContribution, Fruit, FruitKind, LevelId, Monster, MonsterKind, Orchard, Phase,
    Point, SlotItem, Stage, CHIEF_X, DT, GRAVITY, MAX_CUT_VX, MELON_GRAVITY, SLOTS, SPAWN_X,
    SWIPE_DROP_SPEED, TRELLIS_Y,
};
use FruitKind::{BounceMelon, BowlingPumpkin, RedApple};
use MonsterKind::{GreenSlime, IronBoar, Shield, WildHellhound};

pub const SEED_COUNT: u64 = 128;
const TICK_LIMIT: u32 = 120 * 240;
const ACTION_PERIOD: u32 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy {
    RollOnly,
    OrchardMagnet,
    AppleRain,
    BubbleArcade,
    Casual,
    Greedy,
    Skilled,
    CheeseAuditor(FruitKind),
}

impl Strategy {
    pub fn name(self) -> &'static str {
        match self {
            Self::RollOnly => "Roll-only + Hellhound",
            Self::Casual => "Casual",
            Self::Greedy => "Greedy",
            Self::OrchardMagnet => "Bait+Quake+Katamari",
            Self::AppleRain => "Pinata+Quake+Hellhound",
            Self::BubbleArcade => "Bubble+Pinball+Lulucy",
            Self::CheeseAuditor(FruitKind::SlimeBerry) => "All-Berry",
            Self::Skilled => "Skilled",
            Self::CheeseAuditor(RedApple) => "All-Apple",
            Self::CheeseAuditor(BounceMelon) => "All-Melon",
            Self::CheeseAuditor(BowlingPumpkin) => "All-Pumpkin",
            Self::CheeseAuditor(k) => k.name(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Config {
    pub level: LevelId,
    pub strategy: Strategy,
}

pub const CONFIGS: [Config; 17] = [
    Config {
        level: LevelId::T1,
        strategy: Strategy::Casual,
    },
    Config {
        level: LevelId::T1,
        strategy: Strategy::Greedy,
    },
    Config {
        level: LevelId::T1,
        strategy: Strategy::Skilled,
    },
    Config {
        level: LevelId::T2,
        strategy: Strategy::Casual,
    },
    Config {
        level: LevelId::T2,
        strategy: Strategy::Greedy,
    },
    Config {
        level: LevelId::T2,
        strategy: Strategy::Skilled,
    },
    Config {
        level: LevelId::T2,
        strategy: Strategy::CheeseAuditor(BowlingPumpkin),
    },
    Config {
        level: LevelId::T2,
        strategy: Strategy::CheeseAuditor(RedApple),
    },
    Config {
        level: LevelId::T2,
        strategy: Strategy::CheeseAuditor(BounceMelon),
    },
    Config {
        level: LevelId::T3,
        strategy: Strategy::Casual,
    },
    Config {
        level: LevelId::T3,
        strategy: Strategy::Skilled,
    },
    Config {
        level: LevelId::T4,
        strategy: Strategy::Skilled,
    },
    Config {
        level: LevelId::T4,
        strategy: Strategy::OrchardMagnet,
    },
    Config {
        level: LevelId::T4,
        strategy: Strategy::RollOnly,
    },
    Config {
        level: LevelId::T5,
        strategy: Strategy::Skilled,
    },
    Config {
        level: LevelId::T4,
        strategy: Strategy::AppleRain,
    },
    Config {
        level: LevelId::T4,
        strategy: Strategy::BubbleArcade,
    },
];

#[derive(Debug, Clone, Copy)]
pub struct Outcome {
    pub seed: u64,
    pub phase: Phase,
    pub hp: u8,
    pub first_damage_tick: Option<u32>,
    pub max_concurrent_monsters: usize,
    pub assists: crate::Assists,
    pub contributions: [CombatContribution; FruitKind::COUNT],
}

/// Guardrails use the unrounded percentages and mean printed in the report.
pub fn warnings(config: Config, win_rate: f32, hp: f32, shares: [(f32, f32); 4]) -> Vec<String> {
    let mut warnings = Vec::new();
    match (config.level, config.strategy) {
        (LevelId::T4, Strategy::AppleRain | Strategy::BubbleArcade) => {
            if win_rate < 90. || hp > 4.85 {
                warnings.push(format!(
                    "T4 hybrid target missed: {win_rate:.1}% at {hp:.2} HP"
                ));
            }
        }
        (LevelId::T3, Strategy::Casual) if win_rate < 90. => {
            warnings.push("T3 Casual below 90%".into())
        }
        (LevelId::T3, Strategy::Skilled) if win_rate < 100. => {
            warnings.push("T3 Skilled below 100%".into())
        }
        (LevelId::T1, Strategy::Casual) if win_rate < 92. => {
            warnings.push(format!("T1 Casual win rate {win_rate:.1}% is below 92%"));
        }
        (LevelId::T1, Strategy::Skilled) => {
            if win_rate < 100. {
                warnings.push(format!("T1 Skilled win rate {win_rate:.1}% is below 100%"));
            }
            if hp < 4. {
                warnings.push(format!("T1 Skilled avg remaining HP {hp:.2} is below 4.0"));
            }
        }
        (LevelId::T2, Strategy::Casual) if !(45. ..=70.).contains(&win_rate) => {
            warnings.push(format!(
                "T2 Casual win rate {win_rate:.1}% is outside 45% to 70%"
            ));
        }
        (LevelId::T2, Strategy::Skilled) if win_rate < 90. => {
            warnings.push(format!("T2 Skilled win rate {win_rate:.1}% is below 90%"));
        }
        (LevelId::T2, Strategy::CheeseAuditor(BowlingPumpkin)) if win_rate > 70. => {
            warnings.push(format!(
                "T2 All-Pumpkin win rate {win_rate:.1}% exceeds 70%"
            ));
        }
        (
            LevelId::T5,
            Strategy::Skilled
            | Strategy::OrchardMagnet
            | Strategy::AppleRain
            | Strategy::BubbleArcade,
        ) if win_rate < 90. => warnings.push(format!("T5 win rate {win_rate:.1}% is below 90%")),
        _ => {}
    }
    if config.level == LevelId::T2 {
        if !matches!(config.strategy, Strategy::CheeseAuditor(_)) {
            for (name, (damage, _)) in ["Apple", "Melon", "Pumpkin"].into_iter().zip(shares) {
                if damage > 70. {
                    warnings.push(format!(
                        "T2 mixed {name} damage share {damage:.1}% exceeds 70%"
                    ));
                }
            }
        }
    }
    warnings
}

struct Player {
    strategy: Strategy,
    random: u64,
    casual_delay: [Option<u32>; crate::SLOTS.len()],
}

impl Player {
    fn delay(&mut self) -> u32 {
        self.random = self
            .random
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1);
        72 + ((self.random >> 32) % 109) as u32
    }

    fn apply_loadout(&self, orchard: &mut Orchard) {
        use FruitKind::*;
        if self.strategy == Strategy::BubbleArcade {
            assert!(orchard.set_lulucy(true));
        }
        let recipes: &[(usize, FruitKind)] = match self.strategy {
            Strategy::OrchardMagnet => &[(2, Candy), (1, Quake), (4, Katamari)],
            Strategy::AppleRain => &[(1, Pinata), (4, Quake)],
            Strategy::BubbleArcade => &[(2, Bubble), (1, Pinball)],
            _ => &[],
        };
        for &(slot, recipe) in recipes {
            let (a, b) = recipe.parents().unwrap();
            assert!(orchard.equip_plant(slot, a));
            assert!(orchard.merge(crate::PlantSource::Seed(b), slot));
        }
        if self.strategy == Strategy::RollOnly {
            for slot in 0..SLOTS.len() {
                if matches!(orchard.slots[slot], Some(SlotItem::Fruit(_))) {
                    assert!(orchard.equip_plant(slot, BowlingPumpkin));
                }
            }
        }
        if let Strategy::CheeseAuditor(kind) = self.strategy {
            for slot in 0..SLOTS.len() {
                if orchard.slots[slot].is_some() {
                    assert!(orchard.equip_plant(slot, kind));
                }
            }
        }
    }

    fn act(&mut self, orchard: &mut Orchard) {
        if orchard.conveyor() {
            if let Some(card) = orchard.cards.first().copied() {
                if let Some(slot) = [4, 2, 5, 1, 0, 3]
                    .into_iter()
                    .find(|&i| orchard.slots[i].is_none())
                {
                    assert!(orchard.plant_card(card.id, slot));
                }
            }
        }
        if orchard.level.id == LevelId::T3 {
            if let Some(SlotItem::Fruit(fruit)) = orchard.slots[2] {
                if fruit.stage() == Stage::Giant
                    || (self.strategy == Strategy::Casual
                        && fruit.stage() == Stage::Mature
                        && fruit.age >= fruit.mature_ticks() + 45)
                {
                    orchard.cut_fruit(2);
                }
            }
        }
        match self.strategy {
            Strategy::RollOnly => {
                for (i, x) in SLOTS.into_iter().enumerate() {
                    if matches!(orchard.slots[i],Some(SlotItem::Fruit(f)) if f.stage()!=Stage::Small)
                        && orchard.monsters.iter().any(|m| m.pos.x > x + 45.)
                        && !orchard.monsters.iter().any(|m| (m.pos.x - x).abs() < 35.)
                    {
                        orchard.cut_fruit(i);
                    }
                }
            }
            Strategy::Casual => self.casual(orchard),
            Strategy::Greedy => self.greedy(orchard),
            Strategy::Skilled
            | Strategy::OrchardMagnet
            | Strategy::AppleRain
            | Strategy::BubbleArcade
            | Strategy::CheeseAuditor(_) => self.skilled(orchard),
        }
    }

    fn casual(&mut self, orchard: &mut Orchard) {
        for slot in 0..SLOTS.len() {
            let Some(SlotItem::Fruit(fruit)) = orchard.slots[slot] else {
                continue;
            };
            if fruit.stage() == Stage::Small {
                self.casual_delay[slot] = None;
                continue;
            }
            let delay = match self.casual_delay[slot] {
                Some(delay) => delay,
                None => {
                    let delay = self.delay();
                    self.casual_delay[slot] = Some(delay);
                    delay
                }
            };
            let ready = fruit.age >= fruit.mature_ticks() + delay;
            let nearby_threat = fruit.age >= fruit.mature_ticks() + delay / 5
                && orchard
                    .monsters
                    .iter()
                    .any(|monster| (6. ..=28.).contains(&(monster.pos.x - SLOTS[slot])));
            if (ready || nearby_threat) && orchard.cut_fruit(slot) {
                self.casual_delay[slot] = None;
            }
        }
        self.try_home_run(orchard, |monster| {
            monster.pos.x <= CHIEF_X + 0.30 * (SPAWN_X - CHIEF_X)
        });
    }

    fn greedy(&self, orchard: &mut Orchard) {
        self.try_home_run(orchard, |monster| monster.pos.x <= SLOTS[1]);
        for slot in 0..SLOTS.len() {
            let Some(SlotItem::Fruit(fruit)) = orchard.slots[slot] else {
                continue;
            };
            if fruit.stage() != Stage::Giant {
                continue;
            }
            if slot == 0
                && fruit.kind == RedApple
                && orchard.protagonist.hp <= 3
                && orchard.protagonist.digestion_cooldown == 0
            {
                orchard.cut_fruit_angled(slot, -MAX_CUT_VX);
            } else {
                if shot_value(
                    orchard,
                    fruit,
                    Point::new(SLOTS[slot], TRELLIS_Y),
                    Point::default(),
                ) >= 0.9
                {
                    orchard.cut_fruit(slot);
                }
            }
        }
    }

    fn try_home_run(&self, orchard: &mut Orchard, target: impl Fn(&Monster) -> bool) -> bool {
        if orchard.protagonist.home_run_cooldown > 0 {
            return false;
        }
        let bodies = orchard
            .bodies
            .iter()
            .filter(|body| !body.rolling && body.velocity.y >= 0.)
            .chain(orchard.barricades.iter().map(|barrier| barrier.body()))
            .filter(|body| body.stage != Stage::Small);
        let mut best: Option<(f32, Point)> = None;
        for body in bodies {
            let clearance = ground(body.pos.x) - body.pos.y - body.radius();
            let descent_dx =
                clearance.max(0.) * crate::HOME_RUN_SPEED / crate::HOME_RUN_APPROACH_SPEED;
            let score = orchard
                .monsters
                .iter()
                .filter(|monster| target(monster))
                .map(|monster| {
                    let gap = monster.pos.x - body.pos.x;
                    if gap < descent_dx - 18. || gap > 225. {
                        return 0.;
                    }
                    let weight = match (body.kind, monster.kind) {
                        (RedApple, IronBoar) if body.stage == Stage::Giant => 3.3,
                        (BowlingPumpkin, IronBoar | Shield) => 2.6,
                        (BounceMelon, IronBoar | Shield) => 2.4,
                        (_, Shield | IronBoar | WildHellhound) => 2.1,
                        _ => 1.,
                    };
                    weight * (1.2 - gap.max(0.) / 400.)
                })
                .sum::<f32>();
            if score > 0. && best.is_none_or(|(rating, _)| score > rating) {
                best = Some((score, body.pos));
            }
        }
        best.is_some_and(|(_, pos)| orchard.trigger_home_run(pos))
    }

    fn skilled(&self, orchard: &mut Orchard) {
        if let [last] = orchard.monsters.as_slice() {
            if matches!(last.kind, MonsterKind::JumpFrog | MonsterKind::FruitBee)
                && last.pos.x < 290.
            {
                orchard.trigger_home_run(last.pos);
            }
        }
        self.try_home_run(orchard, |monster| {
            matches!(monster.kind, IronBoar | Shield | WildHellhound) || monster.pos.x <= SLOTS[1]
        });
        if orchard.monsters.is_empty() {
            return;
        }
        for slot in 0..SLOTS.len() {
            let Some(SlotItem::Fruit(fruit)) = orchard.slots[slot] else {
                continue;
            };
            if fruit.stage() == Stage::Small {
                continue;
            }
            let origin = Point::new(SLOTS[slot], TRELLIS_Y);
            if slot == 0
                && fruit.kind == RedApple
                && fruit.stage() == Stage::Giant
                && orchard.protagonist.hp <= 3
                && orchard.protagonist.digestion_cooldown == 0
            {
                orchard.cut_fruit_angled(slot, -MAX_CUT_VX);
                continue;
            }
            let mut best = (0., 0.);
            for slash in [0., -MAX_CUT_VX, -15., 15., MAX_CUT_VX] {
                let velocity = Point::new(slash, if slash == 0. { 0. } else { SWIPE_DROP_SPEED });
                let score = shot_value(orchard, fruit, origin, velocity);
                if score > best.0 {
                    best = (score, slash);
                }
            }
            if best.0 >= 1. {
                orchard.cut_fruit_angled(slot, best.1);
            }
        }
    }
}

fn forecast_x(orchard: &Orchard, monster: &Monster, time: f32) -> f32 {
    let climb_time = if monster.kind == WildHellhound {
        let paused = orchard.hellhound.unwrap().wild_pause_ticks;
        let moving_time = (time - seconds(paused)).max(0.);
        moving_time * orchard.level().tame_fight.unwrap().climb_speed
    } else {
        time * monster.kind.speed()
    };
    let push = (monster.horizontal_speed() + monster.kind.speed()) * time.min(0.26);
    let x = monster.pos.x - climb_time + push;
    orchard.barricades.iter().fold(x, |x, barrier| {
        let edge = barrier.body().pos.x + barrier.body().radius() + monster.kind.radius();
        if monster.pos.x >= edge {
            x.max(edge)
        } else {
            x
        }
    })
}

fn shot_value(orchard: &Orchard, fruit: Fruit, origin: Point, velocity: Point) -> f32 {
    let gravity = match fruit.kind {
        FruitKind::Quake => 1360.,
        k if k.can_header() || k == FruitKind::Pinball => MELON_GRAVITY,
        _ => GRAVITY,
    };
    let radius = fruit.kind.radius() * fruit.stage().scale();
    let speed = velocity.y - velocity.x * crate::SLOPE;
    let time_to =
        |y: f32| ((speed * speed + 2. * gravity * (y - origin.y).max(0.)).sqrt() - speed) / gravity;
    let floor_time = time_to(ground(origin.x) - radius);
    let landing = origin.x + velocity.x * floor_time;
    let mut direct: f32 = 0.;
    let mut rolling = 0.;
    let mut crowded = 0.;
    for monster in &orchard.monsters {
        let time = time_to(monster.pos.y - radius);
        let x = forecast_x(orchard, monster, time);
        let fruit_x = origin.x + velocity.x * time;
        let distance = (fruit_x - x).abs();
        let radius_sum = radius + monster.kind.radius();
        let incoming = monster.pos.x > CHIEF_X + 12.;
        if !incoming {
            continue;
        }
        if (x - landing).abs() <= 45. {
            crowded += 1.;
        }
        if distance < radius_sum {
            let precision = 1. - 0.45 * distance / radius_sum;
            let value = match (fruit.kind, fruit.stage(), monster.kind) {
                (RedApple, Stage::Giant, IronBoar | WildHellhound) => 3.1,
                (RedApple, Stage::Mature, Shield) if monster.lid_hp > 0 && distance <= 8. => 1.15,
                (RedApple, _, Shield) => 2.1,
                (RedApple, Stage::Mature, GreenSlime) if monster.hp > 2 => 1.4,
                (BounceMelon, _, Shield) => 2.1,
                (BounceMelon, _, _) => 1.9,
                (BowlingPumpkin, _, GreenSlime) => 1.6,
                _ => 2.35,
            };
            direct = direct.max(precision * value);
        }
        if matches!(
            fruit.kind,
            BowlingPumpkin | FruitKind::Pinata | FruitKind::Katamari
        ) {
            let gap = forecast_x(orchard, monster, floor_time) - landing;
            if (-3. ..=98.).contains(&gap) {
                rolling += match monster.kind {
                    GreenSlime => 0.9,
                    Shield | IronBoar if fruit.stage() == Stage::Giant => 1.05,
                    _ => 0.65,
                };
            }
        }
    }
    if fruit.kind == BounceMelon && crowded > 0. {
        direct += 0.40 * crowded;
        if orchard.protagonist.home_run_cooldown == 0
            && orchard.monsters.iter().any(|monster| {
                matches!(monster.kind, IronBoar | Shield)
                    && (20. ..=130.).contains(&(monster.pos.x - origin.x))
            })
        {
            direct += 0.65;
        }
    }
    if fruit.kind == RedApple
        && orchard.barricades.iter().any(|barrier| {
            (barrier.body().pos.x - landing).abs() < 9.
                && orchard
                    .monsters
                    .iter()
                    .any(|monster| (22. ..=75.).contains(&(monster.pos.x - landing)))
        })
    {
        direct = direct.max(1.2);
    }
    if matches!(
        fruit.kind,
        FruitKind::Candy | FruitKind::Quake | FruitKind::Pinball
    ) {
        direct += 0.9 * crowded;
    }
    direct + rolling
}

pub fn run(config: Config, seed: u64) -> Outcome {
    let alchemy = matches!(config.level, LevelId::T4 | LevelId::T5);
    let mut orchard = Orchard::with_progress(config.level, seed, alchemy);
    let mut player = Player {
        strategy: config.strategy,
        random: seed ^ 0x6cedf7,
        casual_delay: [None; crate::SLOTS.len()],
    };
    player.apply_loadout(&mut orchard);
    assert!(orchard.start_battle());
    for tick in 0..TICK_LIMIT {
        match orchard.phase {
            Phase::Reinforcement => {
                let slot = orchard.slots.iter().position(Option::is_none).unwrap();
                let kind = match config.strategy {
                    Strategy::CheeseAuditor(kind) => kind,
                    _ => orchard.level().waves[orchard.wave]
                        .reinforcement
                        .expect("reinforcement seed"),
                };
                assert!(orchard.equip_plant(slot, kind));
            }
            Phase::Victory | Phase::Defeat => break,
            _ => {}
        }
        if tick % ACTION_PERIOD == 0 {
            player.act(&mut orchard);
        }
        assert!(!(orchard.master() == Some(crate::Master::Lulucy) && orchard.hound().is_some()));
        orchard.step();
        orchard.events.clear();
    }
    Outcome {
        seed,
        phase: orchard.phase,
        hp: orchard.protagonist.hp,
        first_damage_tick: orchard.stats.first_damage_tick,
        max_concurrent_monsters: orchard.stats.max_concurrent_monsters,
        contributions: orchard.stats.fruits,
        assists: orchard.stats.assists,
    }
}

pub fn seconds(tick: u32) -> f32 {
    tick as f32 * DT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comfort_guardrails_check_each_boundary_before_rounding() {
        let check = |level, strategy, wins, hp, shares| {
            warnings(Config { level, strategy }, wins, hp, shares).len()
        };
        let empty = [(0., 0.); 4];
        assert_eq!(check(LevelId::T1, Strategy::Casual, 92., 0., empty), 0);
        assert_eq!(check(LevelId::T1, Strategy::Casual, 91.99, 0., empty), 1);
        assert_eq!(check(LevelId::T1, Strategy::Skilled, 100., 4., empty), 0);
        assert_eq!(check(LevelId::T1, Strategy::Skilled, 99.99, 3.99, empty), 2);

        for (wins, count) in [(44.99, 1), (45., 0), (70., 0), (70.01, 1)] {
            assert_eq!(check(LevelId::T2, Strategy::Casual, wins, 0., empty), count);
        }
        assert_eq!(check(LevelId::T2, Strategy::Skilled, 90., 0., empty), 0);
        assert_eq!(check(LevelId::T2, Strategy::Skilled, 89.99, 0., empty), 1);

        let pumpkin = Strategy::CheeseAuditor(BowlingPumpkin);
        let mut shares = empty;
        shares[2].0 = 70.;
        assert_eq!(check(LevelId::T2, pumpkin, 70., 0., shares), 0);
        assert_eq!(check(LevelId::T2, pumpkin, 70.01, 0., shares), 1);
        assert_eq!(check(LevelId::T2, Strategy::Greedy, 100., 0., shares), 0);
        shares[2].0 = 70.01;

        assert_eq!(check(LevelId::T2, Strategy::Greedy, 100., 0., shares), 1);
        assert_eq!(check(LevelId::T2, pumpkin, 70., 0., shares), 0);
        assert_eq!(check(LevelId::T1, Strategy::Greedy, 100., 0., shares), 0);
    }
}
