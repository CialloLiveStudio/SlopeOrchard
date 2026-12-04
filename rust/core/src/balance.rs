use crate::{
    ground, CombatContribution, Fruit, FruitKind, LevelId, Monster, MonsterKind, Orchard, Phase,
    Point, SlotItem, Stage, CHIEF_X, DT, GRAVITY, MAX_CUT_VX, MELON_GRAVITY, SLOTS, SPAWN_X,
    SWIPE_DROP_SPEED, TRELLIS_Y,
};
use FruitKind::{BounceMelon, BowlingPumpkin, RedApple};
use MonsterKind::{GreenSlime, IronBoar, Shield, WildHellhound};

pub const SEED_COUNT: u64 = 128;
const TICK_LIMIT: u32 = 120 * 240;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy {
    Idle,
    StarterOnly,
    BaseOnly,
    RollOnly,
    Casual,
    Greedy,
    Skilled,
    Lulucy,
}

impl Strategy {
    fn reaction_ticks(self) -> u32 {
        if self == Self::Casual {
            102
        } else {
            66
        }
    }
    fn decision_period(self) -> u32 {
        if self == Self::Casual {
            60
        } else {
            40
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::StarterOnly => "Starter-Only",
            Self::RollOnly => "Roll-Only",
            Self::BaseOnly => "Base-Fruit-Only",
            Self::Casual => "Casual",
            Self::Greedy => "Greedy-Harvest",
            Self::Skilled => "Skilled",
            Self::Lulucy => "Skilled + Lulucy",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Config {
    pub level: LevelId,
    pub strategy: Strategy,
}

pub const CONFIGS: [Config; 33] = [
    Config {
        level: LevelId::T1,
        strategy: Strategy::Casual,
    },
    Config {
        level: LevelId::T1,
        strategy: Strategy::Skilled,
    },
    Config {
        level: LevelId::T2,
        strategy: Strategy::Idle,
    },
    Config {
        level: LevelId::T2,
        strategy: Strategy::StarterOnly,
    },
    Config {
        level: LevelId::T2,
        strategy: Strategy::Casual,
    },
    Config {
        level: LevelId::T2,
        strategy: Strategy::Skilled,
    },
    Config {
        level: LevelId::Heavy,
        strategy: Strategy::Idle,
    },
    Config {
        level: LevelId::Heavy,
        strategy: Strategy::StarterOnly,
    },
    Config {
        level: LevelId::Heavy,
        strategy: Strategy::Casual,
    },
    Config {
        level: LevelId::Heavy,
        strategy: Strategy::Skilled,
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
        level: LevelId::Bowling,
        strategy: Strategy::Idle,
    },
    Config {
        level: LevelId::Bowling,
        strategy: Strategy::Casual,
    },
    Config {
        level: LevelId::Bowling,
        strategy: Strategy::Skilled,
    },
    Config {
        level: LevelId::Playground,
        strategy: Strategy::Idle,
    },
    Config {
        level: LevelId::Playground,
        strategy: Strategy::Skilled,
    },
    Config {
        level: LevelId::Playground,
        strategy: Strategy::Lulucy,
    },
    Config {
        level: LevelId::Frogs,
        strategy: Strategy::RollOnly,
    },
    Config {
        level: LevelId::Frogs,
        strategy: Strategy::Skilled,
    },
    Config {
        level: LevelId::Frogs,
        strategy: Strategy::Lulucy,
    },
    Config {
        level: LevelId::Bees,
        strategy: Strategy::Idle,
    },
    Config {
        level: LevelId::Bees,
        strategy: Strategy::Skilled,
    },
    Config {
        level: LevelId::Bees,
        strategy: Strategy::Lulucy,
    },
    Config {
        level: LevelId::T4,
        strategy: Strategy::Idle,
    },
    Config {
        level: LevelId::T4,
        strategy: Strategy::StarterOnly,
    },
    Config {
        level: LevelId::T4,
        strategy: Strategy::BaseOnly,
    },
    Config {
        level: LevelId::T4,
        strategy: Strategy::Skilled,
    },
    Config {
        level: LevelId::T4,
        strategy: Strategy::Lulucy,
    },
    Config {
        level: LevelId::T4,
        strategy: Strategy::Greedy,
    },
    Config {
        level: LevelId::T5,
        strategy: Strategy::Idle,
    },
    Config {
        level: LevelId::T5,
        strategy: Strategy::Skilled,
    },
    Config {
        level: LevelId::T5,
        strategy: Strategy::Lulucy,
    },
];
#[derive(Debug, Clone, Copy)]
pub struct Outcome {
    pub seed: u64,
    pub elapsed: u32,
    pub feeds: u32,
    pub first_enemy_tick: Option<u32>,
    pub first_threat_tick: Option<u32>,
    pub plants_at_20: Option<usize>,
    pub gold: u32,
    pub replants: u32,
    pub grafts: u32,
    pub phase: Phase,
    pub hp: u8,
    pub first_damage_tick: Option<u32>,
    pub max_concurrent_monsters: usize,
    pub assists: crate::Assists,
    pub contributions: [CombatContribution; FruitKind::COUNT],
}

/// Guardrails use the unrounded percentages and mean printed in the report.
pub fn meets_target(level: LevelId, strategy: Strategy, rate: f32, hp: f32, gold: f32) -> bool {
    use LevelId::*;
    use Strategy::*;
    match (level, strategy) {
        (_, Idle | StarterOnly) => rate == 0.,
        (T1, Casual | Skilled) => rate >= 95.,
        (T2 | Heavy | Bowling, Casual) => rate >= 85.,
        (T3, Casual) => rate >= 85.,
        (T2 | Heavy | Bowling | T3, Skilled) => rate >= 95.,
        (T4, BaseOnly) => rate <= 25.,
        (T4, Skilled | Lulucy) => rate >= 85. && (2.4..=4.5).contains(&hp),
        (T4, Greedy) => rate >= 80. && gold >= 200.,
        (T5, Skilled | Lulucy) => rate >= 85. && (2.2..=4.6).contains(&hp),
        (Playground, Skilled | Lulucy) => rate >= 95.,
        (Frogs | Bees, Skilled | Lulucy) => rate >= 90.,
        (Frogs, RollOnly) => rate <= 35.,
        _ => true,
    }
}

#[derive(Clone, Copy)]
enum Gesture {
    Cut(usize, f32),
    Sell,
    Bat(Point),
    Chime,
}

pub struct Player {
    pending: std::collections::VecDeque<(u32, Gesture)>,
    strategy: Strategy,
    random: u64,
    withered: [bool; 6],
    replants: u32,
    grafts: u32,
    casual_delay: [Option<u32>; crate::SLOTS.len()],
}

impl Player {
    pub fn new(strategy: Strategy, seed: u64) -> Self {
        Self {
            strategy,
            pending: Default::default(),
            random: seed ^ 0x6cedf7,
            withered: [false; 6],
            replants: 0,
            grafts: 0,
            casual_delay: [None; crate::SLOTS.len()],
        }
    }
    pub fn inputs(&mut self, orchard: &mut Orchard) {
        let tick = orchard.elapsed;
        self.execute(orchard);
        if tick >= self.strategy.reaction_ticks()
            && (tick - self.strategy.reaction_ticks()) % self.strategy.decision_period() == 0
        {
            self.act(orchard);
        }
    }
    fn react(&mut self, orchard: &Orchard, gesture: Gesture) {
        self.pending
            .push_back((orchard.elapsed + self.strategy.reaction_ticks(), gesture));
    }

    fn execute(&mut self, orchard: &mut Orchard) {
        while self
            .pending
            .front()
            .is_some_and(|(due, _)| *due <= orchard.elapsed)
        {
            match self.pending.pop_front().unwrap().1 {
                Gesture::Cut(slot, vx) => {
                    if matches!(orchard.slots[slot], Some(SlotItem::Fruit(f)) if f.stage() != Stage::Small)
                    {
                        orchard.cut_fruit_angled(slot, vx);
                    }
                }
                Gesture::Sell => {
                    if matches!(orchard.slots[0], Some(SlotItem::Fruit(f)) if f.stage() != Stage::Small)
                    {
                        let hook = orchard.slot_snapshot(0).fruit_center;
                        orchard.slash_cut(Point::new(hook.x + 5., hook.y + 5.), hook, -MAX_CUT_VX);
                    }
                }
                Gesture::Bat(pos) => {
                    orchard.trigger_home_run(pos);
                }
                Gesture::Chime => {
                    orchard.click_cut(orchard.slot_snapshot(3).fruit_center);
                }
            }
        }
    }
    fn delay(&mut self) -> u32 {
        self.random = self
            .random
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1);
        ((self.random >> 32) % 109) as u32
    }

    fn act(&mut self, orchard: &mut Orchard) {
        use FruitKind::*;
        if self.strategy == Strategy::Idle {
            return;
        }
        if self.strategy == Strategy::RollOnly {
            for i in 0..SLOTS.len() {
                if orchard.slots[i].is_none() {
                    orchard.plant_seed_card(BowlingPumpkin, i);
                }
                if matches!(orchard.slots[i], Some(SlotItem::Fruit(f)) if f.kind == BowlingPumpkin && f.stage()!=Stage::Small)
                {
                    self.react(orchard, Gesture::Cut(i, 0.));
                }
            }
            return;
        }
        if orchard.garden_enabled() && self.strategy != Strategy::StarterOnly {
            if matches!(orchard.level.id, LevelId::Bees | LevelId::T4) {
                orchard.equip_chime(3);
                if matches!(orchard.slots[3], Some(SlotItem::Chime { cooldown: 0 }))
                    && orchard
                        .monsters
                        .iter()
                        .filter(|m| m.gnawing.is_some())
                        .count()
                        >= 2
                {
                    self.react(orchard, Gesture::Chime);
                }
            }
            let berry = if matches!(orchard.level.id, LevelId::T2 | LevelId::Heavy) {
                BounceMelon
            } else {
                SlimeBerry
            };
            let (center, downhill) = match (orchard.level.id, self.strategy) {
                (LevelId::T2, _) => (BounceMelon, BounceMelon),
                (LevelId::T3, Strategy::Skilled) => (BowlingPumpkin, SlimeBerry),
                _ => (berry, BowlingPumpkin),
            };
            for (slot, kind) in [
                (2, center),
                (4, downhill),
                (1, BounceMelon),
                (5, RedApple),
                (3, BounceMelon),
                (0, RedApple),
            ] {
                if orchard.slots[slot].is_none() && orchard.plant_seed_card(kind, slot) {
                    if self.withered[slot] {
                        self.replants += 1;
                        self.withered[slot] = false;
                    }
                    break;
                }
            }
            if self.strategy != Strategy::BaseOnly && orchard.inspiration >= 100. {
                for (slot, donor) in [
                    (3, BowlingPumpkin),
                    (4, BounceMelon),
                    (5, BounceMelon),
                    (1, BowlingPumpkin),
                    (2, BounceMelon),
                    (0, BowlingPumpkin),
                ] {
                    if orchard.graft_seed_card(donor, slot) {
                        self.grafts += 1;
                        break;
                    }
                }
            }
        }
        if orchard.conveyor() {
            if matches!(orchard.slots[3], Some(SlotItem::Chime { cooldown: 0 }))
                && orchard.monsters.iter().any(|m| m.flying)
            {
                self.react(orchard, Gesture::Chime);
            }
            if let Some(tool) = orchard.cards.iter().find(|c| c.shears).copied() {
                if let Some(i) = orchard
                    .slots
                    .iter()
                    .position(|s| matches!(s,Some(SlotItem::Fruit(f)) if f.stage()==Stage::Small))
                {
                    orchard.plant_card(tool.id, i);
                }
            }
            if let Some(card) = orchard.cards.iter().find(|c| !c.shears).copied() {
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
                    || ((orchard.cauldron_fill >= 90
                        || orchard.monsters.iter().any(|m| m.pos.x < SLOTS[2]))
                        && fruit.stage() == Stage::Mature)
                    || (self.strategy == Strategy::Casual
                        && fruit.stage() == Stage::Mature
                        && fruit.age >= fruit.mature_ticks() + 45)
                {
                    self.react(orchard, Gesture::Cut(2, 0.));
                }
            }
        }
        match self.strategy {
            Strategy::Casual => self.casual(orchard),
            Strategy::Greedy => {
                if matches!(orchard.slots[0],Some(SlotItem::Fruit(f)) if f.stage()!=Stage::Small) {
                    self.react(orchard, Gesture::Sell);
                    return;
                }
                self.skilled(orchard);
            }
            _ => self.skilled(orchard),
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
            if self
                .pending
                .iter()
                .any(|(_, g)| matches!(g, Gesture::Cut(i, _) if *i == slot))
            {
                continue;
            }
            let ready = fruit.age >= fruit.mature_ticks() + delay;
            let nearby_threat = orchard
                .monsters
                .iter()
                .any(|monster| (6. ..=28.).contains(&(monster.pos.x - SLOTS[slot])));
            let approaching = orchard.monsters.iter().any(|m| {
                let x = forecast_x(orchard, m, seconds(self.strategy.reaction_ticks()) + 0.65);
                (x - SLOTS[slot]).abs() < 11.
            });
            if approaching
                || (ready
                    && fruit.kind != RedApple
                    && (orchard.level.id != LevelId::Bowling || fruit.stage() == Stage::Giant))
                || (nearby_threat && fruit.stage() == Stage::Giant)
            {
                self.react(orchard, Gesture::Cut(slot, 0.));
                self.casual_delay[slot] = None;
                break;
            }
        }
        self.try_home_run(orchard, |monster| {
            monster.pos.x <= CHIEF_X + 0.30 * (SPAWN_X - CHIEF_X)
        });
    }

    fn try_home_run(&mut self, orchard: &mut Orchard, target: impl Fn(&Monster) -> bool) {
        if orchard.protagonist.home_run_cooldown > 0 {
            return;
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
        if let Some((_, pos)) = best {
            self.react(orchard, Gesture::Bat(pos));
        }
    }

    fn skilled(&mut self, orchard: &mut Orchard) {
        if let [last] = orchard.monsters.as_slice() {
            if matches!(last.kind, MonsterKind::JumpFrog | MonsterKind::FruitBee)
                && last.pos.x < 290.
            {
                self.react(orchard, Gesture::Bat(last.pos));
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
            if self
                .pending
                .iter()
                .any(|(_, g)| matches!(g, Gesture::Cut(i, _) if *i == slot))
                || fruit.stage() == Stage::Small
            {
                continue;
            }
            let origin = Point::new(SLOTS[slot], TRELLIS_Y);
            if slot == 0
                && !orchard.basket_enabled()
                && fruit.kind == RedApple
                && fruit.stage() == Stage::Giant
                && orchard.protagonist.hp <= 3
                && orchard.protagonist.digestion_cooldown == 0
            {
                self.react(orchard, Gesture::Cut(slot, -MAX_CUT_VX));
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
                self.react(orchard, Gesture::Cut(slot, best.1));
                break;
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
    let mut player = Player::new(config.strategy, seed);
    if config.strategy == Strategy::Lulucy {
        assert!(orchard.set_lulucy(true));
    }
    assert!(orchard.start_battle());
    let mut plants_at_20 = None;
    let mut feeds = 0;
    for _ in 0..TICK_LIMIT {
        match orchard.phase {
            Phase::Victory | Phase::Defeat => break,
            _ => {}
        }
        player.inputs(&mut orchard);
        assert!(!(orchard.master() == Some(crate::Master::Lulucy) && orchard.hound().is_some()));
        orchard.step();
        if orchard.elapsed == 20 * 120 {
            plants_at_20 = Some(
                orchard
                    .slots
                    .iter()
                    .filter(|s| matches!(s, Some(SlotItem::Fruit(_))))
                    .count(),
            );
        }
        for e in orchard.events.drain(..) {
            if matches!(e, crate::VfxEvent::CauldronFeed(_, _, 1.., _)) {
                feeds += 1;
            }
            if let crate::VfxEvent::VineWithered(pos) = e {
                if let Some(slot) = SLOTS.iter().position(|x| (x - pos.x).abs() < 20.) {
                    player.withered[slot] = true;
                }
            }
        }
    }
    Outcome {
        elapsed: orchard.elapsed,
        feeds,
        seed,
        first_enemy_tick: orchard.stats.first_enemy_tick,
        first_threat_tick: orchard.stats.first_threat_tick,
        plants_at_20,
        gold: orchard.result_gold_earned(),
        replants: player.replants,
        grafts: player.grafts,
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
    fn guardrails_compare_unrounded_results() {
        use LevelId::*;
        use Strategy::*;
        for (level, strategy, min) in [
            (T1, Casual, 95.),
            (T1, Skilled, 95.),
            (T2, Casual, 85.),
            (T2, Skilled, 95.),
            (T3, Casual, 85.),
            (T3, Skilled, 95.),
            (T4, Skilled, 85.),
            (T4, Lulucy, 85.),
            (T5, Skilled, 85.),
        ] {
            assert!(meets_target(level, strategy, min, 4., 0.));
            assert!(!meets_target(level, strategy, min - 0.001, 4., 0.));
        }
        assert!(!meets_target(T4, Skilled, 100., 5., 0.));
        assert!(meets_target(T4, BaseOnly, 25., 0., 0.));
        assert!(!meets_target(T4, BaseOnly, 25.001, 0., 0.));
        assert!(meets_target(T4, Greedy, 100., 3., 200.));
        assert!(!meets_target(T4, Greedy, 100., 3., 199.999));
        for level in [T2, T4] {
            for strategy in [Idle, StarterOnly] {
                assert!(meets_target(level, strategy, 0., 0., 0.));
                assert!(!meets_target(level, strategy, 0.001, 0., 0.));
            }
        }
    }
}
