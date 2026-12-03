use crate::{FruitKind, MonsterKind};

use FruitKind::{BounceMelon, BowlingPumpkin, RedApple, SlimeBerry};
use MonsterKind::{GreenSlime, IronBoar, Shield, WildHellhound};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelId {
    T1,
    T2,
    T3,
    T4,
    T5,
    Sandbox,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageMode {
    StandardPrep,
    Conveyor,
}

#[derive(Debug, Clone, Copy)]
pub struct SpawnGroup {
    pub first_tick: u32,
    pub interval: u32,
    pub jitter: u32,
    pub count: u32,
    pub pattern: &'static [MonsterKind],
}

#[derive(Debug, Clone, Copy)]
pub struct WaveDef {
    pub spawns: &'static [SpawnGroup],
}

#[derive(Debug, Clone, Copy)]
pub struct TameFightDef {
    pub climb_speed: f32,
    pub stride_ticks: u32,
    pub pant_ticks: u32,
    pub retreat_x: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct CompanionDef {
    pub patrol_end: f32,
    pub patrol_speed: f32,
    pub charge_range: f32,
    pub charge_speed: f32,
    pub knockback: f32,
    pub cooldown_ticks: u32,
    pub stamina: u8,
    pub nap_ticks: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct LevelDef {
    pub id: LevelId,
    pub mode: StageMode,
    pub display_name: &'static str,
    pub initial_plants: &'static [(usize, FruitKind)],
    pub available_plants: &'static [FruitKind],
    pub initial_chime_slot: Option<usize>,
    pub companion_enabled: bool,
    pub companion: Option<CompanionDef>,
    pub waves: &'static [WaveDef],
    pub tame_fight: Option<TameFightDef>,
    pub rolling_friction: f32,
    pub knockback_retention: f32,
    pub wind_base: f32,
    pub sandbox_opening: &'static [MonsterKind],
    pub sandbox_reinforcements: Option<SpawnGroup>,
}

impl LevelDef {
    pub fn load(id: LevelId) -> &'static Self {
        match id {
            LevelId::T1 => &T1,
            LevelId::T2 => &T2,
            LevelId::T3 => &T3,
            LevelId::T4 => &T4,
            LevelId::T5 => &T5,
            LevelId::Sandbox => &SANDBOX,
        }
    }

    pub fn next_level(&self) -> Option<LevelId> {
        match self.id {
            LevelId::T1 => Some(LevelId::T2),
            LevelId::T2 => Some(LevelId::T3),
            LevelId::T3 => Some(LevelId::T4),
            LevelId::T4 => Some(LevelId::T5),
            LevelId::T5 => None,
            LevelId::Sandbox => None,
        }
    }
}

const fn group(
    first_tick: u32,
    interval: u32,
    jitter: u32,
    count: u32,
    pattern: &'static [MonsterKind],
) -> SpawnGroup {
    SpawnGroup {
        first_tick,
        interval,
        jitter,
        count,
        pattern,
    }
}

pub(super) const PROBE_START: u32 = 22 * 120;
pub(super) const FINALE_START: u32 = 65 * 120;
pub(super) const WARNING_TICKS: u32 = 264;
const WARMUP: WaveDef = WaveDef {
    spawns: &[group(5 * 120, 780, 24, 3, &[GreenSlime])],
};

const COMPANION: CompanionDef = CompanionDef {
    patrol_end: 230.,
    patrol_speed: 24.,
    charge_range: 44.,
    charge_speed: 155.,
    knockback: 300.,
    cooldown_ticks: 420,
    stamina: 3,
    nap_ticks: 12 * 120,
};

static T1: LevelDef = LevelDef {
    id: LevelId::T1,
    mode: StageMode::StandardPrep,
    display_name: "初遇黑狼",
    initial_plants: &[(0, RedApple), (2, RedApple), (4, RedApple), (5, RedApple)],
    available_plants: &[RedApple],
    initial_chime_slot: None,
    companion_enabled: false,
    companion: None,
    waves: &[
        WaveDef {
            spawns: &[group(420, 386, 35, 5, &[GreenSlime])],
        },
        WaveDef {
            spawns: &[group(100, 305, 48, 7, &[GreenSlime])],
        },
        WaveDef {
            spawns: &[
                group(100, 270, 30, 4, &[GreenSlime]),
                group(1210, 1, 45, 1, &[WildHellhound]),
            ],
        },
    ],
    tame_fight: Some(TameFightDef {
        climb_speed: 16. * 0.85,
        stride_ticks: 288,
        pant_ticks: 72,
        retreat_x: 310.,
    }),
    rolling_friction: 1.,
    knockback_retention: 0.976,
    wind_base: 0.8,
    sandbox_opening: &[],
    sandbox_reinforcements: None,
};

static T2: LevelDef = LevelDef {
    id: LevelId::T2,
    mode: StageMode::StandardPrep,
    display_name: "节奏压测",
    initial_plants: &[(0, RedApple)],
    available_plants: &[RedApple, BounceMelon, BowlingPumpkin],
    initial_chime_slot: None,
    companion_enabled: true,
    companion: Some(COMPANION),
    waves: &[
        WARMUP,
        WaveDef {
            spawns: &[group(0, 268, 24, 17, &[Shield, GreenSlime, IronBoar])],
        },
        WaveDef {
            spawns: &[group(
                WARNING_TICKS,
                155,
                85,
                22,
                &[IronBoar, Shield, GreenSlime, IronBoar],
            )],
        },
    ],
    tame_fight: None,
    rolling_friction: 1.,
    knockback_retention: 0.976,
    wind_base: 1.05,
    sandbox_opening: &[],
    sandbox_reinforcements: None,
};

static T3: LevelDef = LevelDef {
    id: LevelId::T3,
    display_name: "炼金大锅",
    initial_plants: &[(0, RedApple)],
    initial_chime_slot: None,
    waves: &[
        WARMUP,
        WaveDef {
            spawns: &[group(0, 286, 25, 16, &[IronBoar, GreenSlime, Shield])],
        },
        WaveDef {
            spawns: &[group(
                WARNING_TICKS,
                235,
                70,
                26,
                &[Shield, IronBoar, GreenSlime],
            )],
        },
    ],
    ..T4
};

static T5: LevelDef = LevelDef {
    id: LevelId::T5,
    mode: StageMode::Conveyor,
    display_name: "传送带狂欢",
    initial_plants: &[],
    initial_chime_slot: Some(3),
    waves: &[
        WaveDef {
            spawns: &[group(
                170,
                145,
                60,
                12,
                &[GreenSlime, Shield, JumpFrog, FruitBee, IronBoar],
            )],
        },
        WaveDef {
            spawns: &[group(
                45,
                120,
                45,
                18,
                &[Shield, FruitBee, IronBoar, JumpFrog, GreenSlime],
            )],
        },
        WaveDef {
            spawns: &[
                group(
                    30,
                    72,
                    59,
                    34,
                    &[IronBoar, JumpFrog, GreenSlime, Shield, FruitBee],
                ),
                group(480, 92, 180, 8, &[FruitBee, FruitBee, JumpFrog]),
            ],
        },
    ],
    ..T4
};

use MonsterKind::{FruitBee, JumpFrog};
static T4: LevelDef = LevelDef {
    id: LevelId::T4,
    mode: StageMode::StandardPrep,
    display_name: "蛙噪蜂扰",
    initial_plants: &[(0, RedApple)],
    available_plants: &[RedApple, BounceMelon, BowlingPumpkin, SlimeBerry],
    initial_chime_slot: None,
    companion_enabled: true,
    companion: Some(COMPANION),
    waves: &[
        WARMUP,
        WaveDef {
            spawns: &[
                group(0, 215, 20, 21, &[Shield, GreenSlime, IronBoar]),
                group(960, 198, 48, 17, &[JumpFrog]),
                group(2880, 172, 48, 9, &[FruitBee]),
            ],
        },
        WaveDef {
            spawns: &[
                group(
                    WARNING_TICKS,
                    72,
                    59,
                    34,
                    &[IronBoar, JumpFrog, GreenSlime, Shield, FruitBee],
                ),
                group(744, 92, 90, 12, &[FruitBee, FruitBee, JumpFrog]),
            ],
        },
    ],
    tame_fight: None,
    rolling_friction: 1.,
    knockback_retention: 0.976,
    wind_base: 1.,
    sandbox_opening: &[],
    sandbox_reinforcements: None,
};

static SANDBOX: LevelDef = LevelDef {
    id: LevelId::Sandbox,
    mode: StageMode::StandardPrep,
    display_name: "满配沙盒",
    initial_plants: &[
        (0, RedApple),
        (1, BounceMelon),
        (2, BowlingPumpkin),
        (4, RedApple),
        (5, BowlingPumpkin),
    ],
    available_plants: &[RedApple, BounceMelon, BowlingPumpkin, SlimeBerry],
    initial_chime_slot: Some(3),
    companion_enabled: true,
    companion: Some(COMPANION),
    waves: &[],
    tame_fight: None,
    rolling_friction: 1.,
    knockback_retention: 0.976,
    wind_base: 1.,
    sandbox_opening: &[GreenSlime, IronBoar, Shield],
    sandbox_reinforcements: Some(group(
        600,
        128,
        0,
        u32::MAX,
        &[GreenSlime, IronBoar, Shield, JumpFrog, FruitBee],
    )),
};
