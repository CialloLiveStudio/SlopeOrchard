#![recursion_limit = "256"]
mod journal;
use godot::prelude::*;
use serde_json::{json, Value};
use slope_orchard_core::{
    Body, FruitKind, HellhoundState, LevelId, Orchard, Phase, PlantSource, Point, SlotItem,
    VfxEvent, DT, HOME_RUN_COOLDOWN, SLOTS, TRELLIS_Y,
};

struct SlopeOrchardExtension;

#[gdextension]
unsafe impl ExtensionLibrary for SlopeOrchardExtension {}

#[derive(GodotClass)]
#[class(base=RefCounted, init)]
struct OrchardBridge {
    orchard: Orchard,
    debt: f64,
    replay: Option<slope_orchard_core::balance::Player>,
}

fn point(pos: Point) -> Value {
    json!([pos.x, pos.y])
}

fn item(value: Option<SlotItem>) -> Value {
    match value {
        Some(SlotItem::Fruit(fruit)) => json!({
            "type": "fruit",
            "kind": fruit.kind as u8, "name": fruit.kind.name(), "stage": fruit.stage() as u8, "scale": fruit.stage().scale(),
            "age": fruit.age, "hanging": fruit.hanging(),
            "growth": fruit.growth(),
            "giant_age": fruit.age.saturating_sub(fruit.growth_ticks()),
        }),
        Some(SlotItem::Chime { cooldown }) => json!({ "type": "chime", "cooldown": cooldown }),
        None => Value::Null,
    }
}

fn body_snapshot(body: &Body) -> Value {
    json!({
        "id": body.id, "kind": body.kind as u8, "stage": body.stage as u8,
        "scale": body.stage.scale(), "pos": point(body.pos), "velocity": point(body.velocity),
        "rolling": body.rolling, "bounces": body.bounces, "combo_bounces": body.combo_bounces,
        "home_run": body.home_run, "radius": body.radius(), "rotation": body.rotation,
        "passengers": body.passengers.iter().map(|m| json!({"id":m.id,"kind":m.kind as u8})).collect::<Vec<_>>(), "energy_ratio": body.energy_ratio, "near_shatter": body.near_shatter(),
    })
}

fn level_key(id: LevelId) -> &'static str {
    id.key()
}

fn hellhound_snapshot(orchard: &Orchard) -> Value {
    let sandbox_enabled =
        (orchard.level().id == LevelId::Sandbox).then_some(orchard.hound().is_some());
    let Some(dog) = orchard.hound() else {
        return json!({"present": false, "sandbox_enabled": sandbox_enabled});
    };
    let (mode, state, wild_hp, wild_max_hp, nap_ticks_left) = match dog.state {
        HellhoundState::Wild => (
            "wild",
            "wild",
            dog.tame_max - dog.tame_progress,
            dog.tame_max,
            0,
        ),
        HellhoundState::Tamed => ("companion", "tamed", 0, dog.tame_max, 0),
        HellhoundState::Patrolling => ("companion", "patrol", 0, 0, 0),
        HellhoundState::Zoomies => ("companion", "zoomies", 0, 0, 0),
        HellhoundState::Charging => ("companion", "charge", 0, 0, 0),
        HellhoundState::Dizzy { ticks_left } => ("companion", "nap", 0, 0, ticks_left),
    };
    let config = orchard.level().companion;
    json!({
        "present": true, "sandbox_enabled": sandbox_enabled,
        "mode": mode, "state": state, "pos": point(dog.pos), "facing_right": dog.facing_right,
        "zoom_cooldown": dog.zoom_cooldown, "stamina": dog.stamina, "max_stamina": config.map_or(0, |companion| companion.stamina),
        "wild_hp": wild_hp, "wild_max_hp": wild_max_hp, "tame_progress": dog.tame_progress, "tame_max": dog.tame_max,
        "nap_ticks_left": nap_ticks_left, "nap_seconds_left": nap_ticks_left as f32 * DT,
        "nap_seconds_total": config.map_or(0., |companion| companion.nap_ticks as f32 * DT),
    })
}

#[godot_api]
impl OrchardBridge {
    /// Drives ordinary player inputs for fixed-seed visual regression captures.
    #[func]
    fn advance_showcase(&mut self, ticks: u32) {
        use slope_orchard_core::balance::{Player, Strategy};
        let player = self
            .replay
            .get_or_insert_with(|| Player::new(Strategy::Skilled, 0));
        for _ in 0..ticks.min(120) {
            if self.orchard.phase != Phase::Battle {
                break;
            }
            player.inputs(&mut self.orchard);
            self.orchard.step();
        }
    }

    #[func]
    fn advance(&mut self, delta: f64) {
        if !delta.is_finite() || delta <= 0.0 {
            return;
        }
        const STEP: f64 = 1.0 / 120.0;
        self.debt += delta.min(0.25);
        while self.debt + 1e-10 >= STEP {
            self.orchard.step();
            self.debt -= STEP;
        }
    }

    #[func]
    fn set_card_drag_active(&mut self, active: bool) {
        self.orchard.set_card_drag_active(active);
    }
    #[func]
    fn plant_seed_card(&mut self, kind: i32, slot: i32) -> bool {
        FruitKind::SEEDS
            .get(kind as usize)
            .is_some_and(|&k| self.orchard.plant_seed_card(k, slot as usize))
    }
    #[func]
    fn graft_seed_card(&mut self, kind: i32, slot: i32) -> bool {
        FruitKind::SEEDS
            .get(kind as usize)
            .is_some_and(|&k| self.orchard.graft_seed_card(k, slot as usize))
    }
    #[func]
    fn use_shears(&mut self, slot: i32) -> bool {
        self.orchard.use_shears(slot as usize)
    }
    #[func]
    fn cut_fruit(&mut self, slot: i32) -> bool {
        self.orchard.cut_fruit(slot as usize)
    }

    #[func]
    fn cut_fruit_angled(&mut self, slot: i32, vx: f32) -> bool {
        self.orchard.cut_fruit_angled(slot as usize, vx)
    }

    #[func]
    fn click_cut(&mut self, x: f32, y: f32) -> bool {
        self.orchard.click_cut(Point::new(x, y))
    }

    #[func]
    fn slash_cut(&mut self, from: Vector2, to: Vector2, vx: f32) -> i32 {
        self.orchard
            .slash_cut(Point::new(from.x, from.y), Point::new(to.x, to.y), vx) as i32
    }

    #[func]
    fn trigger_home_run(&mut self, target_x: f32, target_y: f32) -> bool {
        self.orchard
            .trigger_home_run(Point::new(target_x, target_y))
    }

    #[func]
    fn swap_plants(&mut self, from: i32, to: i32) -> bool {
        self.orchard.swap_plants(from as usize, to as usize)
    }

    #[func]
    fn start_battle(&mut self) -> bool {
        self.orchard.start_battle()
    }

    #[func]
    fn retry(&mut self, direct: bool) -> bool {
        let accepted = self.orchard.retry(direct);
        if accepted {
            self.debt = 0.;
        }
        accepted
    }

    #[func]
    fn remove_plant(&mut self, slot: i32) -> bool {
        self.orchard.remove_plant(slot as usize)
    }

    #[func]
    fn graft_plants(&mut self, from: i32, to: i32) -> bool {
        self.orchard.graft_plants(from as usize, to as usize)
    }

    #[func]
    fn preview_graft(&self, from: i32, to: i32, seed: bool) -> GString {
        let source = if seed {
            FruitKind::SEEDS
                .get(from as usize)
                .copied()
                .map(PlantSource::Seed)
        } else {
            Some(PlantSource::Slot(from as usize))
        };
        let recipe = source.and_then(|s| self.orchard.preview_graft(s, to as usize));
        json!(recipe.map(|k| json!({"kind":k as u8,"name":k.name()})))
            .to_string()
            .as_str()
            .into()
    }

    #[func]
    fn drop_seed(&mut self, seed: i32, to: i32) -> bool {
        FruitKind::SEEDS
            .get(seed as usize)
            .is_some_and(|&k| self.orchard.drop_seed(k, to as usize))
    }

    #[func]
    fn split_or_clear(&mut self, slot: i32) -> bool {
        self.orchard.split_or_clear(slot as usize)
    }

    #[func]
    fn equip_plant(&mut self, slot: i32, kind: i32) -> bool {
        FruitKind::SEEDS
            .get(kind as usize)
            .is_some_and(|&k| self.orchard.equip_plant(slot as usize, k))
    }

    #[func]
    fn equip_chime(&mut self, slot: i32) -> bool {
        self.orchard.equip_chime(slot as usize)
    }

    #[func]
    fn next_level(&mut self) -> bool {
        let advanced = self.orchard.next_level();
        if advanced {
            self.debt = 0.0;
        }
        advanced
    }

    #[func]
    fn start_level(&mut self, id: GString) -> bool {
        self.start_campaign_level(id, self.orchard.campaign_alchemy_unlocked())
    }

    #[func]
    fn start_campaign_level(&mut self, id: GString, alchemy: bool) -> bool {
        let id = match id.to_string().as_str() {
            "t1" => LevelId::T1,
            "t2" => LevelId::T2,
            "t3" => LevelId::T3,
            "t4" => LevelId::T4,
            "t5" => LevelId::T5,
            "sandbox" => LevelId::Sandbox,
            key => match LevelId::SPRING.into_iter().find(|id| id.key() == key) {
                Some(id) => id,
                None => return false,
            },
        };
        self.replay = None;
        self.orchard = Orchard::with_progress(id, 0, alchemy);
        self.debt = 0.0;
        true
    }

    #[func]
    fn reset_run(&mut self) {
        self.orchard = Orchard::with_progress(
            self.orchard.level().id,
            0,
            self.orchard.campaign_alchemy_unlocked(),
        );
        self.debt = 0.0;
    }

    #[func]
    fn start_sandbox(&mut self) {
        self.orchard.sandbox();
        self.debt = 0.0;
    }

    #[func]
    fn plant_card(&mut self, id: u32, slot: i32) -> bool {
        self.orchard.plant_card(id, slot as usize)
    }

    #[func]
    fn preview_card(&self, id: u32, slot: i32) -> GString {
        json!(self
            .orchard
            .card_recipe(id, slot as usize)
            .map(|k| json!({"kind":k as u8,"name":k.name()})))
        .to_string()
        .as_str()
        .into()
    }

    #[func]
    fn set_hellhound(&mut self, enabled: bool) -> bool {
        self.orchard.set_hellhound(enabled)
    }

    #[func]
    fn set_lulucy(&mut self, enabled: bool) -> bool {
        self.orchard.set_lulucy(enabled)
    }

    #[func]
    fn snapshot(&self) -> GString {
        let orchard = &self.orchard;
        let level = orchard.level();
        let state = orchard.snapshot();
        let bodies: Vec<_> = orchard.bodies.iter().map(body_snapshot).collect();
        let barricades: Vec<_> = orchard
            .barricades
            .iter()
            .map(|barrier| {
                json!({
                    "body": body_snapshot(barrier.body()), "hits_left": barrier.hits_left,
                    "age": barrier.age, "rotting": barrier.rotting(),
                })
            })
            .collect();
        let juice_zones: Vec<_> = orchard
            .juice_zones
            .iter()
            .map(|zone| {
                json!({
                    "kind": zone.kind as u8, "left": zone.left, "right": zone.right, "ticks_left": zone.ticks_left,
                })
            })
            .collect();
        let monsters: Vec<_> = orchard
            .monsters
            .iter()
            .map(|monster| {
                json!({
                    "id": monster.id, "kind": monster.kind as u8, "hp": monster.hp, "fragile": monster.fragile,
                    "flying":monster.flying, "crouch":monster.crouch, "gnawing":monster.gnawing, "hungry":monster.hungry, "dizzy":monster.dizzy, "max_hp": monster.kind.hp(), "lid_hp": monster.lid_hp, "pos": point(monster.pos),
                })
            })
            .collect();
        let mut preview = Vec::new();
        for kind in level
            .waves
            .iter()
            .flat_map(|w| w.spawns)
            .flat_map(|g| g.pattern)
        {
            if !preview.contains(&(*kind as u8)) {
                preview.push(*kind as u8);
            }
        }
        json!({
            "seed_cards": state.seed_cards.map(|c|json!({"kind":c.kind as u8,"unlocked":c.unlocked,"cooldown_rem":c.cooldown_rem,"cooldown_max":c.cooldown_max,"ready":c.ready})),
            "shears_enabled":state.shears_enabled, "shears_cooldown":state.shears_cooldown,
            "hybrid_craft_enabled":state.hybrid_craft_enabled,"inspiration":state.inspiration,"cores":state.cores,
            "card_drag_active":state.card_drag_active,"basket_enabled":state.basket_enabled,"basket_pos":point(state.basket_pos),"basket_radius":slope_orchard_core::BASKET_RADIUS,
            "stage_gold":state.stage_gold,"result_gold_earned":state.result_gold_earned,
            "stage": match state.phase {
                Phase::Prep => "Prep", Phase::Battle | Phase::Reinforcement => "Battle",
                Phase::Victory | Phase::Defeat => "Result", Phase::Sandbox => "Sandbox",
            },
            "preview": preview, "can_configure": orchard.can_configure(),
            "plant_limit": orchard.plant_limit(), "next_level": level.next_level().map(level_key),
            "available_plants": orchard.available_plants().iter().map(|k| *k as u8).collect::<Vec<_>>(),
            "grafting": orchard.grafting_unlocked(), "lulucy": orchard.master() == Some(slope_orchard_core::Master::Lulucy),
             "master":orchard.master().map(|m| match m {slope_orchard_core::Master::Hellhound => "Hellhound", slope_orchard_core::Master::Lulucy => "Lulucy"}),
            "stage_mode":if orchard.conveyor() {"Conveyor"} else {"StandardPrep"},
            "companion_slots": usize::from(level.companion.is_some()), "can_select_master": orchard.can_select_master(),
            "can_deploy_lulucy": orchard.can_deploy_lulucy(), "conveyor": orchard.conveyor(),
            "cauldron": (level.id == LevelId::T3).then(||json!({"pos":point(slope_orchard_core::CAULDRON),"fill":orchard.cauldron_fill,"brew_ticks":orchard.brew_ticks})),
            "cards":orchard.cards.iter().map(|c|json!({"id":c.id,"kind":c.kind as u8,"age":c.age,"shears":c.shears})).collect::<Vec<_>>(),
            "level_id": level_key(state.level), "level_name": level.display_name,
            "huge_wave_banner_ticks": orchard.huge_wave_banner_ticks(), "wave": state.wave, "wave_count": level.waves.len(),
            "phase": state.phase as u8, "unlocked_slots": state.unlocked_slots,
            "hellhound": hellhound_snapshot(orchard), "companion_unlocked": state.companion_unlocked,
            "protagonist": {
                "hp": orchard.protagonist.hp, "pos": point(orchard.protagonist.position()),
                "home_run_cooldown": orchard.protagonist.home_run_cooldown,
                "home_run_charge": 1.0 - orchard.protagonist.home_run_cooldown as f32 / HOME_RUN_COOLDOWN as f32,
                "digestion_cooldown": orchard.protagonist.digestion_cooldown,
                "invulnerability_ticks": orchard.protagonist.invulnerability_ticks,
                "hit_flash": orchard.protagonist.hit_flash,
            },
            "slots": state.slots.map(|slot| item(slot.item)),
            "slot_geometry": state.slots.map(|slot| json!({
                "vine_hp":slot.vine_hp,"vine_max_hp":slot.vine_max_hp,"is_being_gnawed":slot.is_being_gnawed,
                "hook": point(slot.hook), "fruit_center": point(slot.fruit_center),
                "sway_angle": slot.sway_angle, "sway_angular_vel": slot.sway_angular_vel,
                "cut_radius": slot.cut_radius,
            })),
            "slot_x": SLOTS, "trellis_y": TRELLIS_Y,
            "reserve": orchard.reserve.iter().map(|&spare| item(Some(spare))).collect::<Vec<_>>(),
            "baits": orchard.baits.iter().map(|b| json!({"pos":point(b.pos),"radius":b.radius,"bites":b.bites,"scale":b.stage.scale()})).collect::<Vec<_>>(),
            "bodies": bodies, "monsters": monsters, "barricades": barricades, "juice_zones": juice_zones,
        })
        .to_string()
        .as_str()
        .into()
    }

    #[func]
    fn drain_events(&mut self) -> GString {
        self.take_events()
    }

    #[func]
    fn take_events(&mut self) -> GString {
        let events: Vec<_> = self
            .orchard
            .events
            .drain(..)
            .map(|event| match event {
                VfxEvent::CauldronFeed(p, s, gain, bat) => {
                    json!(["brew", point(p), s as u8, gain, bat])
                }
                VfxEvent::Basket(p, s, g) => json!(["basket", point(p), s as u8, g]),
                VfxEvent::VineWithered(p) => json!(["vine_withered", point(p)]),
                VfxEvent::VineSheared(p) => json!(["vine_sheared", point(p)]),
                VfxEvent::CauldronFull(p) => json!(["capture", point(p)]),
                VfxEvent::FrogJump(p) => json!(["croak", point(p)]),
                VfxEvent::BeeDown(p) => json!(["bee_down", point(p)]),
                VfxEvent::FruitRuined(p, k) => json!(["ruined", point(p), k as u8]),
                VfxEvent::HeavyHoof(p) => json!(["hoof", point(p)]),
                VfxEvent::ShearsArrived => json!(["shears_card", [0, 0]]),
                VfxEvent::CardArrived(k) => json!(["card", [0, 0], k as u8]),
                VfxEvent::Synthesis(p, fruit) => json!(["synthesis", point(p), fruit as u8]),
                VfxEvent::StickyRoll(p) => json!(["sticky_roll", point(p)]),
                VfxEvent::StickyCatch(p) => json!(["sticky_catch", point(p)]),
                VfxEvent::BubbleSwallow(p) => json!(["bubble_swallow", point(p)]),
                VfxEvent::CandyLand(p) => json!(["candy_land", point(p)]),
                VfxEvent::Pop(p) => json!(["pop", point(p)]),
                VfxEvent::Quake(p, r) => json!(["quake", point(p), r]),
                VfxEvent::CandyBite(p) => json!(["candy_bite", point(p)]),
                VfxEvent::AppleRain(p) => json!(["apple_rain", point(p)]),
                VfxEvent::FruitCut(pos, kind, vx) => {
                    json!(["cut", point(pos), kind as u8, vx])
                }
                VfxEvent::GreenCut(pos, kind, vx) => {
                    json!(["green_cut", point(pos), kind as u8, vx])
                }
                VfxEvent::FruitShatter(pos, kind, stage) => {
                    json!(["shatter", point(pos), kind as u8, stage as u8])
                }
                VfxEvent::GreenSplat(pos, kind) => {
                    json!(["green_splat", point(pos), kind as u8])
                }
                VfxEvent::MonsterHit(pos, damage, giant) => {
                    json!(["hit", point(pos), damage, giant])
                }
                VfxEvent::MonsterDie(pos) => json!(["die", point(pos)]),
                VfxEvent::MelonBounce(pos) => json!(["bounce", point(pos)]),
                VfxEvent::TrellisKnock(pos) => json!(["knock", point(pos)]),
                VfxEvent::ChimeRing(pos) => {
                    json!(["ring", point(pos), slope_orchard_core::SONIC_RADIUS])
                }
                VfxEvent::PumpkinBowl(pos) => json!(["bowl", point(pos)]),
                VfxEvent::BarricadeBite(pos) => json!(["bite", point(pos)]),
                VfxEvent::PumpkinRot(pos) => json!(["rot", point(pos)]),
                VfxEvent::ChiefHit(pos) => json!(["chief_hit", point(pos)]),
                VfxEvent::ChiefHeal(pos) => json!(["heal", point(pos)]),
                VfxEvent::ChiefBonk(pos) => json!(["bonk", point(pos)]),
                VfxEvent::HomeRunDash { from, target } => {
                    json!(["home_run", point(target), point(from)])
                }
                VfxEvent::ShieldLidDent(pos, hp) => json!(["shield_lid_dent", point(pos), hp]),
                VfxEvent::ShieldLidBreak(pos) => json!(["shield_lid_break", point(pos)]),
                VfxEvent::ShieldRebound(pos) => json!(["shield", point(pos)]),
                VfxEvent::MelonCombo {
                    pos,
                    kind,
                    combo_bounces,
                    monster_hit,
                } => {
                    json!([
                        "combo_bounces",
                        point(pos),
                        combo_bounces,
                        monster_hit,
                        kind as u8
                    ])
                }
                VfxEvent::TameProgress(pos, progress, max) => {
                    json!(["tame_progress", point(pos), max - progress, max])
                }
                VfxEvent::WildPant(pos) => json!(["wild_pant", point(pos)]),
                VfxEvent::WildMunch(pos, stage) => json!(["wild_munch", point(pos), stage as u8]),
                VfxEvent::WildDizzy(pos, stage) => json!(["wild_dizzy", point(pos), stage as u8]),
                VfxEvent::WildSour(pos) => json!(["wild_sour", point(pos)]),
                VfxEvent::Tamed(pos) => json!(["tamed", point(pos)]),
                VfxEvent::HellhoundCharge(pos) => json!(["hellhound_charge", point(pos)]),
                VfxEvent::HoundShove(pos) => json!(["shove", point(pos)]),
                VfxEvent::Zoomies(from, to) => json!(["zoomies", point(from), point(to)]),
                VfxEvent::MelonHeader(pos) => json!(["header", point(pos)]),
                VfxEvent::OilCast(pos) => json!(["oil", point(pos)]),
                VfxEvent::FragileBurst(pos) => json!(["fragile", point(pos)]),
                VfxEvent::ShellCrack(pos) => json!(["shell", point(pos)]),
                VfxEvent::HellhoundDizzy(pos) => json!(["hellhound_nap", point(pos)]),
                VfxEvent::HellhoundRevived(pos) => json!(["hellhound_revived", point(pos)]),
            })
            .collect();
        serde_json::to_string(&events)
            .expect("finite orchard events")
            .as_str()
            .into()
    }
}
