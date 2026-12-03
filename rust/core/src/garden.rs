use super::*;

pub const BASKET: Point = Point { x: 100., y: 116. };
pub const BASKET_RADIUS: f32 = 15. * 1.15;

#[derive(Clone, Copy, Debug)]
pub struct SeedCard {
    pub kind: FruitKind,
    pub unlocked: bool,
    pub cooldown_rem: f32,
    pub cooldown_max: f32,
    pub ready: bool,
}

pub(super) enum Trick {
    Chime,
    Bat,
    Combo,
    Zoom,
    Oil,
}

impl Orchard {
    pub fn garden_enabled(&self) -> bool {
        matches!(
            self.level.id,
            LevelId::T2 | LevelId::T3 | LevelId::T4 | LevelId::Sandbox
        )
    }
    pub fn hybrid_craft_enabled(&self) -> bool {
        self.garden_enabled() && self.grafting_unlocked()
    }
    pub fn basket_enabled(&self) -> bool {
        matches!(
            self.level.id,
            LevelId::T2 | LevelId::T3 | LevelId::T4 | LevelId::T5
        )
    }
    pub fn result_gold_earned(&self) -> u32 {
        match self.phase {
            Phase::Victory => self.stage_gold,
            Phase::Defeat => self.stage_gold / 2,
            _ => 0,
        }
    }
    /// Transfers a finished run's payout once. The displayed result stays stable.
    pub fn claim_result_gold(&mut self) -> u32 {
        if self.gold_settled || !matches!(self.phase, Phase::Victory | Phase::Defeat) {
            return 0;
        }
        self.gold_settled = true;
        self.result_gold_earned()
    }
    pub fn seed_cards(&self) -> [SeedCard; 4] {
        FruitKind::SEEDS.map(|kind| {
            let index = kind as usize;
            let unlocked = self.garden_enabled() && self.available_plants().contains(&kind);
            SeedCard {
                kind,
                unlocked,
                cooldown_rem: self.seed_cd[index] as f32 / 120.,
                cooldown_max: if self.level.id == LevelId::Sandbox {
                    0.
                } else {
                    [5., 8., 12., 7.][index]
                },
                ready: unlocked && self.seed_cd[index] == 0,
            }
        })
    }
    pub fn shears_cooldown(&self) -> f32 {
        self.shears_cd as f32 / 120.
    }
    pub fn set_card_drag_active(&mut self, active: bool) {
        self.card_drag_active = active && self.active() && self.garden_enabled();
    }
    fn ready_card(&self, kind: FruitKind) -> Option<SeedCard> {
        self.seed_cards()
            .get(kind as usize)
            .copied()
            .filter(|c| self.active() && c.ready)
    }
    fn plant(&mut self, card: SeedCard, slot: usize, fruit: Fruit) {
        self.slots[slot] = Some(SlotItem::Fruit(fruit));
        self.vine_hp[slot] = 100.;
        self.heal_delay[slot] = 0;
        self.seed_cd[card.kind as usize] = (card.cooldown_max * 120.) as u32;
        self.card_drag_active = false;
    }
    pub fn plant_seed_card(&mut self, kind: FruitKind, slot: usize) -> bool {
        let Some(card) = self.ready_card(kind) else {
            return false;
        };
        if !matches!(self.slots.get(slot), Some(None)) {
            return false;
        }
        self.plant(card, slot, Fruit::planted(kind));
        true
    }
    pub fn preview_seed_graft(&self, kind: FruitKind, slot: usize) -> Option<FruitKind> {
        if !self.hybrid_craft_enabled() || !self.available_plants().contains(&kind) {
            return None;
        }
        let SlotItem::Fruit(fruit) = (*self.slots.get(slot)?)? else {
            return None;
        };
        fruit.kind.combine(kind)
    }
    pub fn graft_seed_card(&mut self, kind: FruitKind, slot: usize) -> bool {
        let Some(card) = self.ready_card(kind) else {
            return false;
        };
        let Some(recipe) = self.preview_seed_graft(kind, slot) else {
            return false;
        };
        let Some(SlotItem::Fruit(old)) = self.slots[slot] else {
            return false;
        };
        if self.phase != Phase::Sandbox {
            if self.inspiration < 100. {
                return false;
            }
            self.inspiration -= 100.;
        }
        let age = (2. * old.growth().min(0.5) * recipe.mature_ticks() as f32).round() as u32;
        self.plant(
            card,
            slot,
            Fruit {
                first_crop: false,
                kind: recipe,
                age,
            },
        );
        self.events.push_back(VfxEvent::Synthesis(
            self.slot_snapshot(slot).fruit_center,
            recipe,
        ));
        true
    }
    pub fn use_shears(&mut self, slot: usize) -> bool {
        if !self.garden_enabled()
            || !self.active()
            || self.shears_cd > 0
            || !matches!(self.slots.get(slot), Some(Some(SlotItem::Fruit(_))))
        {
            return false;
        }
        self.slots[slot] = None;
        self.events
            .push_back(VfxEvent::VineSheared(self.slot_snapshot(slot).fruit_center));
        self.shears_cd = if self.phase == Phase::Sandbox { 0 } else { 180 };
        self.card_drag_active = false;
        true
    }
    pub(super) fn charge(&mut self, amount: f32) {
        self.inspiration = (self.inspiration + amount).min(200.);
    }
    pub(super) fn trick(&mut self, trick: Trick) {
        let i = trick as usize;
        if self.hybrid_craft_enabled() && self.trick_cd[i] == 0 {
            self.charge([10., 12., 8., 15., 10.][i]);
            self.trick_cd[i] = 48;
        }
    }
    pub(super) fn fruit_contact(&mut self, body: &mut Body, id: u32) {
        if body.home_run {
            self.trick(Trick::Bat);
        }
        if !body.contacts.contains(&id) {
            body.contacts.push(id);
            if body.contacts.len() >= 2 {
                self.trick(Trick::Combo);
            }
        }
    }
    pub(super) fn tick_garden(&mut self) {
        for timer in self
            .seed_cd
            .iter_mut()
            .chain(&mut self.trick_cd)
            .chain([&mut self.shears_cd])
        {
            *timer = timer.saturating_sub(1);
        }
        if self.hybrid_craft_enabled() {
            self.charge(1.8 * DT);
        }
    }
    pub(super) fn update_vine_health(&mut self) {
        let mut bites = [0u16; 6];
        for m in &self.monsters {
            if let Some(i) = m.gnawing.filter(|_| m.flying && m.hp > 0) {
                bites[i] += 1;
            }
        }
        for (i, count) in bites.into_iter().enumerate() {
            if !matches!(self.slots[i], Some(SlotItem::Fruit(_))) {
                continue;
            }
            if count > 0 {
                self.heal_delay[i] = 240;
                self.vine_hp[i] -= count as f32 * (100. / 7.5) * DT;
                if self.vine_hp[i] <= 0.001 {
                    self.slots[i] = None;
                    for bee in self.monsters.iter_mut().filter(|m| m.gnawing == Some(i)) {
                        bee.spoiled = 1;
                        bee.gnawing = None;
                    }
                    self.events
                        .push_back(VfxEvent::VineWithered(self.slot_snapshot(i).fruit_center));
                }
            } else if self.heal_delay[i] > 0 {
                self.heal_delay[i] -= 1;
            } else {
                self.vine_hp[i] = (self.vine_hp[i] + 15. * DT).min(100.);
            }
        }
    }
    pub(super) fn catch_basket(&mut self, body: &mut Body, old: Point) -> bool {
        if !self.basket_enabled()
            || !(body.harvested || body.home_run)
            || body.velocity.x >= 0.
            || !BASKET.within_segment(old, body.pos, BASKET_RADIUS)
        {
            return false;
        }
        let gold = match (body.stage, body.premium) {
            (Stage::Small, _) => 0,
            (Stage::Mature, false) => 10,
            (Stage::Mature, true) => 15,
            (Stage::Giant, false) => 30,
            (Stage::Giant, true) => 45,
        };
        self.events
            .push_back(VfxEvent::Basket(BASKET, body.stage, gold));
        if gold == 0 {
            body.velocity = Point::new(55., -95.);
            return false;
        }
        if !body.passengers.is_empty() {
            self.pop_toy(body);
        }
        self.stage_gold += gold;
        true
    }
}
