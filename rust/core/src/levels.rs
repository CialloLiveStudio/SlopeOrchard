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
    Heavy,
    Bowling,
    Playground,
    Frogs,
    Bees,
    Sandbox,
}

impl LevelId {
    pub const SPRING: [Self; 10] = [
        Self::T1,
        Self::T2,
        Self::Heavy,
        Self::T3,
        Self::Bowling,
        Self::Playground,
        Self::Frogs,
        Self::Bees,
        Self::T4,
        Self::T5,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Self::T1 => "1-1",
            Self::T2 => "1-2",
            Self::Heavy => "1-3",
            Self::T3 => "1-4",
            Self::Bowling => "1-5",
            Self::Playground => "1-6",
            Self::Frogs => "1-7",
            Self::Bees => "1-8",
            Self::T4 => "1-9",
            Self::T5 => "1-10",
            Self::Sandbox => "sandbox",
        }
    }
    pub fn late(self) -> bool {
        matches!(
            self,
            Self::Playground | Self::Frogs | Self::Bees | Self::T4 | Self::T5
        )
    }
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
            LevelId::Heavy => &HEAVY,
            LevelId::Bowling => &BOWLING,
            LevelId::Playground => &PLAYGROUND,
            LevelId::Frogs => &FROGS,
            LevelId::Bees => &BEES,
            LevelId::Sandbox => &SANDBOX,
        }
    }

    pub fn next_level(&self) -> Option<LevelId> {
        let index = LevelId::SPRING.iter().position(|id| *id == self.id)?;
        LevelId::SPRING.get(index + 1).copied()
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
            spawns: &[group(420, 245, 35, 3, &[GreenSlime])],
        },
        WaveDef {
            spawns: &[group(100, 195, 48, 3, &[GreenSlime])],
        },
        WaveDef {
            spawns: &[
                group(100, 270, 30, 4, &[GreenSlime]),
                group(385, 1, 45, 1, &[WildHellhound]),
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

static HEAVY: LevelDef = LevelDef {
    id: LevelId::Heavy,
    mode: StageMode::StandardPrep,
    display_name: "重甲碾压",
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
    display_name: "春日丰收夜",
    initial_plants: &[],
    initial_chime_slot: Some(3),
    waves: &[
        WaveDef {
            spawns: &[group(
                290,
                145,
                60,
                12,
                &[GreenSlime, Shield, JumpFrog, FruitBee, IronBoar],
            )],
        },
        WaveDef {
            spawns: &[group(
                WARNING_TICKS,
                120,
                45,
                18,
                &[Shield, FruitBee, IronBoar, JumpFrog, GreenSlime],
            )],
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
                group(WARNING_TICKS, 1, 0, 1, &[MonsterKind::BoarKing]),
                group(WARNING_TICKS, 64, 22, 19, &[JumpFrog]),
                group(480, 42, 50, 27, &[FruitBee, FruitBee, JumpFrog]),
            ],
        },
    ],
    ..T4
};

use MonsterKind::{FruitBee, JumpFrog};
static T4: LevelDef = LevelDef {
    id: LevelId::T4,
    mode: StageMode::StandardPrep,
    display_name: "春季大考",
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

static T2: LevelDef = LevelDef {
    id: LevelId::T2,
    display_name: "脆响与果筐",
    available_plants: &[RedApple, BounceMelon],
    waves: &[
        WARMUP,
        WaveDef {
            spawns: &[group(0, 330, 32, 14, &[Shield, GreenSlime, GreenSlime])],
        },
        WaveDef {
            spawns: &[group(WARNING_TICKS, 220, 36, 18, &[GreenSlime, Shield])],
        },
    ],
    ..HEAVY
};
static BOWLING: LevelDef = LevelDef {
    id: LevelId::Bowling,
    display_name: "滚瓜大保龄",
    initial_chime_slot: None,
    waves: &[
        WaveDef {
            spawns: &[group(240, 130, 20, 13, &[GreenSlime, IronBoar])],
        },
        WaveDef {
            spawns: &[group(180, 100, 20, 18, &[GreenSlime, GreenSlime, IronBoar])],
        },
        WaveDef {
            spawns: &[group(WARNING_TICKS, 80, 20, 24, &[GreenSlime, IronBoar])],
        },
    ],
    ..T5
};
static PLAYGROUND: LevelDef = LevelDef {
    id: LevelId::Playground,
    display_name: "杂交游乐场",
    waves: &[
        WARMUP,
        WaveDef {
            spawns: &[group(0, 206, 22, 21, &[Shield, IronBoar, GreenSlime])],
        },
        WaveDef {
            spawns: &[group(
                WARNING_TICKS,
                120,
                45,
                31,
                &[GreenSlime, Shield, IronBoar],
            )],
        },
    ],
    ..T4
};
static FROGS: LevelDef = LevelDef {
    id: LevelId::Frogs,
    display_name: "跃坡青蛙",
    waves: &[
        WARMUP,
        WaveDef {
            spawns: &[
                group(0, 206, 22, 21, &[Shield, IronBoar, GreenSlime]),
                group(360, 180, 35, 19, &[JumpFrog]),
            ],
        },
        WaveDef {
            spawns: &[group(
                WARNING_TICKS,
                120,
                45,
                31,
                &[JumpFrog, JumpFrog, IronBoar, Shield],
            )],
        },
    ],
    ..T4
};
static BEES: LevelDef = LevelDef {
    id: LevelId::Bees,
    display_name: "蜂袭果架",
    waves: &[
        WARMUP,
        WaveDef {
            spawns: &[
                group(0, 206, 22, 21, &[Shield, IronBoar, GreenSlime]),
                group(720, 160, 35, 18, &[FruitBee]),
            ],
        },
        WaveDef {
            spawns: &[group(
                WARNING_TICKS,
                120,
                45,
                31,
                &[FruitBee, IronBoar, Shield],
            )],
        },
    ],
    ..T4
};
