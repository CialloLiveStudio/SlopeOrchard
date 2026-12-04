use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Master {
    Hellhound,
    Lulucy,
}

pub const CAULDRON: Point = Point { x: 228., y: 166. };
pub const SONIC_RADIUS: f32 = 116.;

#[derive(Debug, Clone, Copy)]
pub struct ConveyorCard {
    pub id: u32,
    pub kind: FruitKind,
    pub age: u32,
    pub shears: bool,
}

use FruitKind::*;
const DISPATCH: [FruitKind; 16] = [
    RedApple,
    Pinball,
    BowlingPumpkin,
    Quake,
    BounceMelon,
    SlimeBerry,
    Bubble,
    CrownMelon,
    Pinata,
    TwinApple,
    ArmoredPumpkin,
    Katamari,
    Candy,
    MegaBerry,
    RedApple,
    Pinball,
];

impl Orchard {
    pub fn master(&self) -> Option<Master> {
        self.master
    }
    pub fn hound(&self) -> Option<Hellhound> {
        self.hellhound
    }
    pub fn can_select_master(&self) -> bool {
        matches!(self.phase, Phase::Prep | Phase::Sandbox)
    }
    pub fn can_deploy_lulucy(&self) -> bool {
        (self.alchemy || self.level.id == LevelId::Sandbox)
            && (self.level.id.late() || self.level.id == LevelId::Sandbox)
    }
    pub fn available_plants(&self) -> &'static [FruitKind] {
        if self.grafting_unlocked() {
            &FruitKind::SEEDS
        } else {
            self.level.available_plants
        }
    }
    pub fn conveyor(&self) -> bool {
        self.level.mode == StageMode::Conveyor
    }

    pub(super) fn dispatch_card(&mut self) {
        if !self.conveyor() {
            return;
        }
        for c in &mut self.cards {
            c.age = c.age.saturating_add(1);
        }
        if self.cards.len() >= 6 {
            return;
        }
        if self.dispatch_tick > 0 {
            self.dispatch_tick -= 1;
            return;
        }
        let id = self.dispatch_count;
        let kind = if self.level.id == LevelId::Bowling {
            [BowlingPumpkin, Pinata, Katamari, ArmoredPumpkin][id as usize % 4]
        } else {
            DISPATCH[(id as usize + (self.wave - 1) * 3) % DISPATCH.len()]
        };
        let shears = id % 19 == 18 && !self.cards.iter().any(|card| card.shears);
        self.cards.push(ConveyorCard {
            id,
            kind,
            age: 0,
            shears,
        });
        self.events.push_back(if shears {
            VfxEvent::ShearsArrived
        } else {
            VfxEvent::CardArrived(kind)
        });
        self.dispatch_count += 1;
        self.dispatch_tick = 107;
    }

    pub fn card_recipe(&self, id: u32, slot: usize) -> Option<FruitKind> {
        let card = self.cards.iter().find(|c| c.id == id)?;
        let SlotItem::Fruit(fruit) = (*self.slots.get(slot)?)? else {
            return None;
        };
        if card.shears || !self.alchemy {
            return None;
        }
        fruit.kind.combine(card.kind)
    }
    pub fn plant_card(&mut self, id: u32, slot: usize) -> bool {
        if !self.conveyor() || self.phase != Phase::Battle || slot >= SLOTS.len() {
            return false;
        }
        let Some(i) = self.cards.iter().position(|c| c.id == id) else {
            return false;
        };
        if self.cards[i].shears {
            if !matches!(self.slots[slot], Some(SlotItem::Fruit(_))) {
                return false;
            }
            self.slots[slot] = None;
            self.cards.remove(i);
            self.events
                .push_back(VfxEvent::VineSheared(self.slot_snapshot(slot).fruit_center));
            return true;
        }
        let kind = if self.slots[slot].is_none() {
            self.cards[i].kind
        } else if let Some(recipe) = self.card_recipe(id, slot) {
            self.events.push_back(VfxEvent::Synthesis(
                self.slot_snapshot(slot).fruit_center,
                recipe,
            ));
            recipe
        } else {
            return false;
        };
        self.cards.remove(i);
        self.slots[slot] = Some(if self.slots[slot].is_none() {
            SlotItem::Fruit(Fruit::planted(kind))
        } else {
            kind.into()
        });
        self.vine_hp[slot] = 100.;
        self.heal_delay[slot] = 0;
        self.vines[slot].impulse(1.);
        true
    }

    pub(super) fn catch_in_cauldron(&mut self, body: &mut Body, old: Point) -> bool {
        if self.level.id != LevelId::T3
            || !(body.harvested || body.home_run)
            || body.rolling
            || old.y > CAULDRON.y
            || body.pos.y < CAULDRON.y
            || body.pos.y <= old.y
        {
            return false;
        }
        let x = old.x + (body.pos.x - old.x) * (CAULDRON.y - old.y) / (body.pos.y - old.y);
        if (x - CAULDRON.x).abs() > 18. {
            return false;
        }
        if self.brew_ticks > 0 {
            body.home_run = false;
            body.basket_return = false;
            body.pos.y = CAULDRON.y - 1.;
            body.velocity.y = -55.;
            body.velocity.x = if x < CAULDRON.x { -65. } else { 65. };
            return false;
        }
        let berry = body.kind == SlimeBerry;
        let base = match body.stage {
            Stage::Small => 0,
            Stage::Mature if berry => 14,
            Stage::Mature => 10,
            Stage::Giant if berry => 26,
            Stage::Giant => 20,
        };
        let bonus = base > 0 && body.home_run;
        let gain = base + if bonus { 5 } else { 0 };
        if base > 0 {
            self.brew_ticks = 300;
        }
        if body.home_run {
            self.trick(Trick::Bat);
        }
        self.cauldron_fill = (self.cauldron_fill + gain).min(100);
        self.events
            .push_back(VfxEvent::CauldronFeed(CAULDRON, body.stage, gain, bonus));
        if !body.passengers.is_empty() {
            self.pop_toy(body);
        }
        if self.cauldron_fill == 100 {
            self.alchemy = true;
            self.phase = Phase::Victory;
            self.events.push_back(VfxEvent::CauldronFull(CAULDRON));
        }
        true
    }

    pub(super) fn advance_sonic_waves(&mut self) {
        const TRAVEL_TICKS: u8 = 60;
        self.sonic_waves.retain_mut(|(origin, age)| {
            *age += 1;
            let radius = SONIC_RADIUS * f32::from(*age) / f32::from(TRAVEL_TICKS);
            for bee in self
                .monsters
                .iter_mut()
                .filter(|m| m.flying && m.pos.distance_squared(*origin) <= radius * radius)
            {
                bee.knock_down(&mut self.events);
            }
            *age < TRAVEL_TICKS
        });
    }
    pub(super) fn strike_chimes(&mut self, from: Point, to: Point) -> bool {
        for i in 0..SLOTS.len() {
            if matches!(self.slots[i], Some(SlotItem::Chime { cooldown: 0 }))
                && self
                    .slot_snapshot(i)
                    .fruit_center
                    .within_segment(from, to, 10.)
            {
                self.ring(i);
                return true;
            }
        }
        false
    }
}

impl Monster {
    pub(super) fn avoids_roll(&self, body: &Body) -> bool {
        body.rolling
            && (self.flying
                || (self.kind == MonsterKind::JumpFrog && self.lift > 12. && self.dizzy == 0))
    }
    pub(super) fn knock_down(&mut self, events: &mut VecDeque<VfxEvent>) {
        if self.flying {
            self.flying = false;
            self.gnawing = None;
            self.lift = (ground(self.pos.x) - self.kind.radius() - self.pos.y).max(0.);
            self.vertical_speed = -85.;
            self.dizzy = 240;
            events.push_back(VfxEvent::BeeDown(self.pos));
        }
    }
    pub(super) fn dodge_roll(&mut self, bodies: &[Body], events: &mut VecDeque<VfxEvent>) -> bool {
        if self.crouch == 0 {
            let danger = bodies.iter().any(|b| {
                let gap = self.pos.x - b.pos.x;
                b.rolling
                    && matches!(b.kind, BowlingPumpkin | ArmoredPumpkin | Katamari)
                    && gap >= 0.
                    && gap < 18. + 0.47 * b.velocity.x.max(0.)
            });
            if !danger && self.stride % 290 != 0 {
                return false;
            }
            self.crouch = 13;
        }
        self.crouch -= 1;
        if self.crouch == 0 {
            self.vertical_speed = 247.;
            self.knockback = -104.;
            events.push_back(VfxEvent::FrogJump(self.pos));
        }
        true
    }

    pub(super) fn fly(
        &mut self,
        slots: &mut [Option<SlotItem>; SLOTS.len()],
        events: &mut VecDeque<VfxEvent>,
    ) {
        let target = if self.spoiled == 0 {
            slots
                .iter()
                .enumerate()
                .filter(|(_, s)| matches!(s, Some(SlotItem::Fruit(_))))
                .min_by(|(a, _), (b, _)| {
                    (SLOTS[*a] - self.pos.x)
                        .abs()
                        .total_cmp(&(SLOTS[*b] - self.pos.x).abs())
                })
                .map(|(i, _)| i)
        } else {
            None
        };
        let x = target.map_or(CHIEF_X, |i| SLOTS[i] + 7.);
        let dx = x - self.pos.x;
        let flight_step = 43. * 0.88 * DT;
        self.pos.x += dx.clamp(-flight_step, flight_step);
        let y = if target.is_some() {
            TRELLIS_Y + 4. + (self.stride as f32 * 0.11).sin() * 2.
        } else {
            ground(CHIEF_X) - 9.
        };
        self.pos.y += (y - self.pos.y).clamp(-50. * DT, 50. * DT);
        self.gnawing = target.filter(|_| dx.abs() < 3.);
        if let Some(i) = self.gnawing {
            if let Some(SlotItem::Fruit(f)) = &mut slots[i] {
                if self.bite_cooldown == 0 {
                    self.bite_cooldown = 36;
                    f.age = f.age.saturating_sub(120);
                    if f.age == 0 {
                        events.push_back(VfxEvent::FruitRuined(
                            Point::new(SLOTS[i], TRELLIS_Y),
                            f.kind,
                        ));
                    }
                }
            }
        }
    }
}
