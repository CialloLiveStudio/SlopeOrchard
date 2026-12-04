use godot::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use slope_orchard_core::FruitKind;
use std::collections::{BTreeMap, BTreeSet};

use slope_orchard_core::LevelId;
const NOTES: [&str; 16] = [
    "直落砸击",
    "反弹撞击果架",
    "沿坡滚动阻敌",
    "落地留下粘液",
    "一刀落下双果",
    "高弹保留更多动能",
    "重壳多次撞击",
    "铺开双倍粘液",
    "粘住史莱姆滚下坡",
    "爆开扇形苹果雨",
    "震起周围怪物",
    "吞怪弹起再破裂",
    "分裂多颗高速弹珠",
    "落地引怪聚餐",
    "冲刺推怪顶瓜",
    "粘液炼油附加易碎",
];

fn catalog() -> Vec<Value> {
    let mut fruits = FruitKind::SEEDS.to_vec();
    for a in FruitKind::SEEDS {
        for b in FruitKind::SEEDS {
            fruits.extend(a.combine(b));
        }
    }
    fruits.sort_by_key(|k| *k as u8);
    fruits.dedup();
    let mut entries: Vec<_> = fruits
        .into_iter()
        .map(|k| {
            let id = k as usize;
            json!({"id":id, "name":k.name(), "note":NOTES[id],
               "recipe":k.parents().map(|(a,b)| [a as u8,b as u8])})
        })
        .collect();
    for (id, name) in [(14, "小黑"), (15, "露露西")] {
        entries.push(json!({"id":id,"name":name,"note":NOTES[id],"recipe":null}));
    }
    entries.push(json!({"id":16,"name":"巨型铁甲野猪王","note":"厚甲抗推挤","recipe":null}));
    entries
}

// An absent stage record means uncleared. A recorded value is its best surviving HP.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Save {
    version: u8,
    revision: u32,
    #[serde(default)]
    gold: u64,
    started: bool,
    muted: bool,
    clears: BTreeMap<String, u8>,
    fruits: BTreeSet<u8>,
    companions: BTreeSet<u8>,
    #[serde(default)]
    encounters: BTreeSet<u8>,
}

impl Default for Save {
    fn default() -> Self {
        Self {
            version: 3,
            revision: 0,
            gold: 0,
            started: false,
            muted: false,
            clears: BTreeMap::new(),
            fruits: [0].into_iter().collect(),
            companions: BTreeSet::new(),
            encounters: BTreeSet::new(),
        }
    }
}

impl Save {
    fn decode(raw: &str) -> Option<Self> {
        let mut save: Self = serde_json::from_str(raw).ok()?;
        if !slope_orchard_core::journal::migrate_clears(&mut save.version, &mut save.clears) {
            return None;
        }
        (save.fruits.contains(&0)
            && save.fruits.iter().all(|&i| i < 14)
            && save.companions.iter().all(|i| [14, 15].contains(i))
            && save.encounters.iter().all(|i| *i == 16)
            && save.clears.iter().all(|(k, hp)| {
                let reachable = LevelId::SPRING
                    .iter()
                    .position(|id| id.key() == k)
                    .is_some_and(|i| {
                        i == 0
                            || save.clears.contains_key(LevelId::SPRING[i - 1].key())
                            || (matches!(k.as_str(), "1-4" | "1-9")
                                && save.clears.contains_key("1-2"))
                    });
                reachable && (1..=5).contains(hp)
            }))
        .then_some(save)
    }

    fn settle_gold(&mut self, orchard: &mut slope_orchard_core::Orchard) -> bool {
        let earned = orchard.claim_result_gold();
        self.gold = self.gold.saturating_add(u64::from(earned));
        earned > 0
    }

    fn available(&self, stage: &str) -> bool {
        LevelId::SPRING
            .iter()
            .position(|id| id.key() == stage)
            .is_some_and(|i| {
                i == 0
                    || self.clears.contains_key(stage)
                    || self.clears.contains_key(LevelId::SPRING[i - 1].key())
            })
    }

    fn clear(&mut self, stage: &str, hp: u8) -> bool {
        if !self.available(stage) || !(1..=5).contains(&hp) {
            return false;
        }
        let best = self.clears.entry(stage.to_owned()).or_default();
        let improved = hp > *best;
        *best = (*best).max(hp);
        let recruited = match stage {
            "1-1" => self.companions.insert(14) | self.fruits.insert(1),
            "1-2" => self.fruits.insert(2),
            "1-3" => self.fruits.insert(3),
            "1-4" => self.companions.insert(15) | self.fruits.insert(3),
            _ => false,
        };
        improved || recruited
    }
}

#[derive(GodotClass, Default)]
#[class(base=RefCounted, init)]
struct OrchardJournal {
    state: Save,
}

#[godot_api]
impl OrchardJournal {
    #[func]
    fn entries(&self) -> GString {
        json!(catalog()).to_string().as_str().into()
    }

    #[func]
    fn encode(&self) -> GString {
        serde_json::to_string(&self.state).unwrap().as_str().into()
    }

    #[func]
    fn restore(&mut self, raw: GString) -> bool {
        let Some(candidate) = Save::decode(&raw.to_string()) else {
            return false;
        };
        if candidate.revision < self.state.revision {
            return false;
        }
        self.state = candidate;
        true
    }

    #[func]
    fn stage_open(&self, stage: GString) -> bool {
        self.state.available(&stage.to_string())
    }

    #[func]
    fn settle_gold(&mut self, mut bridge: Gd<super::OrchardBridge>) -> bool {
        let changed = self.state.settle_gold(&mut bridge.bind_mut().orchard);
        self.changed(changed)
    }
    #[func]
    fn record_clear(&mut self, stage: GString, hp: u8) -> bool {
        let changed = self.state.clear(&stage.to_string(), hp);
        self.changed(changed)
    }

    #[func]
    fn discover(&mut self, id: u8) -> bool {
        let changed = match id {
            4..=13 => self.state.fruits.insert(id),
            14..=15 => self.state.companions.insert(id),
            16 => self.state.encounters.insert(id),
            _ => false,
        };
        self.changed(changed)
    }

    #[func]
    fn begin_campaign(&mut self) -> bool {
        let changed = !self.state.started;
        self.state.started = true;
        self.changed(changed)
    }

    #[func]
    fn set_muted(&mut self, muted: bool) -> bool {
        let changed = self.state.muted != muted;
        self.state.muted = muted;
        self.changed(changed)
    }
}

impl OrchardJournal {
    fn changed(&mut self, changed: bool) -> bool {
        if changed {
            self.state.revision = self.state.revision.saturating_add(1);
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_matches_sprite_ids_and_recipes() {
        let entries = catalog();
        assert_eq!(entries.len(), 17);
        for (i, entry) in entries.iter().enumerate() {
            assert_eq!(entry["id"], i);
            assert!(entry["note"].as_str().unwrap().chars().count() <= 14);
            if (4..14).contains(&i) {
                let parents = entry["recipe"].as_array().unwrap();
                let [a, b] =
                    [0, 1].map(|j| FruitKind::SEEDS[parents[j].as_u64().unwrap() as usize]);
                assert_eq!(a.combine(b).unwrap() as usize, i);
            }
        }
    }

    #[test]
    fn campaign_keeps_best_and_requires_predecessor() {
        let mut save = Save::default();
        assert!(!save.clear("1-2", 4));
        assert!(save.clear("1-1", 3));
        assert!(!save.clear("1-1", 2));
        assert!(save.clear("1-1", 5));
        assert!(save.clear("1-2", 1) && save.available("1-3") && !save.available("1-9"));
        assert_eq!(save.clears["1-1"], 5);
        assert!(save.companions.contains(&14));
    }

    #[test]
    fn migrates_legacy_finale_without_clearing_new_stages() {
        let raw = r#"{"version":1,"revision":9,"started":true,"muted":true,"clears":{"t1":5,"t2":3,"t5":2},"fruits":[0,1,2,3,8,11],"companions":[14,15]}"#;
        let mut save = Save::decode(raw).unwrap();
        assert_eq!((save.version, save.revision, save.clears["1-9"]), (3, 9, 2));
        assert!(
            save.muted
                && save.fruits.contains(&11)
                && save.available("1-3")
                && save.available("1-10")
        );
        assert!(save.clear("1-3", 4) && save.available("1-10"));
        assert_eq!(
            Save::decode(&serde_json::to_string(&save).unwrap()).as_ref(),
            Some(&save)
        );
        let old = r#"{"version":2,"gold":213,"revision":18,"started":true,"muted":false,"clears":{"t1":5,"t2":4,"t3":3,"t4":2,"t5":1},"fruits":[0,1,2,3,8],"companions":[14,15]}"#;
        let migrated = Save::decode(old).unwrap();
        assert_eq!(migrated.gold, 213);
        for (i, key) in ["1-1", "1-2", "1-4", "1-9", "1-10"].iter().enumerate() {
            assert_eq!(migrated.clears[*key], 5 - i as u8);
        }
        assert!(!migrated.clears.contains_key("1-3"));
        let mut fresh = Save::default();
        fresh.clear("1-1", 4);
        fresh.clear("1-2", 3);
        assert!(!fresh.fruits.contains(&3) && !fresh.companions.contains(&15));
        assert!(
            fresh.clear("1-3", 1)
                && fresh.clear("1-4", 1)
                && fresh.fruits.contains(&3)
                && fresh.companions.contains(&15)
        );
    }

    #[test]
    fn settlement_persists_once_and_old_profiles_start_at_zero() {
        use slope_orchard_core::{LevelId, Orchard, Phase};
        let mut profile = serde_json::to_value(Save::default()).unwrap();
        profile.as_object_mut().unwrap().remove("gold");
        let mut save = Save::decode(&profile.to_string()).unwrap();
        assert_eq!(save.gold, 0);
        let mut run = Orchard::new(LevelId::T2, 0);
        run.stage_gold = 45;
        assert!(!save.settle_gold(&mut run));
        run.phase = Phase::Defeat;
        assert!(save.settle_gold(&mut run));
        assert!(!save.settle_gold(&mut run));
        assert_eq!((save.gold, run.result_gold_earned()), (22, 22));
        assert!(run.retry(true));
        run.stage_gold = 30;
        run.phase = Phase::Victory;
        assert!(save.settle_gold(&mut run));
        assert_eq!(
            Save::decode(&serde_json::to_string(&save).unwrap())
                .unwrap()
                .gold,
            52
        );
    }

    #[test]
    fn profile_round_trip_and_reject_invalid_data() {
        let mut save = Save::default();
        assert_eq!(save.fruits, [0].into_iter().collect());
        save.muted = true;
        save.fruits.insert(11);
        save.clear("1-1", 4);
        let raw = serde_json::to_string(&save).unwrap();
        assert_eq!(Save::decode(&raw), Some(save));
        assert!(Save::decode(&raw.replace("\"version\":3", "\"version\":4")).is_none());
        assert!(Save::decode(&raw.replace("\"1-1\":4", "\"bogus\":4")).is_none());
        assert!(Save::decode(&raw.replace("\"1-1\":4", "\"1-10\":4")).is_none());
        assert!(Save::decode("{").is_none());
    }
}
