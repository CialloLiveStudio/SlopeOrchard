use std::collections::VecDeque;

use garden::Trick;
mod garden;
pub use garden::{SeedCard, BASKET, BASKET_RADIUS};
mod spring;
pub use spring::{ConveyorCard, Master, CAULDRON, SONIC_RADIUS};
mod crops;
mod toys;
pub use crops::FruitKind;
use crops::ImpactClass;
mod hellhound;
mod levels;
mod loadout;
pub use hellhound::{Hellhound, HellhoundState, WildAction};
pub use levels::{CompanionDef, LevelDef, LevelId, SpawnGroup, StageMode, TameFightDef, WaveDef};
pub use loadout::PlantSource;
pub mod balance;
pub mod journal;

pub const DT: f32 = 1.0 / 120.0;
pub const TRELLIS_Y: f32 = 62.0;
pub const SLOPE: f32 = 0.194;
pub const SLOTS: [f32; 6] = [122., 175., 228., 281., 334., 387.];
const GRAVITY: f32 = 610.0;
const SPAWN_X: f32 = 486.0;
const CHIEF_X: f32 = 62.0;
const DOORWAY_REACH_RIGHT: f32 = 115.;
const MAX_HP: u8 = 5;
pub const GREEN_CUT_RADIUS: f32 = 22.;
const VINE_LENGTH: f32 = 18.;
const MAX_SWAY: f32 = 18. * std::f32::consts::PI / 180.;
const CHIME_COOLDOWN: u32 = 120;
pub const HOME_RUN_COOLDOWN: u32 = 7 * 120;
const DIGESTION_COOLDOWN: u32 = 15 * 120;
const HOME_RUN_IFRAMES: u32 = 18;
const HOME_RUN_RADIUS: f32 = 48.;
const HOME_RUN_SPEED: f32 = 440.;
const HOME_RUN_APPROACH_SPEED: f32 = 310.;
const HOME_RUN_MELON_ROLL_OUT: f32 = 120.;
const HOME_RUN_MELON_IMPACT: f32 = 770.;
const MELON_GRAVITY: f32 = 685.;
const MELON_RESTITUTION: f32 = 0.78;
const MELON_MONSTER_RESTITUTION: f32 = 0.88;
const MELON_MIN_REBOUND: f32 = 115.;
const ROT_TICKS: u32 = 840;
const JUICE_TICKS: u32 = 720;
const JUICE_RADIUS: f32 = 28.0;
const ROLL_THRESHOLD: f32 = 45.0;
const SWIPE_DROP_SPEED: f32 = 90.0;
const MAX_CUT_VX: f32 = 29.24277; // 90 * tan(18 degrees)

pub fn ground(x: f32) -> f32 {
    155.0 + SLOPE * (x - 70.0)
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    fn distance_squared(self, other: Self) -> f32 {
        (self.x - other.x).powi(2) + (self.y - other.y).powi(2)
    }

    fn within_segment(self, a: Self, b: Self, radius: f32) -> bool {
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let length_squared = dx * dx + dy * dy;
        let t = if length_squared > 0.0 {
            (((self.x - a.x) * dx + (self.y - a.y) * dy) / length_squared).clamp(0., 1.)
        } else {
            0.0
        };
        (self.x - a.x - dx * t).powi(2) + (self.y - a.y - dy * t).powi(2) <= radius.powi(2)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Small,
    Mature,
    Giant,
}

impl Stage {
    pub fn scale(self) -> f32 {
        match self {
            Self::Small => 0.5,
            Self::Mature => 0.85,
            Self::Giant => 1.2,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Fruit {
    first_crop: bool,
    pub kind: FruitKind,
    pub age: u32,
}

impl Fruit {
    pub fn new(kind: FruitKind) -> Self {
        Self {
            kind,
            age: 0,
            first_crop: false,
        }
    }

    fn planted(kind: FruitKind) -> Self {
        Self {
            first_crop: true,
            ..Self::new(kind)
        }
    }

    pub fn growth_ticks(self) -> u32 {
        self.mature_ticks() + (self.kind.growth_ticks() - self.kind.mature_ticks())
    }
    pub fn mature_ticks(self) -> u32 {
        if self.first_crop {
            (self.kind.mature_ticks() / 2 + 60).clamp(180, 300)
        } else {
            self.kind.mature_ticks()
        }
    }

    pub fn stage(self) -> Stage {
        let growth = self.growth_ticks();
        if self.age >= growth {
            Stage::Giant
        } else if self.age >= self.mature_ticks() {
            Stage::Mature
        } else {
            Stage::Small
        }
    }

    pub fn hanging(self) -> bool {
        self.first_crop || self.age >= (self.mature_ticks() * 3).div_ceil(10)
    }

    pub fn growth(self) -> f32 {
        let mature = self.mature_ticks();
        if self.age < mature {
            let initial = if self.first_crop { 0.38 } else { 0. };
            initial + (0.5 - initial) * self.age as f32 / mature as f32
        } else {
            0.5 + 0.5 * (self.age - mature) as f32 / (self.growth_ticks() - mature) as f32
        }
        .min(1.)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum SlotItem {
    Fruit(Fruit),
    Chime { cooldown: u32 },
}

#[derive(Debug, Default, Clone, Copy)]
pub struct VineSway {
    /// Angle from vertical, positive toward the downhill side, in radians.
    pub sway_angle: f32,
    /// Angular velocity in radians per second.
    pub sway_angular_vel: f32,
}

impl VineSway {
    fn impulse(&mut self, impulse: f32) {
        self.sway_angular_vel = (self.sway_angular_vel + impulse).clamp(-2.4, 2.4);
    }

    fn advance(&mut self, breeze: f32) {
        self.sway_angular_vel +=
            (breeze - 17. * self.sway_angle - 3.4 * self.sway_angular_vel) * DT;
        let angle = self.sway_angle + self.sway_angular_vel * DT;
        self.sway_angle = angle.clamp(-MAX_SWAY, MAX_SWAY);
        if angle != self.sway_angle {
            self.sway_angular_vel = 0.;
        }
    }

    fn offset(self) -> Point {
        Point::new(
            VINE_LENGTH * self.sway_angle.sin(),
            VINE_LENGTH * (self.sway_angle.cos() - 1.),
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SlotSnapshot {
    pub vine_hp: f32,
    pub vine_max_hp: f32,
    pub is_being_gnawed: bool,
    pub hook: Point,
    pub fruit_center: Point,
    pub item: Option<SlotItem>,
    pub sway_angle: f32,
    pub sway_angular_vel: f32,
    pub cut_radius: Option<f32>,
}

#[derive(Debug, Clone, Copy)]
pub struct OrchardSnapshot {
    pub seed_cards: [SeedCard; 4],
    pub shears_enabled: bool,
    pub shears_cooldown: f32,
    pub inspiration: f32,
    pub cores: u8,
    pub hybrid_craft_enabled: bool,
    pub card_drag_active: bool,
    pub basket_enabled: bool,
    pub basket_pos: Point,
    pub stage_gold: u32,
    pub result_gold_earned: u32,
    pub level: LevelId,
    pub phase: Phase,
    pub wave: usize,
    pub unlocked_slots: usize,
    pub slots: [SlotSnapshot; SLOTS.len()],
    pub hellhound: Option<Hellhound>,
    pub companion_unlocked: bool,
}

impl From<FruitKind> for SlotItem {
    fn from(kind: FruitKind) -> Self {
        Self::Fruit(Fruit::new(kind))
    }
}

#[derive(Debug, Clone)]
pub struct Body {
    pub passengers: Vec<Monster>,
    pub rotation: f32,
    capture_bounces: u32,
    pub energy_ratio: f32,
    heavy_hits: u8,
    angled: bool,
    harvested: bool,
    premium: bool,
    contacts: Vec<u32>,
    basket_return: bool,
    pub id: u32,
    pub kind: FruitKind,
    pub stage: Stage,
    pub pos: Point,
    pub velocity: Point,
    pub bounces: u32,
    pub combo_bounces: u32,
    pub rolling: bool,
    pub home_run: bool,
    home_run_lane_distance: f32,
    hit: Vec<u32>,
    trellis_contacts: u8,
    trellis_grazes: u8,
}

impl Body {
    pub fn near_shatter(&self) -> bool {
        self.kind.can_header() && self.energy_ratio <= 0.15
    }

    pub fn radius(&self) -> f32 {
        self.kind.radius() * self.stage.scale()
            + if self.kind == FruitKind::Katamari {
                self.passengers.len() as f32 * 1.6
            } else {
                0.
            }
    }

    fn heavy_limit(&self) -> u8 {
        if self.kind == FruitKind::ArmoredPumpkin {
            5
        } else {
            3
        }
    }

    fn push(&self) -> f32 {
        if self.stage == Stage::Small {
            return 5.0;
        }
        let mass = match self.kind.impact_class() {
            ImpactClass::Apple => 1.0,
            ImpactClass::Berry => 0.55,
            ImpactClass::Melon => 0.42,
            ImpactClass::Pumpkin => 4.0,
        };
        mass * self.stage.scale() * 26.0 + if self.home_run { 180. } else { 0. }
    }

    fn damage(&self, kind: MonsterKind) -> u8 {
        let kind = if kind == MonsterKind::BoarKing {
            MonsterKind::IronBoar
        } else {
            kind
        };
        let base = match (self.kind.impact_class(), self.stage, kind) {
            (_, Stage::Small, _) => return 1,
            (ImpactClass::Berry, _, _) => 1,
            (ImpactClass::Pumpkin, Stage::Mature, MonsterKind::Shield | MonsterKind::IronBoar) => 1,
            (ImpactClass::Pumpkin, Stage::Mature, MonsterKind::GreenSlime) if self.rolling => 2,
            (ImpactClass::Pumpkin, Stage::Giant, MonsterKind::Shield | MonsterKind::IronBoar) => 2,
            (ImpactClass::Apple, Stage::Giant, MonsterKind::IronBoar) => 6,
            (ImpactClass::Apple, Stage::Giant, _) => 4,
            (ImpactClass::Apple, Stage::Mature, MonsterKind::IronBoar) => 4,
            (ImpactClass::Apple, Stage::Mature, _) => 2,
            (ImpactClass::Melon, Stage::Giant, MonsterKind::IronBoar) => 2,
            (ImpactClass::Melon, Stage::Giant, MonsterKind::GreenSlime) => 2,
            (ImpactClass::Melon, Stage::Giant, _) => 3,
            (ImpactClass::Melon, Stage::Mature, _) => 2,
            (ImpactClass::Pumpkin, Stage::Giant, _) => 7,
            (ImpactClass::Pumpkin, Stage::Mature, _) => 5,
        };
        base + if self.home_run { 2 } else { 0 }
    }

    fn roll_speed_cap(&self) -> f32 {
        match (self.home_run, self.stage) {
            (true, _) => HOME_RUN_SPEED,
            (false, Stage::Giant) => 170.,
            (false, _) => 95.,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonsterKind {
    GreenSlime,
    IronBoar,
    /// The ElasticShield enemy, with a springy cap and exposed sides.
    Shield,
    WildHellhound,
    JumpFrog,
    FruitBee,
    BoarKing,
}

impl MonsterKind {
    pub fn hp(self) -> u8 {
        match self {
            Self::GreenSlime => 3,
            Self::BoarKing => 30,
            Self::IronBoar => 9,
            Self::Shield => 6,
            Self::WildHellhound => 1,
            Self::JumpFrog => 4,
            Self::FruitBee => 3,
        }
    }

    pub fn radius(self) -> f32 {
        match self {
            Self::GreenSlime => 7.,
            Self::BoarKing => 14.5,
            Self::IronBoar => 10.,
            Self::Shield => 9.,
            Self::WildHellhound => 12.,
            Self::JumpFrog => 8.,
            Self::FruitBee => 7.,
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            Self::GreenSlime => 29. * 0.85,
            Self::BoarKing => 20. * 0.85,
            Self::IronBoar => 20. * 0.85,
            Self::Shield => 24. * 0.85,
            Self::WildHellhound => 48. * 0.85,
            Self::JumpFrog => 38. * 0.85,
            Self::FruitBee => 43. * 0.85,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Monster {
    pub crouch: u8,
    pub flying: bool,
    pub gnawing: Option<usize>,
    spoiled: u8,
    pub hungry: bool,
    pub dizzy: u32,
    lift: f32,
    vertical_speed: f32,
    pub id: u32,
    pub kind: MonsterKind,
    pub hp: u8,
    pub lid_hp: u8,
    pub fragile: bool,
    in_oil: bool,
    pub pos: Point,
    knockback: f32,
    stride: u32,
    bite_cooldown: u32,
    hit_companion: bool,
    last_zoom: u32,
}

impl Monster {
    fn hit_by_fruit(
        &mut self,
        body: &Body,
        base: u8,
        stats: &mut RunStats,
        events: &mut VecDeque<VfxEvent>,
    ) {
        self.knock_down(events);
        let damage = if std::mem::take(&mut self.fragile) {
            let burst = (base * 2).min(self.hp);
            stats.assists.detonations += 1;
            stats.assists.bonus_damage += u32::from(burst - base.min(self.hp));
            events.push_back(VfxEvent::FragileBurst(self.pos));
            burst
        } else {
            base.min(self.hp)
        };
        self.hp -= damage;
        stats.fruits[body.kind as usize].record(damage, self.hp == 0);
        events.push_back(VfxEvent::MonsterHit(
            self.pos,
            damage,
            body.stage == Stage::Giant,
        ));
        if self.hp == 0 {
            events.push_back(VfxEvent::MonsterDie(self.pos));
        }
    }

    pub fn horizontal_speed(&self) -> f32 {
        self.knockback - self.kind.speed()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Battle,
    Reinforcement,
    Victory,
    Defeat,
    Sandbox,
    Prep,
}

#[derive(Debug)]
pub enum VfxEvent {
    VineWithered(Point),
    VineSheared(Point),
    Basket(Point, Stage, u32),
    CauldronFeed(Point, Stage, u8, bool),
    CauldronFull(Point),
    FrogJump(Point),
    BeeDown(Point),
    FruitRuined(Point, FruitKind),
    CardArrived(FruitKind),
    ShearsArrived,
    HeavyHoof(Point),
    Synthesis(Point, FruitKind),
    StickyRoll(Point),
    StickyCatch(Point),
    BubbleSwallow(Point),
    CandyLand(Point),
    Quake(Point, f32),
    Pop(Point),
    AppleRain(Point),
    CandyBite(Point),
    FruitCut(Point, FruitKind, f32),
    FruitShatter(Point, FruitKind, Stage),
    MonsterHit(Point, u8, bool),
    MonsterDie(Point),
    MelonBounce(Point),
    TrellisKnock(Point),
    ChimeRing(Point),
    PumpkinBowl(Point),
    BarricadeBite(Point),
    PumpkinRot(Point),
    ChiefHit(Point),
    ChiefHeal(Point),
    ChiefBonk(Point),
    HomeRunDash {
        from: Point,
        target: Point,
    },
    ShieldRebound(Point),
    ShieldLidDent(Point, u8),
    ShieldLidBreak(Point),
    GreenCut(Point, FruitKind, f32),
    GreenSplat(Point, FruitKind),
    MelonCombo {
        pos: Point,
        kind: FruitKind,
        combo_bounces: u32,
        monster_hit: bool,
    },
    /// Position, accumulated tame progress, and maximum progress.
    TameProgress(Point, u8, u8),
    WildPant(Point),
    WildMunch(Point, Stage),
    WildDizzy(Point, Stage),
    WildSour(Point),
    Tamed(Point),
    HellhoundCharge(Point),
    HoundShove(Point),
    Zoomies(Point, Point),
    MelonHeader(Point),
    OilCast(Point),
    FragileBurst(Point),
    ShellCrack(Point),
    HellhoundDizzy(Point),
    HellhoundRevived(Point),
}

pub struct Protagonist {
    pub hp: u8,
    pub home_run_cooldown: u32,
    pub digestion_cooldown: u32,
    pub invulnerability_ticks: u32,
    pub hit_flash: u32,
}

impl Protagonist {
    pub fn position(&self) -> Point {
        let x = CHIEF_X - 6. * self.hit_flash as f32 / 24.;
        Point::new(x, ground(x) - 11.)
    }

    fn interact(&mut self, body: &Body, old: Point) -> Option<VfxEvent> {
        let y = ground(CHIEF_X) - 22. - body.radius();
        if body.rolling || body.home_run || body.velocity.y <= 0. || old.y > y || body.pos.y < y {
            return None;
        }
        let t = (y - old.y) / (body.pos.y - old.y);
        let x = old.x + (body.pos.x - old.x) * t;
        // The doorway reach catches a left swipe from slot zero, whose straight drop stays clear.
        if !(CHIEF_X - 10. ..=DOORWAY_REACH_RIGHT).contains(&x) {
            return None;
        }
        let contact = Point::new(x, y);
        if body.stage == Stage::Small {
            return Some(VfxEvent::ChiefBonk(contact));
        }
        if body.kind == FruitKind::RedApple
            && body.stage == Stage::Giant
            && self.hp < MAX_HP
            && self.digestion_cooldown == 0
        {
            self.hp += 1;
            self.digestion_cooldown = DIGESTION_COOLDOWN;
            return Some(VfxEvent::ChiefHeal(contact));
        }
        None
    }
}

pub struct Barricade {
    body: Body,
    pub hits_left: u8,
    pub age: u32,
}

impl Barricade {
    pub fn body(&self) -> &Body {
        &self.body
    }

    pub fn rotting(&self) -> bool {
        self.age >= ROT_TICKS - 240
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Puddle {
    Juice,
    Slime,
    Oil,
}

pub struct JuiceZone {
    pub kind: Puddle,
    pub left: f32,
    pub right: f32,
    pub ticks_left: u32,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct CombatContribution {
    pub damage: u32,
    pub kills: u32,
}

impl CombatContribution {
    fn record(&mut self, damage: u8, killed: bool) {
        self.damage += u32::from(damage);
        self.kills += u32::from(killed);
    }
}

#[derive(Debug, Default, Copy, Clone)]
pub struct Assists {
    pub shoves: u32,
    pub pumpkin_headers: u32,
    pub melon_headers: u32,
    pub zoomies: u32,
    pub detonations: u32,
    pub bonus_damage: u32,
}

#[derive(Debug, Default)]
pub struct RunStats {
    pub first_enemy_tick: Option<u32>,
    pub first_threat_tick: Option<u32>,
    /// Damage actually removed from enemy HP, excluding overkill and taming.
    pub fruits: [CombatContribution; FruitKind::COUNT],
    pub assists: Assists,
    pub first_damage_tick: Option<u32>,
    pub max_concurrent_monsters: usize,
}

pub struct Orchard {
    gold_settled: bool,
    pub inspiration: f32,
    pub stage_gold: u32,
    pub card_drag_active: bool,
    drag_fraction: u8,
    seed_cd: [u32; 4],
    shears_cd: u32,
    trick_cd: [u32; 5],
    vine_hp: [f32; 6],
    heal_delay: [u32; 6],
    pub phase: Phase,
    pub wave: usize,
    pub protagonist: Protagonist,
    pub unlocked_slots: usize,
    pub slots: [Option<SlotItem>; SLOTS.len()],
    pub reserve: Vec<SlotItem>,
    pub bodies: Vec<Body>,
    pub barricades: Vec<Barricade>,
    pub juice_zones: Vec<JuiceZone>,
    pub baits: Vec<toys::Bait>,
    pub monsters: Vec<Monster>,
    pub events: VecDeque<VfxEvent>,
    hellhound: Option<Hellhound>,
    pub companion_unlocked: bool,
    pub stats: RunStats,
    master: Option<Master>,
    alchemy: bool,
    sonic_waves: Vec<(Point, u8)>,
    pub cauldron_fill: u8,
    pub brew_ticks: u32,
    pub cards: Vec<ConveyorCard>,
    dispatch_tick: u32,
    dispatch_count: u32,
    level: &'static LevelDef,
    vines: [VineSway; SLOTS.len()],
    seed: u64,
    elapsed: u32,
    tick: u32,
    spawned: Vec<u32>,
    next_id: u32,
}

impl Default for Orchard {
    fn default() -> Self {
        Self::new(LevelId::T1, 0)
    }
}

impl Orchard {
    pub fn new(id: LevelId, seed: u64) -> Self {
        Self::with_progress(id, seed, false)
    }

    pub fn with_progress(id: LevelId, seed: u64, alchemy: bool) -> Self {
        let level = LevelDef::load(id);
        let sandbox = id == LevelId::Sandbox;
        let mut slots = [None; SLOTS.len()];
        for &(slot, kind) in level.initial_plants {
            slots[slot] = Some(SlotItem::Fruit(Fruit {
                first_crop: false,
                kind,
                age: if sandbox { kind.growth_ticks() } else { 0 },
            }));
        }
        if let Some(slot) = level.initial_chime_slot {
            slots[slot] = Some(SlotItem::Chime { cooldown: 0 });
        }
        let mut orchard = Self {
            phase: if sandbox { Phase::Sandbox } else { Phase::Prep },
            wave: 1,
            protagonist: Protagonist {
                hp: MAX_HP,
                home_run_cooldown: 0,
                digestion_cooldown: 0,
                invulnerability_ticks: 0,
                hit_flash: 0,
            },
            gold_settled: false,
            inspiration: 0.,
            stage_gold: 0,
            card_drag_active: false,
            drag_fraction: 0,
            seed_cd: if sandbox { [0; 4] } else { [0, 180, 360, 0] },
            shears_cd: 0,
            trick_cd: [0; 5],
            vine_hp: [100.; 6],
            heal_delay: [0; 6],
            unlocked_slots: SLOTS.len(),
            slots,
            reserve: Vec::new(),
            bodies: Vec::new(),
            barricades: Vec::new(),
            juice_zones: Vec::new(),
            baits: Vec::new(),
            monsters: Vec::new(),
            events: VecDeque::new(),
            level,
            hellhound: level
                .companion
                .filter(|_| level.companion_enabled)
                .map(|config| Hellhound::companion(config.stamina)),
            companion_unlocked: level.companion_enabled,
            stats: RunStats::default(),
            master: level.companion_enabled.then_some(Master::Hellhound),
            alchemy: alchemy || id.late() || id == LevelId::Bowling,
            sonic_waves: Vec::new(),
            cauldron_fill: 0,
            brew_ticks: 0,
            cards: Vec::new(),
            dispatch_tick: 0,
            dispatch_count: 0,
            vines: [VineSway::default(); SLOTS.len()],
            seed,
            elapsed: 0,
            tick: 0,
            spawned: vec![0; level.waves.first().map_or(1, |wave| wave.spawns.len())],
            next_id: 1,
        };
        if matches!(id, LevelId::Bees | LevelId::T4) {
            orchard.reserve.push(SlotItem::Chime { cooldown: 0 });
        }
        if sandbox {
            orchard.reserve.push(SlotItem::Fruit(Fruit {
                first_crop: false,
                kind: FruitKind::BounceMelon,
                age: FruitKind::BounceMelon.growth_ticks(),
            }));
            for &kind in level.sandbox_opening {
                orchard.spawn(kind);
            }
        }
        orchard
    }

    pub fn sandbox(&mut self) {
        *self = Self::with_progress(LevelId::Sandbox, self.seed, self.alchemy);
    }

    pub fn level(&self) -> &'static LevelDef {
        self.level
    }

    pub fn next_level(&mut self) -> bool {
        if self.phase != Phase::Victory {
            return false;
        }
        let Some(next) = self.level.next_level() else {
            return false;
        };
        *self = Self::with_progress(next, self.seed, self.alchemy);
        true
    }

    pub fn equip_chime(&mut self, slot: usize) -> bool {
        if matches!(self.level.id, LevelId::Bees | LevelId::T4)
            && self.phase == Phase::Battle
            && matches!(self.slots.get(slot), Some(None))
        {
            if let Some(i) = self
                .reserve
                .iter()
                .position(|s| matches!(s, SlotItem::Chime { .. }))
            {
                self.slots[slot] = Some(self.reserve.remove(i));
                return true;
            }
        }
        if slot >= SLOTS.len() || !self.can_configure() || self.level.initial_chime_slot.is_none() {
            return false;
        }
        if let Some(from) = self
            .slots
            .iter()
            .position(|item| matches!(item, Some(SlotItem::Chime { .. })))
        {
            self.slots.swap(from, slot);
            self.vine_hp.swap(from, slot);
            self.heal_delay.swap(from, slot);
        } else if let Some(index) = self
            .reserve
            .iter()
            .position(|item| matches!(item, SlotItem::Chime { .. }))
        {
            let chime = self.reserve.remove(index);
            if let Some(plant) = self.slots[slot].replace(chime) {
                self.reserve.push(plant);
            }
        } else {
            self.slots[slot] = Some(SlotItem::Chime { cooldown: 0 });
        }
        true
    }

    pub fn slot_snapshot(&self, slot: usize) -> SlotSnapshot {
        let sway = self.vines[slot];
        let hook = Point::new(SLOTS[slot], TRELLIS_Y - VINE_LENGTH);
        let offset = sway.offset();
        let item = self.slots[slot];
        SlotSnapshot {
            vine_hp: if matches!(item, Some(SlotItem::Fruit(_))) {
                self.vine_hp[slot]
            } else {
                0.
            },
            vine_max_hp: 100.,
            is_being_gnawed: matches!(item, Some(SlotItem::Fruit(_)))
                && self
                    .monsters
                    .iter()
                    .any(|m| m.hp > 0 && m.gnawing == Some(slot)),
            hook,
            fruit_center: Point::new(hook.x + offset.x, TRELLIS_Y + offset.y),
            item,
            sway_angle: sway.sway_angle,
            sway_angular_vel: sway.sway_angular_vel,
            cut_radius: match item {
                Some(SlotItem::Fruit(fruit)) if fruit.hanging() => {
                    Some(if fruit.stage() == Stage::Small {
                        GREEN_CUT_RADIUS
                    } else {
                        19.
                    })
                }
                _ => None,
            },
        }
    }

    pub fn snapshot(&self) -> OrchardSnapshot {
        OrchardSnapshot {
            seed_cards: self.seed_cards(),
            shears_enabled: self.garden_enabled(),
            shears_cooldown: self.shears_cooldown(),
            inspiration: self.inspiration,
            cores: (self.inspiration / 100.) as u8,
            hybrid_craft_enabled: self.hybrid_craft_enabled(),
            card_drag_active: self.card_drag_active,
            basket_enabled: self.basket_enabled(),
            basket_pos: BASKET,
            stage_gold: self.stage_gold,
            result_gold_earned: self.result_gold_earned(),
            level: self.level.id,
            phase: self.phase,
            wave: self.wave,
            unlocked_slots: self.unlocked_slots,
            slots: std::array::from_fn(|slot| self.slot_snapshot(slot)),
            hellhound: self.hellhound,
            companion_unlocked: self.companion_unlocked,
        }
    }

    fn active(&self) -> bool {
        matches!(self.phase, Phase::Battle | Phase::Sandbox)
    }

    pub fn swap_plants(&mut self, from: usize, to: usize) -> bool {
        if !self.can_configure()
            || (self.phase != Phase::Sandbox && (from >= SLOTS.len() || to >= SLOTS.len()))
            || from == to
        {
            return false;
        }
        let tray = SLOTS.len();
        match (from < tray, to < tray) {
            (true, true) if self.slots[from].is_some() => {
                self.slots.swap(from, to);
                self.vine_hp.swap(from, to);
                self.heal_delay.swap(from, to);
            }
            (true, false) if to - tray <= self.reserve.len() => {
                let Some(item) = self.slots[from].take() else {
                    return false;
                };
                if let Some(spare) = self.reserve.get_mut(to - tray) {
                    self.slots[from] = Some(std::mem::replace(spare, item));
                    self.vine_hp[from] = 100.;
                    self.heal_delay[from] = 0;
                } else {
                    self.reserve.push(item);
                }
            }
            (false, true) if from - tray < self.reserve.len() => {
                self.vine_hp[to] = 100.;
                self.heal_delay[to] = 0;
                let index = from - tray;
                if let Some(item) = self.slots[to].as_mut() {
                    std::mem::swap(&mut self.reserve[index], item);
                } else {
                    self.slots[to] = Some(self.reserve.remove(index));
                }
            }
            (false, false)
                if from - tray < self.reserve.len() && to - tray < self.reserve.len() =>
            {
                self.reserve.swap(from - tray, to - tray);
            }
            _ => return false,
        }
        true
    }

    fn advance_wave(&mut self) {
        self.phase = Phase::Battle;
        self.wave += 1;
        self.tick = 0;
        self.spawned = vec![0; self.level.waves[self.wave - 1].spawns.len()];
    }

    fn id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn cut_fruit(&mut self, slot: usize) -> bool {
        self.cut_fruit_angled(slot, 0.)
    }

    pub fn cut_fruit_angled(&mut self, slot: usize, vx: f32) -> bool {
        if !self.active() || !vx.is_finite() {
            return false;
        }
        self.harvest(
            slot,
            Point::new(
                vx.clamp(-MAX_CUT_VX, MAX_CUT_VX),
                if vx == 0. { 0. } else { SWIPE_DROP_SPEED },
            ),
            true,
        )
    }

    pub fn click_cut(&mut self, point: Point) -> bool {
        if self.active() && self.strike_chimes(point, point) {
            return true;
        }
        let slot = (0..SLOTS.len())
            .filter_map(|slot| {
                let view = self.slot_snapshot(slot);
                let distance = point.distance_squared(view.fruit_center);
                (distance <= view.cut_radius?.powi(2)).then_some((slot, distance))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        slot.is_some_and(|(slot, _)| self.cut_fruit(slot))
    }

    pub fn slash_cut(&mut self, from: Point, to: Point, vx: f32) -> usize {
        if !self.active() || !vx.is_finite() {
            return 0;
        }
        self.strike_chimes(from, to);
        let targets: [bool; SLOTS.len()] = std::array::from_fn(|slot| {
            let view = self.slot_snapshot(slot);
            view.cut_radius
                .is_some_and(|radius| view.fruit_center.within_segment(from, to, radius))
        });
        let vy = if self.basket_enabled() && vx < 0. && to.y < from.y {
            -SWIPE_DROP_SPEED
        } else if vx == 0. {
            0.
        } else {
            SWIPE_DROP_SPEED
        };
        let velocity = Point::new(vx.clamp(-MAX_CUT_VX, MAX_CUT_VX), vy);
        targets
            .into_iter()
            .enumerate()
            .filter(|&(slot, hit)| hit && self.harvest(slot, velocity, true))
            .count()
    }

    fn drop_fruit(&mut self, slot: usize, vx: f32) -> bool {
        self.harvest(
            slot,
            Point::new(vx, if vx == 0. { 0. } else { SWIPE_DROP_SPEED }),
            false,
        )
    }

    fn harvest(&mut self, slot: usize, velocity: Point, intentional: bool) -> bool {
        if slot >= SLOTS.len() {
            return false;
        }
        let Some(SlotItem::Fruit(fruit)) = self.slots[slot] else {
            return false;
        };
        if !fruit.hanging() {
            return false;
        }
        let pos = Point::new(SLOTS[slot], TRELLIS_Y);
        let vx = velocity.x;
        let mut body = Body::new(self.id(), fruit.kind, fruit.stage(), pos, velocity);
        body.harvested = intentional;
        if fruit.kind == FruitKind::TwinApple {
            body.kind = FruitKind::RedApple;
            let mut twin = body.clone();
            twin.id = self.id();
            twin.pos.x += 9.;
            twin.velocity.x += 10.;
            self.bodies.push(twin);
        }
        if fruit.kind == FruitKind::Pinball {
            let count = if body.stage == Stage::Giant { 5 } else { 3 };
            for i in 0..count {
                let mut marble = body.clone();
                marble.id = self.id();
                let fan = i as f32 * 2. / (count - 1) as f32 - 1.;
                marble.velocity = Point::new(vx + fan * 168., 135. + fan.abs() * 55.);
                self.bodies.push(marble);
            }
        } else {
            self.bodies.push(body);
        }
        self.slots[slot] = (!self.conveyor()).then_some(SlotItem::Fruit(Fruit::new(fruit.kind)));
        for neighbor in [slot.wrapping_sub(1), slot + 1] {
            if neighbor < SLOTS.len() {
                self.vines[neighbor].impulse(if neighbor < slot { -1.05 } else { 1.05 });
            }
        }
        self.events.push_back(if fruit.stage() == Stage::Small {
            VfxEvent::GreenCut(pos, fruit.kind, velocity.x)
        } else {
            VfxEvent::FruitCut(pos, fruit.kind, velocity.x)
        });
        true
    }

    pub fn trigger_home_run(&mut self, cursor: Point) -> bool {
        if !self.active() || self.protagonist.home_run_cooldown != 0 {
            return false;
        }
        if let Some(enemy) = self
            .monsters
            .iter_mut()
            .filter(|m| m.hp > 0 && matches!(m.kind, MonsterKind::FruitBee | MonsterKind::JumpFrog))
            .find(|m| m.pos.distance_squared(cursor) <= (m.kind.radius() + 3.).powi(2))
        {
            enemy.knock_down(&mut self.events);
            enemy.dizzy = 180;
            enemy.knockback += 125.;
            let damage = enemy.hp.min(2);
            enemy.hp -= damage;
            self.events.push_back(VfxEvent::HomeRunDash {
                from: self.protagonist.position(),
                target: enemy.pos,
            });
            self.events
                .push_back(VfxEvent::MonsterHit(enemy.pos, damage, false));
            if enemy.hp == 0 {
                self.events.push_back(VfxEvent::MonsterDie(enemy.pos));
                if self.hybrid_craft_enabled() {
                    self.charge(2.);
                }
            }

            self.trick(Trick::Bat);
            self.protagonist.home_run_cooldown = HOME_RUN_COOLDOWN;
            self.protagonist.invulnerability_ticks = HOME_RUN_IFRAMES;
            return true;
        }
        let airborne = self
            .bodies
            .iter()
            .enumerate()
            .filter(|(_, body)| {
                body.kind == FruitKind::Pinata || (!body.rolling && body.velocity.y >= 0.)
            })
            .map(|(index, body)| (false, index, body));
        let parked = self
            .barricades
            .iter()
            .enumerate()
            .map(|(index, barrier)| (true, index, &barrier.body));
        let target = airborne
            .chain(parked)
            .filter(|(_, _, body)| body.stage != Stage::Small)
            .map(|(parked, index, body)| (parked, index, body.pos.distance_squared(cursor)))
            .filter(|(_, _, distance)| *distance <= HOME_RUN_RADIUS.powi(2))
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((parked, index, _)) = target else {
            return false;
        };

        let basket_enabled = self.basket_enabled();
        let index = if parked {
            let mut body = self.barricades.remove(index).body;
            body.rolling = true;
            self.bodies.push(body);
            self.bodies.len() - 1
        } else {
            index
        };
        let body = &mut self.bodies[index];
        body.heavy_hits = 0;
        body.energy_ratio = 1.;
        body.home_run = true;
        body.velocity = Point::new(HOME_RUN_SPEED, HOME_RUN_SPEED * SLOPE);
        body.home_run_lane_distance = 0.;
        body.basket_return = false;
        if basket_enabled && body.pos.x > BASKET.x && cursor.x < body.pos.x - 5. {
            body.basket_return = true;
            let dx = BASKET.x - body.pos.x;
            let dy = BASKET.y - body.pos.y;
            let length = dx.hypot(dy).max(1.);
            body.velocity = Point::new(dx / length * HOME_RUN_SPEED, dy / length * HOME_RUN_SPEED);
            body.rolling = false;
        }
        body.hit.clear();
        self.protagonist.home_run_cooldown = HOME_RUN_COOLDOWN;
        self.protagonist.invulnerability_ticks = HOME_RUN_IFRAMES;
        self.events.push_back(VfxEvent::HomeRunDash {
            from: self.protagonist.position(),
            target: body.pos,
        });
        if body.kind == FruitKind::Pinata && !body.basket_return {
            let pinata = self.bodies.remove(index);
            self.apple_rain(&pinata);
        }
        true
    }

    fn ring(&mut self, slot: usize) {
        self.trick(Trick::Chime);
        self.slots[slot] = Some(SlotItem::Chime {
            cooldown: CHIME_COOLDOWN,
        });
        self.events
            .push_back(VfxEvent::ChimeRing(Point::new(SLOTS[slot], TRELLIS_Y)));
        let origin = Point::new(SLOTS[slot], TRELLIS_Y);
        self.sonic_waves.push((origin, 0));
        for (index, vine) in self.vines.iter_mut().enumerate() {
            let distance = index.abs_diff(slot);
            if distance > 0 {
                let direction = if index < slot { -1. } else { 1. };
                vine.impulse(direction * 2.2 / distance as f32);
            }
        }
        for neighbor in [slot.wrapping_sub(1), slot + 1] {
            if neighbor >= SLOTS.len() {
                continue;
            }
            if let Some(SlotItem::Fruit(fruit)) = &mut self.slots[neighbor] {
                if fruit.stage() == Stage::Giant {
                    self.drop_fruit(neighbor, 0.);
                } else {
                    fruit.age = fruit.growth_ticks();
                }
            }
        }
    }

    fn hit_trellis(&mut self, body: &mut Body, old: Point) {
        for (slot, x) in SLOTS.into_iter().enumerate() {
            let pos = Point::new(x, TRELLIS_Y);
            let mask = 1 << slot;
            if body.trellis_contacts & mask != 0 {
                continue;
            }
            match self.slots[slot] {
                Some(SlotItem::Chime { cooldown: 0 })
                    if pos.within_segment(old, body.pos, body.radius() + 5.) =>
                {
                    body.trellis_contacts |= mask;
                    self.ring(slot);
                }
                Some(SlotItem::Fruit(fruit))
                    if body.kind.melon_motion()
                        && body.stage != Stage::Small
                        && body.bounces > 0
                        && fruit.hanging()
                        && pos.within_segment(
                            old,
                            body.pos,
                            body.radius() + fruit.kind.radius() * fruit.stage().scale(),
                        ) =>
                {
                    body.trellis_contacts |= mask;
                    self.vines[slot].impulse(self.graze_impulse(slot, body));
                    self.drop_fruit(slot, 0.);
                    self.events.push_back(VfxEvent::TrellisKnock(pos));
                }
                Some(SlotItem::Fruit(_))
                    if body.kind.melon_motion()
                        && body.stage != Stage::Small
                        && body.bounces > 0
                        && body.trellis_grazes & mask == 0
                        && Point::new(pos.x, pos.y + 13.).within_segment(
                            old,
                            body.pos,
                            body.radius() + 6.,
                        ) =>
                {
                    body.trellis_grazes |= mask;
                    let impulse = self.graze_impulse(slot, body);
                    self.vines[slot].impulse(impulse);
                }
                _ => {}
            }
        }
    }

    fn graze_impulse(&self, slot: usize, body: &Body) -> f32 {
        if body.pos.x < SLOTS[slot] {
            1.45
        } else {
            -1.45
        }
    }

    fn rebound(&mut self, body: &mut Body) -> bool {
        let impact = if body.home_run {
            HOME_RUN_MELON_IMPACT
        } else {
            body.velocity.y
        };
        let speed = impact * MELON_RESTITUTION;
        if body.near_shatter() || speed < MELON_MIN_REBOUND {
            return self.shatter(body);
        }
        self.launch_melon_rebound(body, speed);
        self.melon_bounce_event(body, false);
        true
    }

    fn melon_bounce_event(&mut self, body: &Body, monster_hit: bool) {
        self.events.push_back(VfxEvent::MelonBounce(body.pos));
        self.events.push_back(VfxEvent::MelonCombo {
            pos: body.pos,
            kind: body.kind,
            combo_bounces: body.combo_bounces,
            monster_hit,
        });
    }

    fn launch_melon_rebound(&self, body: &mut Body, speed: f32) {
        body.basket_return = false;
        let speed = if body.kind == FruitKind::CrownMelon {
            (speed * 1.18).min(690.)
        } else {
            speed
        };
        body.energy_ratio = (speed / 400.).powi(2).clamp(0., 0.95);
        body.bounces += 1;
        body.combo_bounces += 1;
        body.home_run = false;
        body.velocity.y = -speed;
        body.velocity.x = if body.pos.x < 460. { 34. } else { -24. };
        if let Some(vx) = self.chime_velocity(body.pos, speed) {
            body.velocity.x = vx;
        }
        body.hit.clear();
        body.trellis_contacts = 0;
        body.trellis_grazes = 0;
    }

    fn chime_velocity(&self, pos: Point, speed: f32) -> Option<f32> {
        let rise = pos.y - TRELLIS_Y;
        let effective_speed = speed - MELON_GRAVITY * DT / 2.;
        let discriminant = effective_speed * effective_speed - 2. * MELON_GRAVITY * rise;
        if rise > 0. && discriminant >= 0. {
            let target = SLOTS
                .iter()
                .zip(self.slots)
                .filter(|(x, item)| {
                    matches!(item, Some(SlotItem::Chime { cooldown: 0 }))
                        && (**x - pos.x).abs() <= 60.
                })
                .map(|(x, _)| *x - pos.x)
                .min_by(|a, b| a.abs().total_cmp(&b.abs()));
            if let Some(dx) = target {
                let travel = 2. * rise / (effective_speed + discriminant.sqrt());
                return Some((dx / travel).clamp(-185., 185.));
            }
        }
        None
    }

    fn splash(&mut self, body: &Body) {
        let radius = match body.kind {
            FruitKind::MegaBerry => 52.,
            FruitKind::SlimeBerry => 26.,
            _ => return,
        };
        self.slime_pool(body.pos.x, radius);
    }

    fn shatter(&mut self, body: &Body) -> bool {
        if body.kind == FruitKind::Pinata {
            self.apple_rain(body);
        }
        self.splash(body);
        if matches!(body.kind, FruitKind::SlimeBerry | FruitKind::MegaBerry)
            && body.pos.y >= ground(body.pos.x) - body.radius() - 1.
        {
            for monster in &mut self.monsters {
                if monster.hp > 0
                    && monster.kind != MonsterKind::WildHellhound
                    && !body.hit.contains(&monster.id)
                    && (monster.pos.x - body.pos.x).abs() <= 22.
                {
                    monster.hit_by_fruit(body, 1, &mut self.stats, &mut self.events);
                }
            }
        }
        self.events.push_back(if body.stage == Stage::Small {
            VfxEvent::GreenSplat(body.pos, body.kind)
        } else {
            VfxEvent::FruitShatter(body.pos, body.kind, body.stage)
        });
        false
    }

    fn slippery(zones: &[JuiceZone], x: f32) -> bool {
        zones
            .iter()
            .any(|zone| (zone.left..=zone.right).contains(&x))
    }

    fn try_barricade_hit(&mut self, body: &mut Body, old: Point) -> Option<bool> {
        if body.rolling || body.home_run || body.velocity.y <= 0. {
            return None;
        }
        let index = self.barricades.iter().position(|barrier| {
            let top = barrier.body.pos.y - barrier.body.radius() - body.radius();
            old.y <= top
                && body.pos.y >= top
                && (barrier.body.pos.x - body.pos.x).abs()
                    <= barrier.body.radius() + body.radius() * 0.5
        })?;
        if body.stage == Stage::Small {
            return Some(self.shatter(body));
        }
        if body.kind.melon_motion() {
            body.pos.y = self.barricades[index].body.pos.y
                - self.barricades[index].body.radius()
                - body.radius();
            return Some(self.rebound(body));
        }
        let mut parked = self.barricades.remove(index).body;
        let speed = (body.velocity.y * 0.38 + body.velocity.x.max(0.) * 0.4)
            .clamp(80., parked.roll_speed_cap());
        parked.velocity = Point::new(speed, speed * SLOPE);
        parked.rolling = true;
        parked.heavy_hits = 0;
        parked.hit.clear();
        self.events.push_back(VfxEvent::PumpkinBowl(parked.pos));
        self.bodies.push(parked);
        Some(self.shatter(body))
    }

    fn shield_contact(body: &Body, old: Point, monster: &Monster) -> Option<Point> {
        if body.rolling
            || body.stage == Stage::Small
            || body.velocity.y <= 0.
            || monster.lid_hp == 0
        {
            return None;
        }
        let y = monster.pos.y - 8. - body.radius();
        if old.y > y || body.pos.y < y {
            return None;
        }
        let x = old.x + (body.pos.x - old.x) * ((y - old.y) / (body.pos.y - old.y));
        ((x - monster.pos.x).abs() <= 10.).then_some(Point::new(x, y))
    }

    fn move_body(&mut self, body: &mut Body) -> bool {
        if matches!(
            body.kind,
            FruitKind::Katamari
                | FruitKind::Bubble
                | FruitKind::Quake
                | FruitKind::Candy
                | FruitKind::Pinball
        ) {
            return self.move_toy(body);
        }
        if body.kind == FruitKind::Pinata && body.rolling && body.pos.x >= 455. {
            return self.shatter(body);
        }
        let old = body.pos;
        let radius = body.radius();
        if body.basket_return {
            body.pos.x += body.velocity.x * DT;
            body.pos.y += body.velocity.y * DT;
        } else if body.rolling {
            let traction = if Self::slippery(&self.juice_zones, old.x) {
                2.8
            } else {
                1.
            };
            body.velocity.x = (body.velocity.x
                + traction * self.level.rolling_friction * GRAVITY * SLOPE / (1. + SLOPE * SLOPE)
                    * DT)
                .min(body.roll_speed_cap());
            body.velocity.y = body.velocity.x * SLOPE;
            body.pos.x += body.velocity.x * DT;
            body.pos.y = ground(body.pos.x) - radius;
        } else if body.home_run {
            // Airborne targets converge on the slope, then keep a constant clearance.
            let dx = body.velocity.x * DT;
            let clearance = (ground(old.x) - radius - old.y).max(0.);
            let descent = (HOME_RUN_APPROACH_SPEED * DT).min(clearance);
            body.pos.x += dx;
            body.velocity.y = body.velocity.x * SLOPE + descent / DT;
            body.pos.y = ground(body.pos.x) - radius - (clearance - descent);
            if clearance <= descent {
                body.home_run_lane_distance += dx;
                if body.kind.impact_class() == ImpactClass::Pumpkin {
                    body.rolling = true;
                    self.events.push_back(VfxEvent::PumpkinBowl(body.pos));
                }
            }
        } else {
            body.velocity.y += if body.kind.melon_motion() {
                MELON_GRAVITY
            } else {
                GRAVITY
            } * DT;
            body.pos.x += body.velocity.x * DT;
            body.pos.y += body.velocity.y * DT;
        }
        if self.catch_basket(body, old) || self.catch_in_cauldron(body, old) {
            return false;
        }
        if body.pos.x > 503. || body.pos.x < -24. {
            return false;
        }
        if body.velocity.y < 0. && !body.home_run {
            self.hit_trellis(body, old);
            if !self.monsters.iter().any(|m| {
                matches!(m.kind, MonsterKind::FruitBee | MonsterKind::JumpFrog)
                    && m.pos
                        .within_segment(old, body.pos, radius + m.kind.radius())
            }) {
                return true;
            }
        }

        if self.feed_companion(body, old) {
            return false;
        }
        if let Some(event) = self.protagonist.interact(body, old) {
            if matches!(event, VfxEvent::ChiefBonk(_)) {
                self.events.push_back(event);
                return self.shatter(body);
            }
            self.events.push_back(event);
            return false;
        }
        if let Some(survives) = self.try_barricade_hit(body, old) {
            return survives;
        }

        for index in 0..self.monsters.len() {
            let monster = &mut self.monsters[index];
            if monster.hp == 0 || body.hit.contains(&monster.id) || monster.avoids_roll(body) {
                continue;
            }
            let lid_contact = Self::shield_contact(body, old, monster);
            let breaks_lid =
                body.home_run || (body.stage == Stage::Giant && !body.kind.melon_motion());
            if let Some(contact) = lid_contact.filter(|_| {
                !breaks_lid
                    && !monster.fragile
                    && !matches!(
                        body.kind.impact_class(),
                        ImpactClass::Pumpkin | ImpactClass::Berry
                    )
            }) {
                monster.lid_hp -= 1;
                self.events
                    .push_back(VfxEvent::ShieldLidDent(contact, monster.lid_hp));
                if monster.lid_hp == 0 {
                    self.events.push_back(VfxEvent::ShieldLidBreak(contact));
                }
                body.pos = contact;
                if body.near_shatter() {
                    return self.shatter(body);
                }
                if body.kind.melon_motion() {
                    let speed = body.velocity.y * 1.5;
                    self.launch_melon_rebound(body, speed);
                    self.melon_bounce_event(body, true);
                } else {
                    body.velocity.x *= 1.5;
                    body.velocity.y *= -1.5;
                    body.hit.clear();
                    body.trellis_contacts = 0;
                }
                self.events.push_back(VfxEvent::ShieldRebound(contact));
                return true;
            }
            let (center, hit_radius) = if monster.lid_hp > 0 {
                (Point::new(monster.pos.x, monster.pos.y + 4.), 7.)
            } else {
                (monster.pos, monster.kind.radius())
            };
            let mouth_hit = monster.kind == MonsterKind::WildHellhound
                && Point::new(center.x - 10., center.y + 4.).within_segment(
                    old,
                    body.pos,
                    radius + 8.,
                );
            if lid_contact.is_none()
                && !mouth_hit
                && !center.within_segment(old, body.pos, radius + hit_radius)
            {
                continue;
            }
            if monster.kind == MonsterKind::WildHellhound {
                self.tame_hit(index, body);
                return self.shatter(body);
            }
            let lid_broken = monster.lid_hp > 0 && breaks_lid;
            if lid_broken {
                monster.lid_hp = 0;
                self.events
                    .push_back(VfxEvent::ShieldLidBreak(lid_contact.unwrap_or(monster.pos)));
            }
            let (id, kind) = (monster.id, monster.kind);
            let combo_push = if body.kind.melon_motion() {
                1. + 0.10 * body.combo_bounces.min(6) as f32
            } else {
                1.
            };
            let resistance = match (kind, body.kind.impact_class(), body.stage) {
                (MonsterKind::Shield, ImpactClass::Pumpkin, Stage::Mature) => 2.8,
                (MonsterKind::BoarKing, _, _) => 4.2,
                (MonsterKind::IronBoar, _, _) => 2.1,
                _ => 1.,
            };
            let push = body.push() * combo_push / resistance;
            monster.knockback += if lid_broken { push.max(110.) } else { push };
            body.hit.push(id);
            monster.hit_by_fruit(body, body.damage(kind), &mut self.stats, &mut self.events);
            self.fruit_contact(body, id);
            if body.stage == Stage::Small || body.near_shatter() {
                return self.shatter(body);
            }
            if body.home_run && kind == MonsterKind::GreenSlime && body.kind == FruitKind::RedApple
            {
                body.velocity.x *= 0.98;
                body.velocity.y *= 0.98;
                continue;
            }
            match body.kind.impact_class() {
                ImpactClass::Berry | ImpactClass::Apple => return self.shatter(body),
                ImpactClass::Melon => {
                    let impact = if body.home_run {
                        HOME_RUN_MELON_IMPACT
                    } else {
                        body.velocity.y
                    };
                    self.launch_melon_rebound(body, impact * MELON_MONSTER_RESTITUTION);
                    body.velocity.x = -24.;
                    body.hit.push(id);
                    self.melon_bounce_event(body, true);
                    return true;
                }
                ImpactClass::Pumpkin => {
                    self.events.push_back(VfxEvent::PumpkinBowl(body.pos));
                    if matches!(
                        kind,
                        MonsterKind::BoarKing | MonsterKind::IronBoar | MonsterKind::Shield
                    ) {
                        body.heavy_hits += 1;
                        if body.stage == Stage::Mature || body.heavy_hits >= body.heavy_limit() {
                            body.rolling = true;
                            body.velocity = Point::default();
                            body.pos.y = ground(body.pos.x) - radius;
                            self.events.push_back(VfxEvent::ShellCrack(body.pos));
                            return true;
                        }
                    }
                    if body.rolling || body.home_run {
                        let retained_speed = match (body.stage, kind) {
                            (Stage::Giant, MonsterKind::GreenSlime) => 0.97,
                            (_, MonsterKind::GreenSlime) => 0.76,
                            (Stage::Giant, _) => 0.86,
                            (_, _) => 0.62,
                        };
                        body.velocity.x *= retained_speed;
                        body.velocity.y *= retained_speed;
                        if body.stage == Stage::Mature && body.velocity.x < ROLL_THRESHOLD {
                            break;
                        }
                    } else {
                        body.pos.y = ground(body.pos.x) - radius;
                        break;
                    }
                }
            }
        }

        if body.home_run {
            if body.kind.impact_class() == ImpactClass::Berry && body.home_run_lane_distance > 0. {
                return self.shatter(body);
            }
            if body.kind.melon_motion() && body.home_run_lane_distance >= HOME_RUN_MELON_ROLL_OUT {
                return self.rebound(body);
            }
        } else if !body.rolling && body.pos.y + radius >= ground(body.pos.x) {
            body.pos.y = ground(body.pos.x) - radius;
            if body.stage == Stage::Small {
                return self.shatter(body);
            }
            match body.kind.impact_class() {
                ImpactClass::Berry | ImpactClass::Apple => return self.shatter(body),
                ImpactClass::Melon => return self.rebound(body),
                ImpactClass::Pumpkin => {
                    body.rolling = true;
                    body.velocity.x = ((body.velocity.x + body.velocity.y * SLOPE)
                        / (1. + SLOPE * SLOPE))
                        .clamp(ROLL_THRESHOLD + 5., body.roll_speed_cap());
                    body.velocity.y = body.velocity.x * SLOPE;
                    self.events.push_back(VfxEvent::PumpkinBowl(body.pos));
                }
            }
        }
        true
    }

    fn spawn(&mut self, kind: MonsterKind) {
        self.stats.first_enemy_tick.get_or_insert(self.elapsed);
        if kind != MonsterKind::GreenSlime {
            self.stats.first_threat_tick.get_or_insert(self.elapsed);
        }
        let x = SPAWN_X;
        let id = self.id();
        let pos = Point::new(
            x,
            if kind == MonsterKind::FruitBee {
                TRELLIS_Y + 4.
            } else {
                ground(x) - kind.radius()
            },
        );
        if kind == MonsterKind::WildHellhound {
            self.hellhound = self.level.tame_fight.map(|_| Hellhound::wild(pos));
        }
        self.monsters.push(Monster {
            crouch: 0,
            flying: kind == MonsterKind::FruitBee,
            gnawing: None,
            spoiled: 0,
            hungry: false,
            dizzy: 0,
            lift: 0.,
            vertical_speed: 0.,
            id,
            kind,
            hp: kind.hp(),
            lid_hp: match kind {
                MonsterKind::Shield => 3,
                MonsterKind::BoarKing => 2,
                _ => 0,
            },
            pos,
            knockback: 0.,
            stride: 0,
            bite_cooldown: 0,
            hit_companion: false,
            last_zoom: 0,
            fragile: false,
            in_oil: false,
        });
        self.stats.max_concurrent_monsters =
            self.stats.max_concurrent_monsters.max(self.monsters.len());
    }

    fn spawn_due(&mut self, groups: &[SpawnGroup]) {
        for (index, group) in groups.iter().enumerate() {
            let ordinal = self.spawned[index];
            if ordinal >= group.count {
                continue;
            }
            // Independent, stable jitter keeps the same level seed across every strategy.
            let mut key = self
                .seed
                .wrapping_add((self.wave as u64) << 40)
                .wrapping_add((index as u64) << 32)
                .wrapping_add(u64::from(ordinal))
                .wrapping_add(0x9e3779b97f4a7c15);
            key = (key ^ (key >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            key = (key ^ (key >> 27)).wrapping_mul(0x94d049bb133111eb);
            let jitter = (key ^ (key >> 31)) % (u64::from(group.jitter) + 1);
            let due = u64::from(group.first_tick)
                + u64::from(ordinal) * u64::from(group.interval)
                + jitter;
            if u64::from(self.tick) >= due {
                let kind = group.pattern[ordinal as usize % group.pattern.len()];
                self.spawn(kind);
                self.spawned[index] += 1;
            }
        }
    }

    fn end_wave(&mut self) {
        if self.wave >= self.level.waves.len() {
            self.phase = Phase::Victory;
            return;
        };
        self.bodies.clear();
        self.barricades.clear();
        self.juice_zones.clear();
        self.baits.clear();
        self.advance_wave();
    }

    fn update_barricades(&mut self) {
        self.juice_zones.retain_mut(|zone| {
            zone.ticks_left -= 1;
            zone.ticks_left > 0
        });
        self.barricades.retain_mut(|barrier| {
            barrier.age += 1;
            if barrier.age <= ROT_TICKS {
                return true;
            }
            let pos = barrier.body.pos;
            self.juice_zones.push(JuiceZone {
                kind: Puddle::Juice,
                left: pos.x - JUICE_RADIUS,
                right: pos.x + JUICE_RADIUS,
                ticks_left: JUICE_TICKS,
            });
            self.events.push_back(VfxEvent::PumpkinRot(pos));
            false
        });
    }

    fn move_monsters(&mut self) {
        for monster in &mut self.monsters {
            monster.stride += 1;
            monster.bite_cooldown = monster.bite_cooldown.saturating_sub(1);
            if monster.flying {
                monster.fly(&mut self.slots, &mut self.events);
                continue;
            }
            let old_x = monster.pos.x;
            let mut slowed = false;
            let mut oil = false;
            let mut slippery = false;
            for zone in self
                .juice_zones
                .iter()
                .filter(|z| monster.lift < 4. && (z.left..=z.right).contains(&old_x))
            {
                match zone.kind {
                    Puddle::Juice => slippery = true,
                    Puddle::Slime => slowed = true,
                    Puddle::Oil => {
                        oil = true;
                        slowed = true;
                    }
                }
            }
            if oil && !monster.in_oil {
                monster.fragile = true;
            }
            monster.in_oil = oil;
            monster.hungry = false;
            if monster.lift > 0. || monster.vertical_speed > 0. || monster.dizzy > 0 {
                monster.dizzy = monster.dizzy.saturating_sub(1);
                monster.vertical_speed -= GRAVITY * DT;
                monster.lift = (monster.lift + monster.vertical_speed * DT).max(0.);
                if monster.lift == 0. {
                    monster.vertical_speed = 0.;
                }
                monster.pos.x = (old_x + monster.knockback * DT).min(SPAWN_X);
                monster.knockback *= 0.985;
                monster.pos.y = ground(monster.pos.x) - monster.kind.radius() - monster.lift;
                continue;
            }
            if toys::approach_bait(monster, &mut self.baits, &mut self.events) {
                continue;
            }
            if monster.kind == MonsterKind::JumpFrog
                && monster.dodge_roll(&self.bodies, &mut self.events)
            {
                continue;
            }
            let slide = if slippery { 1.65 } else { 1. };
            let speed = if monster.kind == MonsterKind::WildHellhound {
                let dog = self.hellhound.as_mut().unwrap();
                dog.advance_wild(self.level.tame_fight.unwrap(), &mut self.events)
            } else {
                monster.kind.speed()
            };
            let mut x = (old_x
                + (monster.knockback * slide - speed * if slowed { 0.35 } else { 1. }) * DT)
                .min(SPAWN_X + 10.);
            monster.knockback *= if slippery {
                0.993
            } else {
                self.level.knockback_retention
            };
            let mut blocked = false;
            if x < old_x {
                let contact = self
                    .barricades
                    .iter_mut()
                    .filter_map(|barrier| {
                        let edge =
                            barrier.body.pos.x + barrier.body.radius() + monster.kind.radius();
                        (barrier.hits_left > 0 && old_x >= barrier.body.pos.x && x <= edge)
                            .then_some((edge, barrier))
                    })
                    .max_by(|(a, _), (b, _)| a.total_cmp(b));
                if let Some((edge, barrier)) = contact {
                    x = edge;
                    blocked = true;
                    if monster.bite_cooldown == 0 {
                        monster.bite_cooldown = 84;
                        barrier.hits_left -= 1;
                        self.events
                            .push_back(VfxEvent::BarricadeBite(barrier.body.pos));
                        if barrier.hits_left == 0 {
                            self.events.push_back(VfxEvent::FruitShatter(
                                barrier.body.pos,
                                barrier.body.kind,
                                barrier.body.stage,
                            ));
                        }
                    }
                }
            }
            let arc = (monster.stride % 78) as f32 / 78.;
            let lift = if monster.kind == MonsterKind::GreenSlime && !blocked {
                22. * arc * (1. - arc)
            } else {
                0.
            };
            monster.pos = Point::new(x, ground(x) - monster.kind.radius() - lift);
            if monster.kind == MonsterKind::WildHellhound {
                if let Some(dog) = &mut self.hellhound {
                    dog.pos = monster.pos;
                }
            }
        }
        self.barricades.retain(|barrier| barrier.hits_left > 0);
        self.baits.retain(|bait| bait.bites > 0);
    }

    pub fn step(&mut self) {
        if !self.active() {
            return;
        }
        self.drag_fraction += if self.card_drag_active { 7 } else { 20 };
        if self.drag_fraction < 20 {
            return;
        }
        self.drag_fraction -= 20;
        self.tick_garden();
        let events_start = self.events.len();
        self.battle_tick();
        if self.hybrid_craft_enabled() {
            let mut kills = 0;
            let mut oil = false;
            let mut zoom = false;
            for event in self.events.range(events_start..) {
                match event {
                    VfxEvent::MonsterDie(_) => kills += 1,
                    VfxEvent::FragileBurst(_) => oil = true,
                    VfxEvent::Zoomies(..) => zoom = true,
                    _ => {}
                }
            }
            self.charge(2. * kills as f32);
            if oil {
                self.trick(Trick::Oil);
            }
            if zoom {
                self.trick(Trick::Zoom);
            }
        }
        if !self.active() {
            self.card_drag_active = false;
        }
    }

    fn wave_starts(&self) -> Option<[u32; 2]> {
        match self.level.id {
            LevelId::Sandbox | LevelId::T5 => None,
            LevelId::T1 => Some([15 * 120, 38 * 120 + 90]),
            _ => Some([levels::PROBE_START, levels::FINALE_START]),
        }
    }

    pub fn huge_wave_banner_ticks(&self) -> u32 {
        if self.phase == Phase::Battle && self.level.id == LevelId::T4 && self.wave == 1 {
            let until = levels::PROBE_START + 1 - self.elapsed;
            return if until <= levels::WARNING_TICKS {
                until
            } else {
                0
            };
        }
        if self.phase == Phase::Battle
            && ((self.wave == 3 && self.level.id != LevelId::T1)
                || (self.wave == 2 && self.level.id == LevelId::T5))
        {
            levels::WARNING_TICKS.saturating_sub(self.tick.saturating_sub(1))
        } else {
            0
        }
    }

    fn battle_tick(&mut self) {
        if self
            .wave_starts()
            .is_some_and(|starts| starts.get(self.wave - 1) == Some(&self.elapsed))
        {
            self.advance_wave();
        }
        let sandbox = self.phase == Phase::Sandbox;
        let level = self.level;
        let groups = if sandbox {
            level.sandbox_reinforcements.as_slice()
        } else {
            level.waves[self.wave - 1].spawns
        };
        self.brew_ticks = self.brew_ticks.saturating_sub(1);
        self.dispatch_card();
        self.spawn_due(groups);
        self.tick += 1;
        self.elapsed += 1;
        self.protagonist.home_run_cooldown = self.protagonist.home_run_cooldown.saturating_sub(1);
        self.protagonist.digestion_cooldown = self.protagonist.digestion_cooldown.saturating_sub(1);
        self.protagonist.hit_flash = self.protagonist.hit_flash.saturating_sub(1);

        for slot in 0..SLOTS.len() {
            let t = self.elapsed as f32 * DT;
            let phase = (self.seed % 101) as f32 * 0.16 + slot as f32 * 1.2;
            let breeze =
                self.level.wind_base * ((2.3 * t + phase).sin() + 0.4 * (3.7 * t + phase).sin());
            self.vines[slot].advance(breeze);
            match &mut self.slots[slot] {
                Some(SlotItem::Fruit(fruit)) => {
                    let stage = fruit.stage();
                    fruit.age += 1;
                    if fruit.stage() != stage {
                        self.vines[slot].impulse(0.8);
                    }
                    if fruit.age > fruit.growth_ticks() + 420 {
                        self.drop_fruit(slot, 0.);
                    }
                }
                Some(SlotItem::Chime { cooldown }) => *cooldown = cooldown.saturating_sub(1),
                None => {}
            }
        }
        for item in &mut self.reserve {
            if let SlotItem::Chime { cooldown } = item {
                *cooldown = cooldown.saturating_sub(1);
            }
        }

        self.update_barricades();
        if self.master == Some(Master::Lulucy) && self.elapsed % 300 == 0 {
            for zone in &mut self.juice_zones {
                if zone.kind != Puddle::Oil {
                    zone.kind = Puddle::Oil;
                    let x = (zone.left + zone.right) * 0.5;
                    self.events
                        .push_back(VfxEvent::OilCast(Point::new(x, ground(x))));
                }
            }
        }
        self.advance_sonic_waves();
        self.move_monsters();
        if self.elapsed % 96 == 0 {
            if let Some(king) = self
                .monsters
                .iter()
                .find(|m| m.kind == MonsterKind::BoarKing && m.dizzy == 0)
            {
                self.events.push_back(VfxEvent::HeavyHoof(king.pos));
            }
        }
        self.update_vine_health();
        self.update_companion();
        let mut bodies = std::mem::take(&mut self.bodies).into_iter();
        while let Some(mut body) = bodies.next() {
            if self.move_body(&mut body) {
                if body.rolling
                    && body.velocity.x < ROLL_THRESHOLD
                    && (body.stage == Stage::Mature || body.heavy_hits >= body.heavy_limit())
                {
                    body.rolling = false;
                    body.home_run = false;
                    body.velocity = Point::default();
                    if body.kind == FruitKind::Pinata {
                        self.shatter(&body);
                        continue;
                    }
                    let hits_left = if body.kind == FruitKind::ArmoredPumpkin {
                        4
                    } else {
                        2
                    };
                    self.barricades.push(Barricade {
                        body,
                        age: 0,
                        hits_left,
                    });
                } else {
                    self.bodies.push(body);
                }
            }
            if self.phase == Phase::Victory {
                self.bodies.extend(bodies);
                self.monsters
                    .retain(|monster| monster.kind != MonsterKind::WildHellhound);
                return;
            }
        }

        self.monsters.retain_mut(|monster| {
            if monster.hp == 0 {
                return false;
            }
            if monster.pos.x <= CHIEF_X {
                if self.protagonist.invulnerability_ticks > 0 {
                    monster.pos.x = CHIEF_X;
                    return true;
                }
                self.protagonist.hp = self.protagonist.hp.saturating_sub(1);
                self.stats.first_damage_tick.get_or_insert(self.elapsed);
                self.protagonist.hit_flash = 24;
                self.events
                    .push_back(VfxEvent::ChiefHit(self.protagonist.position()));
                if monster.kind == MonsterKind::WildHellhound {
                    let x = level.tame_fight.unwrap().retreat_x;
                    monster.pos = Point::new(x, ground(x) - monster.kind.radius());
                    monster.knockback = 0.;
                    if let Some(dog) = &mut self.hellhound {
                        dog.pos = monster.pos;
                    }
                    return true;
                }
                return false;
            }
            true
        });
        self.protagonist.invulnerability_ticks =
            self.protagonist.invulnerability_ticks.saturating_sub(1);

        if self.protagonist.hp == 0 {
            if sandbox {
                self.protagonist.hp = MAX_HP;
            } else {
                self.phase = Phase::Defeat;
            }
        }
        if self.phase == Phase::Battle
            && (self.wave_starts().is_none() || self.wave == 3)
            && self.level.id != LevelId::T3
            && self.monsters.is_empty()
            && self.bodies.iter().all(|b| b.passengers.is_empty())
            && groups
                .iter()
                .zip(&self.spawned)
                .all(|(group, &count)| count == group.count)
        {
            self.end_wave();
        }
    }
}

#[cfg(test)]
mod tests_v04;
#[cfg(test)]
mod tests_v041;
#[cfg(test)]
mod tests_v06;
#[cfg(test)]
mod tests_v07;
#[cfg(test)]
mod tests_v08;

#[cfg(test)]
mod tests {
    use super::*;

    fn battle() -> Orchard {
        let mut game = Orchard::default();
        assert!(game.start_battle());
        game
    }

    impl Orchard {
        // Contact fixtures reposition an already spawned monster.
        pub(super) fn place_monster(&mut self, kind: MonsterKind, x: f32) {
            self.spawn(kind);
            let pos = Point::new(x, ground(x) - kind.radius());
            self.monsters.last_mut().unwrap().pos = pos;
            if kind == MonsterKind::WildHellhound {
                self.hellhound.as_mut().unwrap().pos = pos;
            }
        }
    }

    pub(super) fn isolated_sandbox() -> Orchard {
        let mut orchard = Orchard::with_progress(LevelId::Sandbox, 0, true);
        orchard.set_hellhound(false);
        orchard.monsters.clear();
        orchard.spawned[0] = u32::MAX;
        orchard
    }

    fn set_fruit(orchard: &mut Orchard, slot: usize, kind: FruitKind, stage: Stage) {
        let age = match stage {
            Stage::Small => kind.hanging_ticks(),
            Stage::Mature => kind.mature_ticks(),
            Stage::Giant => kind.growth_ticks(),
        };
        orchard.slots[slot] = Some(SlotItem::Fruit(Fruit {
            first_crop: false,
            kind,
            age,
        }));
    }

    fn stage_at(orchard: &Orchard, slot: usize) -> Stage {
        match orchard.slots[slot] {
            Some(SlotItem::Fruit(fruit)) => fruit.stage(),
            _ => panic!("missing fruit in slot {slot}"),
        }
    }

    #[test]
    fn growth_thresholds_match_each_crop_and_green_hitboxes_work_for_both_inputs() {
        for (kind, mature, giant) in [
            (FruitKind::RedApple, 240, 504),
            (FruitKind::BounceMelon, 384, 744),
            (FruitKind::BowlingPumpkin, 576, 1104),
        ] {
            let fruit = |age| Fruit {
                first_crop: false,
                kind,
                age,
            };
            assert_eq!((kind.mature_ticks(), kind.growth_ticks()), (mature, giant));
            assert_eq!(fruit(mature - 1).stage(), Stage::Small);
            assert_eq!(fruit(mature).stage(), Stage::Mature);
            assert_eq!(fruit(mature).growth(), 0.5);
            assert_eq!(fruit(giant - 1).stage(), Stage::Mature);
            assert_eq!(fruit(giant).stage(), Stage::Giant);
            assert_eq!(fruit(giant).growth(), 1.);
            let mut orchard = battle();
            let first = kind.hanging_ticks();
            orchard.slots[0] = Some(SlotItem::Fruit(fruit(first - 1)));
            assert!(fruit(first - 1).growth() < 0.15);
            assert!(!orchard.click_cut(Point::new(SLOTS[0], TRELLIS_Y)));
            assert!(fruit(first).growth() >= 0.15);
            for slash in [false, true] {
                orchard.slots[0] = Some(SlotItem::Fruit(fruit(first)));
                let view = orchard.snapshot().slots[0];
                assert!(view.cut_radius.unwrap() >= 22.);
                let y = view.fruit_center.y + 22.;
                let x = view.fruit_center.x;
                if slash {
                    assert_eq!(
                        orchard.slash_cut(Point::new(x - 7., y), Point::new(x + 7., y), 15.),
                        1
                    );
                } else {
                    assert!(orchard.click_cut(Point::new(x, y)));
                }
                assert_eq!(orchard.bodies.last().unwrap().stage, Stage::Small);
                assert!(
                    matches!(orchard.events.back(), Some(VfxEvent::GreenCut(_, event_kind, _)) if *event_kind == kind)
                );
            }
        }
    }

    #[test]
    fn vine_sway_is_visual_and_responds_to_wind_cuts_chimes_grazes_and_growth() {
        let mut orchard = isolated_sandbox();
        let mut peak = 0_f32;
        for _ in 0..120 {
            orchard.step();
            peak = peak.max(orchard.snapshot().slots[0].sway_angle.abs());
        }
        assert!((0.01..MAX_SWAY).contains(&peak));
        let before = orchard.vines[1].sway_angular_vel;
        assert!(orchard.cut_fruit(0));
        assert!(orchard.vines[1].sway_angular_vel > before);
        let before = orchard.vines[2].sway_angular_vel;
        orchard.ring(3);
        assert!(orchard.vines[2].sway_angular_vel < before);
        let mut peak: f32 = 0.;
        for _ in 0..100 {
            orchard.step();
            peak = peak.max(orchard.vines[2].sway_angle.abs());
        }
        assert!((8_f32.to_radians()..=MAX_SWAY).contains(&peak));

        let center = orchard.slot_snapshot(1).fruit_center;
        let mut melon = body_at(
            &mut orchard,
            FruitKind::BounceMelon,
            Stage::Giant,
            Point::new(center.x, center.y + 17.),
            Point::new(0., -195.),
        );
        melon.bounces = 1;
        let before = orchard.vines[1].sway_angular_vel;
        assert!(orchard.move_body(&mut melon));
        assert_ne!(orchard.vines[1].sway_angular_vel, before);
        set_fruit(&mut orchard, 1, FruitKind::RedApple, Stage::Mature);
        for vx in [0., 15.] {
            set_fruit(&mut orchard, 1, FruitKind::RedApple, Stage::Mature);
            orchard.vines[1] = VineSway {
                sway_angle: 0.2,
                sway_angular_vel: 1.,
            };
            let center = orchard.slot_snapshot(1).fruit_center;
            assert_ne!(center.x, SLOTS[1]);
            if vx == 0. {
                assert!(orchard.click_cut(center));
            } else {
                assert_eq!(orchard.slash_cut(center, center, vx), 1);
            }
            let body = orchard.bodies.last().unwrap();
            assert_eq!((body.pos.x, body.pos.y), (SLOTS[1], TRELLIS_Y));
            assert_eq!(body.velocity.x, vx);
            assert_eq!(
                body.velocity.y,
                if vx == 0. { 0. } else { SWIPE_DROP_SPEED }
            );
        }

        for threshold in [
            FruitKind::RedApple.mature_ticks(),
            FruitKind::RedApple.growth_ticks(),
        ] {
            orchard.vines[1] = VineSway::default();
            orchard.slots[1] = Some(SlotItem::Fruit(Fruit {
                first_crop: false,
                kind: FruitKind::RedApple,
                age: threshold - 1,
            }));
            orchard.step();
            assert!(orchard.snapshot().slots[1].sway_angular_vel > 0.75);
        }
    }

    #[test]
    fn melon_monster_rebound_biases_uphill_and_increments_combo_knockback() {
        let mut pushes = Vec::new();
        for previous_combo in [0, 3] {
            let mut orchard = battle();
            orchard.place_monster(MonsterKind::GreenSlime, 212.);
            let pos = orchard.monsters[0].pos;
            let mut body = body_at(
                &mut orchard,
                FruitKind::BounceMelon,
                Stage::Mature,
                Point::new(pos.x, pos.y - 9.),
                Point::new(34., 250.),
            );
            body.combo_bounces = previous_combo;
            assert!(orchard.move_body(&mut body));
            assert!(body.velocity.x < 0.);
            assert_eq!(
                body.velocity.y,
                -(250. + MELON_GRAVITY * DT) * MELON_MONSTER_RESTITUTION
            );
            assert_eq!(body.combo_bounces, previous_combo + 1);
            assert!(
                matches!(orchard.events.back(), Some(VfxEvent::MelonCombo {combo_bounces, monster_hit: true, ..})
                if *combo_bounces == previous_combo + 1)
            );
            pushes.push(orchard.monsters[0].knockback);
        }
        assert!(pushes[1] > pushes[0]);
    }

    #[test]
    fn level_definitions_load_expected_content_and_allow_duplicate_plants() {
        let mut t1 = Orchard::new(LevelId::T1, 42);
        assert_eq!(t1.level().display_name, "初遇黑狼");
        assert_eq!(t1.snapshot().unlocked_slots, 6);
        assert!(!t1.equip_plant(0, FruitKind::BowlingPumpkin));
        assert!(!t1.equip_chime(0));
        assert!(t1.hellhound.is_none());
        let t2 = Orchard::new(LevelId::T2, 42);
        assert_eq!(t2.level().display_name, "脆响与果筐");
        assert!(t2.hellhound.is_some());
        assert!(t2
            .level()
            .waves
            .iter()
            .flat_map(|wave| wave.spawns)
            .any(|group| group.pattern.contains(&MonsterKind::Shield)));
        let mut sandbox = Orchard::new(LevelId::Sandbox, 42);
        assert_eq!(sandbox.level().display_name, "满配沙盒");
        assert_eq!(sandbox.unlocked_slots, 6);
        assert!(matches!(sandbox.slots[3], Some(SlotItem::Chime { .. })));
        assert!(sandbox.set_hellhound(false));
        assert!(sandbox.snapshot().hellhound.is_none());
        assert!(sandbox.set_hellhound(true));
        assert!(sandbox.snapshot().hellhound.is_some());
        for slot in 0..sandbox.unlocked_slots {
            assert!(sandbox.equip_plant(slot, FruitKind::BowlingPumpkin));
        }
        assert!(sandbox.slots.iter().all(|slot| matches!(
            slot,
            Some(SlotItem::Fruit(Fruit {
                kind: FruitKind::BowlingPumpkin,
                ..
            }))
        )));
        assert!(sandbox.equip_chime(3));
    }

    #[test]
    fn wild_hellhound_spawns_in_final_wave_and_tames_into_victory() {
        let mut orchard = Orchard::new(LevelId::T1, 7);
        orchard.start_battle();
        for _ in 0..2 {
            orchard.end_wave();
        }
        while orchard.hellhound.is_none() {
            orchard.step();
        }
        let config = orchard.level().tame_fight.unwrap();
        let dog = orchard.snapshot().hellhound.unwrap();
        assert!(matches!(dog.state, HellhoundState::Wild));
        assert_eq!((dog.tame_progress, dog.tame_max), (0, 100));
        assert!(dog.pos.x < SPAWN_X);
        assert!(config.climb_speed < MonsterKind::GreenSlime.speed());

        while orchard.hellhound.unwrap().wild_action != WildAction::Panting {
            orchard.move_monsters();
        }
        let x = orchard.hellhound.unwrap().pos.x;
        for _ in 0..config.pant_ticks - 1 {
            orchard.move_monsters();
            assert_eq!(orchard.hellhound.unwrap().pos.x, x);
        }
        orchard.move_monsters();
        assert!(orchard.hellhound.unwrap().pos.x < x);
        assert!(orchard
            .events
            .iter()
            .any(|event| matches!(event, VfxEvent::WildPant(_))));

        orchard.events.clear();
        let hit = |orchard: &mut Orchard, stage, home_run, mouth| {
            let dog = orchard.hellhound.unwrap();
            let pos = if mouth {
                Point::new(dog.pos.x - 18., dog.pos.y + 4.)
            } else {
                dog.pos
            };
            let mut apple = body_at(
                orchard,
                FruitKind::RedApple,
                stage,
                pos,
                Point::new(0., 220.),
            );
            orchard
                .monsters
                .retain(|m| m.kind == MonsterKind::WildHellhound);
            apple.home_run = home_run;
            assert!(!orchard.move_body(&mut apple));
        };
        hit(&mut orchard, Stage::Small, false, false);
        let dog = orchard.hellhound.unwrap();
        assert_eq!((dog.tame_progress, dog.wild_pause_ticks), (3, 0));
        assert!(orchard
            .events
            .iter()
            .any(|e| matches!(e, VfxEvent::WildSour(_))));
        hit(&mut orchard, Stage::Mature, false, true);
        let dog = orchard.hellhound.unwrap();
        assert_eq!(dog.tame_progress, 28);
        assert_eq!(dog.wild_action, WildAction::Munching);
        assert!((120..=144).contains(&dog.wild_pause_ticks));
        assert!(orchard
            .events
            .iter()
            .any(|e| matches!(e, VfxEvent::WildMunch(_, Stage::Mature))));
        for _ in 0..dog.wild_pause_ticks {
            orchard.move_monsters();
            assert_eq!(orchard.hellhound.unwrap().pos.x, dog.pos.x);
        }
        hit(&mut orchard, Stage::Giant, false, false);
        assert_eq!(orchard.hellhound.unwrap().tame_progress, 78);
        assert!(orchard.monsters[0].knockback > 0.);
        assert!(orchard
            .events
            .iter()
            .any(|e| matches!(e, VfxEvent::WildMunch(_, Stage::Giant))));

        hit(&mut orchard, Stage::Mature, true, false);
        assert!(orchard.monsters[0].knockback > 200.);
        assert!(orchard
            .events
            .iter()
            .any(|e| matches!(e, VfxEvent::WildDizzy(_, Stage::Mature))));
        assert_eq!(orchard.hellhound.unwrap().tame_progress, 100);
        assert_eq!(orchard.phase, Phase::Victory);
        assert!(matches!(
            orchard.hellhound.unwrap().state,
            HellhoundState::Tamed
        ));
        assert!(orchard
            .events
            .iter()
            .any(|event| matches!(event, VfxEvent::Tamed(_))));
        assert!(!orchard
            .events
            .iter()
            .any(|event| matches!(event, VfxEvent::MonsterDie(_))));
        assert!(orchard.next_level());
        assert_eq!(orchard.level().id, LevelId::T2);
        assert!(matches!(
            orchard.hellhound.unwrap().state,
            HellhoundState::Patrolling
        ));
    }

    #[test]
    fn home_run_apples_add_bonus_tame_and_dizzy_the_wild_hound() {
        for (stage, progress) in [(Stage::Mature, 35), (Stage::Giant, 60)] {
            let mut orchard = battle();
            orchard.place_monster(MonsterKind::WildHellhound, 185.);
            let pos = orchard.monsters[0].pos;
            let apple = body_at(
                &mut orchard,
                FruitKind::RedApple,
                stage,
                pos,
                Point::default(),
            );
            orchard.bodies.push(apple);
            assert!(orchard.trigger_home_run(pos));
            orchard.step();
            let dog = orchard.hellhound.unwrap();
            assert_eq!(dog.tame_progress, progress);
            assert_eq!(dog.wild_action, WildAction::Dizzy);
            assert!(dog.wild_pause_ticks > 0 && orchard.monsters[0].knockback >= 200.);
        }
    }

    #[test]
    fn companion_patrols_charges_and_restarts_parked_pumpkins() {
        let mut orchard = Orchard::new(LevelId::T2, 0);
        orchard.start_battle();
        let config = orchard.level().companion.unwrap();
        let start = orchard.hellhound.unwrap().pos.x;
        for _ in 0..1450 {
            orchard.update_companion();
            assert!((start..=config.patrol_end).contains(&orchard.hellhound.unwrap().pos.x));
        }
        let x = orchard.hellhound.unwrap().pos.x + 29.;
        orchard.place_monster(MonsterKind::GreenSlime, x);
        for _ in 0..30 {
            orchard.update_companion();
        }
        assert_eq!(orchard.monsters[0].hp, MonsterKind::GreenSlime.hp());
        assert_eq!(orchard.monsters[0].knockback, config.knockback);
        assert_eq!(orchard.stats.assists.shoves, 1);
        orchard.monsters.clear();
        let x = orchard.hellhound.unwrap().pos.x;
        let kind = FruitKind::BowlingPumpkin;
        let body = body_at(
            &mut orchard,
            kind,
            Stage::Mature,
            Point::new(x, ground(x) - 8.),
            Point::default(),
        );
        let id = body.id;
        orchard.barricades.push(Barricade {
            body,
            age: 0,
            hits_left: 2,
        });
        for _ in 0..config.cooldown_ticks + 1200 {
            orchard.update_companion();
            if orchard.barricades.is_empty() {
                break;
            }
        }
        let restarted = orchard.bodies.iter().find(|body| body.id == id).unwrap();
        assert!(restarted.rolling && restarted.velocity.x > 100.);
    }

    #[test]
    fn three_boars_trigger_twelve_second_nap_and_a_ripe_apple_revives() {
        let mut orchard = Orchard::new(LevelId::T2, 0);
        orchard.start_battle();
        for expected_stamina in [2, 1, 0] {
            let x = orchard.hellhound.unwrap().pos.x;
            orchard.place_monster(MonsterKind::IronBoar, x + 10.);
            orchard.update_companion();
            orchard.update_companion();
            assert_eq!(orchard.hellhound.unwrap().stamina, expected_stamina);
            orchard.monsters.clear();
        }
        assert!(matches!(
            orchard.hellhound.unwrap().state,
            HellhoundState::Dizzy { ticks_left: 1439 }
        ));
        assert!(orchard
            .events
            .iter()
            .any(|event| matches!(event, VfxEvent::HellhoundDizzy(_))));
        let pos = orchard.hellhound.unwrap().pos;
        let mut apple = body_at(
            &mut orchard,
            FruitKind::RedApple,
            Stage::Small,
            pos,
            Point::new(0., 40.),
        );
        orchard.move_body(&mut apple);
        assert_eq!(orchard.hellhound.unwrap().stamina, 0);
        let mut apple = body_at(
            &mut orchard,
            FruitKind::RedApple,
            Stage::Mature,
            pos,
            Point::new(0., 40.),
        );
        assert!(!orchard.move_body(&mut apple));
        assert_eq!(orchard.hellhound.unwrap().stamina, 3);
        assert!(matches!(
            orchard.hellhound.unwrap().state,
            HellhoundState::Patrolling
        ));
        assert!(matches!(
            orchard.events.back(),
            Some(VfxEvent::HellhoundRevived(_))
        ));
    }

    pub(super) fn body_at(
        orchard: &mut Orchard,
        kind: FruitKind,
        stage: Stage,
        pos: Point,
        velocity: Point,
    ) -> Body {
        set_fruit(orchard, 0, kind, stage);
        assert!(orchard.cut_fruit(0));
        let mut body = orchard.bodies.pop().unwrap();
        body.pos = pos;
        body.velocity = velocity;
        body
    }

    #[test]
    fn rising_body_rings_slot_chime_and_cooldown_lasts_120_ticks() {
        let mut orchard = Orchard {
            unlocked_slots: 4,
            ..battle()
        };
        orchard.slots[1] = Some(SlotItem::Chime { cooldown: 0 });
        set_fruit(&mut orchard, 0, FruitKind::RedApple, Stage::Mature);
        set_fruit(&mut orchard, 2, FruitKind::BowlingPumpkin, Stage::Giant);
        set_fruit(&mut orchard, 3, FruitKind::RedApple, Stage::Small);
        assert!(!orchard.cut_fruit(1));
        let mut rising = body_at(
            &mut orchard,
            FruitKind::RedApple,
            Stage::Mature,
            Point::new(SLOTS[1], TRELLIS_Y + 11.),
            Point::new(0., -560.),
        );
        set_fruit(&mut orchard, 0, FruitKind::RedApple, Stage::Mature);
        assert!(orchard.move_body(&mut rising));
        assert!(matches!(
            orchard.slots[1],
            Some(SlotItem::Chime { cooldown: 120 })
        ));
        assert_eq!(stage_at(&orchard, 0), Stage::Giant);
        assert_eq!(stage_at(&orchard, 2), Stage::Small);
        assert_eq!(stage_at(&orchard, 3), Stage::Small);
        assert_eq!(orchard.bodies[0].kind, FruitKind::BowlingPumpkin);
        assert_eq!(orchard.bodies[0].stage, Stage::Giant);
        for _ in 0..119 {
            orchard.step();
        }
        assert!(matches!(
            orchard.slots[1],
            Some(SlotItem::Chime { cooldown: 1 })
        ));
        rising.pos.y = TRELLIS_Y + 11.;
        rising.trellis_contacts = 0;
        assert!(orchard.move_body(&mut rising));
        assert_eq!(
            orchard
                .events
                .iter()
                .filter(|e| matches!(e, VfxEvent::ChimeRing(_)))
                .count(),
            1
        );
        orchard.step();
        assert!(matches!(
            orchard.slots[1],
            Some(SlotItem::Chime { cooldown: 0 })
        ));
    }

    #[test]
    fn t2_enters_the_middle_wave_with_live_monsters() {
        let mut g = Orchard::new(LevelId::T2, 0);
        g.start_battle();
        g.elapsed = levels::PROBE_START;
        g.place_monster(MonsterKind::GreenSlime, 380.);
        g.step();
        assert!(!g.monsters.is_empty());
        assert_eq!((g.phase, g.wave), (Phase::Battle, 2));
        assert_eq!(g.slots.iter().flatten().count(), 1);
    }

    #[test]
    fn click_is_vertical_and_swipe_is_capped_at_18_degrees() {
        let mut orchard = battle();
        for slot in 0..2 {
            set_fruit(&mut orchard, slot, FruitKind::RedApple, Stage::Mature);
        }
        assert!(orchard.cut_fruit(0));
        assert!(!orchard.cut_fruit_angled(1, f32::NAN));
        orchard.vines[1] = VineSway::default();
        assert!(orchard.cut_fruit_angled(1, -500.));
        assert_eq!(orchard.bodies[0].velocity.x, 0.);
        let velocity = orchard.bodies[1].velocity;
        assert!((velocity.x.atan2(velocity.y).to_degrees() + 18.).abs() < 0.01);
    }

    #[test]
    fn small_green_fruit_shatters_on_ground_or_on_contact_for_one_damage() {
        for kind in [
            FruitKind::BounceMelon,
            FruitKind::BowlingPumpkin,
            FruitKind::RedApple,
        ] {
            let mut orchard = battle();
            let pos = Point::new(
                180.,
                ground(180.) - kind.radius() * Stage::Small.scale() - 1.,
            );
            let mut body = body_at(&mut orchard, kind, Stage::Small, pos, Point::new(0., 300.));
            assert!(!orchard.move_body(&mut body));
            assert_eq!(body.bounces, 0);
            assert!(!body.rolling);
            assert!(
                matches!(orchard.events.back(), Some(VfxEvent::GreenSplat(_, crop)) if *crop == kind)
            );
            orchard.place_monster(MonsterKind::GreenSlime, 180.);
            assert!(!orchard.move_body(&mut body));
            assert_eq!(orchard.monsters[0].hp, 2);
            assert!(
                matches!(orchard.events.back(), Some(VfxEvent::GreenSplat(_, crop)) if *crop == kind)
            );
        }
    }

    #[test]
    fn floor_rebounds_retain_78_percent_then_shatter() {
        for (slot, x) in SLOTS.into_iter().enumerate() {
            for stage in [Stage::Mature, Stage::Giant] {
                let mut orchard = Orchard {
                    unlocked_slots: SLOTS.len(),
                    ..battle()
                };
                let kind = FruitKind::BounceMelon;
                set_fruit(&mut orchard, slot, kind, stage);
                assert!(orchard.cut_fruit(slot));
                let mut body = orchard.bodies.pop().unwrap();
                let floor = ground(x) - body.radius();
                let mut apex = [floor; 2];
                for _ in 0..900 {
                    let before = body.bounces;
                    let impact = body.velocity.y + MELON_GRAVITY * DT;
                    if !orchard.move_body(&mut body) {
                        assert!(
                            body.near_shatter() || impact * MELON_RESTITUTION < MELON_MIN_REBOUND
                        );
                        break;
                    }
                    if body.bounces > before {
                        assert!((body.velocity.y + impact * MELON_RESTITUTION).abs() < 0.001);
                        assert_eq!(body.combo_bounces, body.bounces);
                    }
                    if (1..=2).contains(&body.bounces) {
                        let height = &mut apex[(body.bounces - 1) as usize];
                        *height = height.min(body.pos.y);
                    }
                }
                assert!(floor - apex[0] > 30.);
                assert!(apex[1] > apex[0]);
                assert!(body.bounces >= 2);
                assert!(matches!(
                    orchard.events.back(),
                    Some(VfxEvent::FruitShatter(..))
                ));
            }
        }
    }

    #[test]
    fn shield_boosted_melon_rings_a_chime_and_outlasts_three_bounces() {
        let mut orchard = battle();
        let x = SLOTS[1];
        orchard.slots[1] = Some(SlotItem::Chime { cooldown: 0 });
        orchard.place_monster(MonsterKind::Shield, x);
        let mut melon = body_at(
            &mut orchard,
            FruitKind::BounceMelon,
            Stage::Giant,
            Point::new(x, TRELLIS_Y),
            Point::default(),
        );
        for _ in 0..100 {
            assert!(orchard.move_body(&mut melon));
            if melon.bounces > 0 {
                break;
            }
        }
        assert_eq!(melon.bounces, 1);
        assert_eq!(orchard.monsters[0].hp, MonsterKind::Shield.hp());
        orchard.monsters.clear();
        for _ in 0..1800 {
            if !orchard.move_body(&mut melon) {
                break;
            }
        }
        assert!(melon.bounces > 3);
        assert!(orchard
            .events
            .iter()
            .any(|e| matches!(e, VfxEvent::ChimeRing(_))));
        assert!(matches!(
            orchard.events.back(),
            Some(VfxEvent::FruitShatter(..))
        ));
    }

    fn park_pumpkin() -> Orchard {
        let mut orchard = battle();
        let kind = FruitKind::BowlingPumpkin;
        let pos = Point::new(203., ground(203.) - kind.radius() * Stage::Mature.scale());
        let mut body = body_at(&mut orchard, kind, Stage::Mature, pos, Point::new(65., 0.));
        body.rolling = true;
        orchard.bodies.push(body);
        orchard.place_monster(MonsterKind::IronBoar, 219.);
        orchard.step();
        assert!(orchard.bodies.is_empty());
        assert_eq!(orchard.barricades[0].hits_left, 2);
        assert_eq!(orchard.monsters[0].hp, MonsterKind::IronBoar.hp() - 1);
        orchard
    }

    #[test]
    fn parked_pumpkin_blocks_and_breaks_on_second_bite() {
        let mut orchard = park_pumpkin();
        orchard.tick = 5000;
        orchard.spawned[0] = orchard.level.waves[0].spawns[0].count;
        let edge = orchard.barricades[0].body.pos.x + orchard.barricades[0].body.radius() + 10.;
        for _ in 0..300 {
            orchard.step();
            if orchard.barricades[0].hits_left == 1 {
                break;
            }
        }
        assert_eq!(orchard.barricades[0].hits_left, 1);
        assert_eq!(orchard.monsters[0].pos.x, edge);
        for _ in 0..84 {
            orchard.step();
        }
        assert!(orchard.barricades.is_empty());
        assert!(orchard.juice_zones.is_empty());
        assert_eq!(
            orchard
                .events
                .iter()
                .filter(|e| matches!(e, VfxEvent::BarricadeBite(_)))
                .count(),
            2
        );
    }

    #[test]
    fn parked_pumpkin_bounces_melon_and_restarts_under_heavy_fruit() {
        let mut orchard = park_pumpkin();
        let parked = &orchard.barricades[0].body;
        let top = Point::new(parked.pos.x, parked.pos.y - parked.radius());
        let id = parked.id;
        for kind in [FruitKind::BounceMelon, FruitKind::BowlingPumpkin] {
            let pos = Point::new(top.x, top.y - kind.radius() * Stage::Giant.scale() - 1.);
            let mut hitter = body_at(&mut orchard, kind, Stage::Giant, pos, Point::new(0., 420.));
            let survived = orchard.move_body(&mut hitter);
            if kind == FruitKind::BounceMelon {
                assert!(survived && hitter.velocity.y < 0.);
                assert_eq!(orchard.barricades[0].hits_left, 2);
            } else {
                assert!(!survived);
                assert!(orchard.barricades.is_empty());
                let restarted = &orchard.bodies[0];
                assert_eq!(restarted.id, id);
                assert!(restarted.rolling && restarted.velocity.x >= 80.);
            }
        }
    }

    #[test]
    fn parked_pumpkin_rots_then_juice_accelerates_bodies_and_expires() {
        let mut orchard = park_pumpkin();
        orchard.monsters.clear();
        orchard.tick = 200;
        orchard.spawned[0] = orchard.level.waves[0].spawns[0].count;
        let x = orchard.barricades[0].body.pos.x;
        for _ in 0..599 {
            orchard.update_barricades();
        }
        assert!(!orchard.barricades[0].rotting());
        orchard.update_barricades();
        assert!(orchard.barricades[0].rotting());
        for _ in 600..840 {
            orchard.update_barricades();
        }
        assert_eq!(orchard.barricades[0].age, 840);
        orchard.update_barricades();
        assert!(orchard.barricades.is_empty());
        let zone = &orchard.juice_zones[0];
        assert_eq!(
            (zone.left, zone.right, zone.ticks_left),
            (x - 28., x + 28., 720)
        );
        let mut dry = battle();
        for game in [&mut orchard, &mut dry] {
            let mut body = body_at(
                game,
                FruitKind::BowlingPumpkin,
                Stage::Mature,
                Point::new(x, ground(x) - 8.),
                Point::new(75., 0.),
            );
            body.rolling = true;
            game.bodies.push(body);
            game.place_monster(MonsterKind::GreenSlime, x + 16.);
            game.monsters[0].knockback = 70.;
            game.step();
        }
        assert!(orchard.bodies[0].velocity.x > dry.bodies[0].velocity.x + 1.);
        assert!(orchard.monsters[0].pos.x > dry.monsters[0].pos.x);
        for _ in 1..719 {
            orchard.update_barricades();
        }
        assert_eq!(orchard.juice_zones[0].ticks_left, 1);
        orchard.update_barricades();
        assert!(orchard.juice_zones.is_empty());
    }

    #[test]
    fn slot_zero_vertical_drop_hits_the_slope_without_touching_the_protagonist() {
        for stage in [Stage::Small, Stage::Mature, Stage::Giant] {
            let mut orchard = battle();
            orchard.protagonist.hp = 4;
            orchard.place_monster(MonsterKind::GreenSlime, SLOTS[0] + 14.);
            set_fruit(&mut orchard, 0, FruitKind::RedApple, stage);
            assert!(orchard.cut_fruit(0));
            for _ in 0..82 {
                orchard.step();
            }
            assert_eq!(orchard.protagonist.hp, 4);
            assert!(orchard
                .events
                .iter()
                .any(|e| matches!(e, VfxEvent::MonsterHit(..))));
            assert!(!orchard.events.iter().any(|e| matches!(
                e,
                VfxEvent::ChiefHeal(_) | VfxEvent::ChiefBonk(_) | VfxEvent::HomeRunDash { .. }
            )));
        }
    }

    #[test]
    fn protagonist_bonks_small_fruit_and_digests_only_giant_apples_for_fifteen_seconds() {
        let mut orchard = isolated_sandbox();
        orchard.protagonist.hp = 3;
        for stage in [Stage::Small, Stage::Mature] {
            set_fruit(&mut orchard, 0, FruitKind::RedApple, stage);
            assert!(orchard.cut_fruit_angled(0, -MAX_CUT_VX));
            for _ in 0..64 {
                orchard.step();
            }
            assert_eq!(orchard.protagonist.hp, 3);
        }
        assert!(orchard
            .events
            .iter()
            .any(|e| matches!(e, VfxEvent::ChiefBonk(_))));
        let drop_at_door = |stage, orchard: &mut Orchard| {
            let mut body = body_at(
                orchard,
                FruitKind::RedApple,
                stage,
                Point::new(CHIEF_X, TRELLIS_Y),
                Point::default(),
            );
            while orchard.move_body(&mut body) {}
        };

        set_fruit(&mut orchard, 0, FruitKind::RedApple, Stage::Giant);
        assert!(orchard.cut_fruit_angled(0, -MAX_CUT_VX));
        for _ in 0..60 {
            orchard.step();
            if orchard.protagonist.hp == 4 {
                break;
            }
        }
        assert_eq!(orchard.protagonist.hp, 4);
        assert_eq!(orchard.protagonist.digestion_cooldown, 1800);
        for _ in 0..1799 {
            orchard.step();
        }
        assert_eq!(orchard.protagonist.digestion_cooldown, 1);
        drop_at_door(Stage::Giant, &mut orchard);
        assert_eq!(orchard.protagonist.hp, 4);
        orchard.step();
        assert_eq!(orchard.protagonist.digestion_cooldown, 0);
        drop_at_door(Stage::Giant, &mut orchard);
        assert_eq!(orchard.protagonist.hp, 5);
        orchard.protagonist.digestion_cooldown = 0;
        drop_at_door(Stage::Giant, &mut orchard);
        assert_eq!(orchard.protagonist.hp, 5);
        assert_eq!(orchard.protagonist.digestion_cooldown, 0);
    }

    #[test]
    fn flash_step_snaps_to_nearest_valid_fruit_and_recharges_after_seven_seconds() {
        let mut orchard = isolated_sandbox();
        let cursor = Point::new(200., 80.);
        for (stage, x, vy) in [
            (Stage::Mature, 248., 25.),
            (Stage::Giant, 150., 25.),
            (Stage::Small, 200., 25.),
            (Stage::Giant, 210., -25.),
        ] {
            let body = body_at(
                &mut orchard,
                FruitKind::RedApple,
                stage,
                Point::new(x, 80.),
                Point::new(0., vy),
            );
            orchard.bodies.push(body);
        }
        assert!(!orchard.trigger_home_run(Point::new(200., 129.)));
        assert_eq!(orchard.protagonist.home_run_cooldown, 0);
        assert!(orchard.trigger_home_run(cursor));
        assert!(orchard.bodies[0].home_run);
        assert!(orchard.bodies[1..].iter().all(|body| !body.home_run));
        assert!(matches!(orchard.events.back(),
            Some(VfxEvent::HomeRunDash { from, target }) if from.x == CHIEF_X && target.x == 248.
        ));
        assert_eq!(orchard.protagonist.home_run_cooldown, 840);
        orchard.place_monster(MonsterKind::GreenSlime, CHIEF_X);
        for _ in 0..HOME_RUN_IFRAMES {
            orchard.step();
            assert_eq!(orchard.protagonist.hp, 5);
        }
        orchard.step();
        assert_eq!(orchard.protagonist.hp, 4);
        for _ in (HOME_RUN_IFRAMES + 1)..839 {
            orchard.step();
        }
        assert_eq!(orchard.protagonist.home_run_cooldown, 1);
        set_fruit(&mut orchard, 0, FruitKind::RedApple, Stage::Mature);
        assert!(orchard.cut_fruit(0));
        let closest = orchard.bodies.last().unwrap();
        let (closest_id, next) = (closest.id, closest.pos);
        let farther = body_at(
            &mut orchard,
            FruitKind::BounceMelon,
            Stage::Giant,
            Point::new(next.x + 30., next.y),
            Point::default(),
        );
        orchard.bodies.push(farther);
        assert!(!orchard.trigger_home_run(next));
        orchard.step();
        assert_eq!(orchard.protagonist.home_run_cooldown, 0);
        assert!(orchard.trigger_home_run(next));
        assert_eq!(
            orchard.bodies.iter().find(|body| body.home_run).unwrap().id,
            closest_id
        );
    }

    #[test]
    fn flat_home_run_pierces_slimes_then_hits_the_shield_body_for_bonus_damage() {
        let mut orchard = battle();
        orchard.place_monster(MonsterKind::GreenSlime, 184.);
        orchard.place_monster(MonsterKind::GreenSlime, 223.);
        orchard.place_monster(MonsterKind::Shield, 270.);
        let kind = FruitKind::RedApple;
        let stage = Stage::Mature;
        let pos = Point::new(160., ground(160.) - kind.radius() * stage.scale() - 1.);
        let apple = body_at(&mut orchard, kind, stage, pos, Point::new(0., 10.));
        orchard.bodies.push(apple);
        assert!(orchard.trigger_home_run(pos));
        let mut apple = orchard.bodies.pop().unwrap();
        while orchard.move_body(&mut apple) {
            assert!((apple.velocity.y / apple.velocity.x - SLOPE).abs() < 0.35);
            assert!(apple.velocity.x > 420.);
        }
        assert_eq!(orchard.monsters[0].hp, 0);
        assert_eq!(orchard.monsters[1].hp, 0);
        assert_eq!(orchard.monsters[2].hp, 2);
        assert!(orchard.monsters[2].knockback > 180.);
        assert!(!orchard
            .events
            .iter()
            .any(|e| matches!(e, VfxEvent::ShieldRebound(_))));
    }

    #[test]
    fn home_run_refills_melon_for_a_high_rebound_and_restarts_parked_pumpkin() {
        let mut orchard = battle();
        let x = SLOTS[1];
        orchard.slots[1] = Some(SlotItem::Chime { cooldown: 0 });
        orchard.place_monster(MonsterKind::IronBoar, x + 22.);
        let kind = FruitKind::BounceMelon;
        let pos = Point::new(
            x - 20.,
            ground(x - 20.) - kind.radius() * Stage::Giant.scale(),
        );
        let melon = body_at(&mut orchard, kind, Stage::Giant, pos, Point::new(0., 10.));
        orchard.bodies.push(melon);
        assert!(orchard.trigger_home_run(pos));
        let mut melon = orchard.bodies.pop().unwrap();
        for _ in 0..40 {
            assert!(orchard.move_body(&mut melon));
            if melon.bounces > 0 {
                break;
            }
        }
        assert_eq!(orchard.monsters[0].hp, 5);
        assert!(orchard.monsters[0].knockback > 80.);
        assert_eq!(
            melon.velocity.y,
            -HOME_RUN_MELON_IMPACT * MELON_MONSTER_RESTITUTION
        );
        orchard.monsters.clear();
        for _ in 0..700 {
            if !orchard.move_body(&mut melon) {
                break;
            }
        }
        assert!(melon.bounces > 3);
        assert!(orchard
            .events
            .iter()
            .any(|e| matches!(e, VfxEvent::ChimeRing(_))));

        let mut orchard = park_pumpkin();
        let parked = orchard.barricades[0].body();
        let (id, pos) = (parked.id, parked.pos);
        assert!(orchard.trigger_home_run(Point::new(pos.x, pos.y + 48.)));
        assert!(orchard.barricades.is_empty());
        let pumpkin = &orchard.bodies[0];
        assert_eq!(pumpkin.id, id);
        assert!(pumpkin.rolling && pumpkin.home_run && pumpkin.velocity.x == HOME_RUN_SPEED);
    }

    #[test]
    fn pumpkin_penetration_counts_distinct_heavies_even_after_regaining_speed() {
        for (stage, limit) in [(Stage::Mature, 1), (Stage::Giant, 3)] {
            let mut orchard = battle();
            let kind = FruitKind::BowlingPumpkin;
            let mut body = body_at(
                &mut orchard,
                kind,
                stage,
                Point::new(200., ground(200.) - kind.radius() * stage.scale()),
                Point::new(95., 0.),
            );
            body.rolling = true;
            orchard.bodies.push(body);
            for _ in 0..2 {
                let body = &orchard.bodies[0];
                let before = body.velocity.x;
                orchard.place_monster(MonsterKind::GreenSlime, body.pos.x + 8.);
                orchard.step();
                let ratio = orchard.bodies[0].velocity.x / before;
                if stage == Stage::Giant {
                    assert!(ratio > 0.95);
                } else {
                    assert!(ratio < 0.8);
                }
            }
            for hit in 1..=limit {
                let x = orchard.bodies[0].pos.x + 8.;
                orchard.place_monster(MonsterKind::Shield, x);
                orchard.step();
                if stage == Stage::Giant {
                    assert_eq!(orchard.monsters.last().unwrap().lid_hp, 0);
                }
                if hit < limit {
                    assert!(orchard.barricades.is_empty());
                }
            }
            assert!(orchard.bodies.is_empty());
            assert_eq!(orchard.barricades[0].hits_left, 2);
            assert_eq!(orchard.barricades[0].body.velocity.x, 0.);
        }
    }

    #[test]
    fn shield_lid_rebounds_three_times_then_overhead_hits_damage_the_body() {
        let mut orchard = battle();
        orchard.place_monster(MonsterKind::Shield, 179.);
        let center = orchard.monsters[0].pos;
        let kind = FruitKind::RedApple;
        let stage = Stage::Mature;
        let radius = kind.radius() * stage.scale();
        for remaining in [2, 1, 0] {
            let mut top = body_at(
                &mut orchard,
                kind,
                stage,
                Point::new(center.x, center.y - 8. - radius - 1.),
                Point::new(0., 320.),
            );
            assert!(orchard.move_body(&mut top));
            assert_eq!(orchard.monsters[0].hp, 6);
            assert_eq!(orchard.monsters[0].lid_hp, remaining);
            assert!((top.velocity.y + 1.5 * (320. + GRAVITY * DT)).abs() < 0.001);
            assert!(orchard
                .events
                .iter()
                .any(|e| matches!(e, VfxEvent::ShieldLidDent(_, hp) if *hp == remaining)));
        }
        assert!(orchard
            .events
            .iter()
            .any(|e| matches!(e, VfxEvent::ShieldLidBreak(_))));
        let mut top = body_at(
            &mut orchard,
            kind,
            stage,
            Point::new(center.x, center.y - 9. - radius - 1.),
            Point::new(0., 320.),
        );
        assert!(!orchard.move_body(&mut top));
        assert_eq!(orchard.monsters[0].hp, 4);
    }

    #[test]
    fn giant_heavy_fruit_and_home_runs_break_the_lid_and_hit_the_body() {
        for (kind, stage, home_run) in [
            (FruitKind::BowlingPumpkin, Stage::Giant, false),
            (FruitKind::RedApple, Stage::Giant, false),
            (FruitKind::RedApple, Stage::Mature, true),
        ] {
            let mut orchard = battle();
            orchard.place_monster(MonsterKind::Shield, 179.);
            let center = orchard.monsters[0].pos;
            let radius = kind.radius() * stage.scale();
            let mut body = body_at(
                &mut orchard,
                kind,
                stage,
                Point::new(center.x, center.y - 8. - radius - 1.),
                Point::new(0., 320.),
            );
            body.home_run = home_run;
            orchard.move_body(&mut body);
            let shield = &orchard.monsters[0];
            assert_eq!(shield.lid_hp, 0);
            assert!(shield.hp < MonsterKind::Shield.hp() && shield.knockback >= 110.);
            assert!(orchard
                .events
                .iter()
                .any(|e| matches!(e, VfxEvent::ShieldLidBreak(_))));
            assert!(!orchard
                .events
                .iter()
                .any(|e| matches!(e, VfxEvent::ShieldRebound(_))));
        }
    }
}
