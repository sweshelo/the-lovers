//! 効果の命令。TS 版の `src/game-data/effects/engine/effect` に相当する。

use crate::agent::{Flow, Stop};
use crate::db::{Info, Kind};
use crate::game::{Cause, Game, Ref, Stack};
use crate::state::*;

impl Game<'_> {
    pub fn child<'s>(
        &mut self,
        parent: &'s mut Stack,
        event: Event,
        source: Ref,
        target: Ref,
    ) -> &'s mut Stack {
        let child = self.stack(event, source, target);
        parent.children.push(child);
        parent.children.last_mut().unwrap()
    }

    /// デッキの上から 1 枚引く。デッキ切れなら、捨札と消滅を破棄して山札を作り直す
    pub fn draw(&mut self, player: u8) -> Option<u8> {
        if self.player(player).deck.is_empty() {
            self.rebuild_deck(player);
        }
        if self.player(player).hand.len() >= MAX_HAND {
            return None;
        }
        let uid = self.player_mut(player).deck.remove(0);
        self.state.put(uid, Zone::Hand);
        Some(uid)
    }

    fn rebuild_deck(&mut self, player: u8) {
        let Player { trash, delete, .. } = *self.player(player);
        for uid in trash.into_iter().chain(delete) {
            self.state.take(uid);
        }
        for catalog in self.state.library[player as usize] {
            let uid = self.state.create(self.db, player, catalog);
            self.state.put(uid, Zone::Deck);
        }
        let deck = self.shuffled(self.player(player).deck);
        self.player_mut(player).deck = deck;
    }

    /// Effect.move
    pub fn relocate(&mut self, stack: &mut Stack, source: u8, uid: u8, to: Zone) -> Flow {
        let from = self.card(uid).zone;
        if from == Zone::Nowhere || from == to {
            return Err(Stop::Thrown);
        }
        let owner = self.player(self.owner(uid));
        if to == Zone::Hand && owner.hand.len() >= MAX_HAND
            || to == Zone::Trigger && owner.trigger.len() >= MAX_TRIGGER
        {
            return Ok(());
        }
        let controllable = |zone| matches!(zone, Zone::Field | Zone::Hand | Zone::Trigger);
        self.state.take(uid);
        self.state
            .reset(self.db, uid, controllable(from) && !controllable(to));
        self.state.put(uid, to);
        let event = if from == Zone::Trigger && to == Zone::Trash {
            Event::Lost
        } else {
            Event::Move
        };
        self.child(stack, event, Ref::Card(source), Ref::Card(uid));
        Ok(())
    }

    /// Effect.break
    pub fn destroy(&mut self, stack: &mut Stack, source: u8, uid: u8, cause: Cause) -> Flow {
        match self.card(uid).zone {
            Zone::Nowhere | Zone::Joker => Ok(()),
            Zone::Field => {
                if cause == Cause::Effect && self.resists(source, uid, Keyword::破壊効果耐性)
                {
                    return Ok(());
                }
                let cause = match cause {
                    Cause::Weakened => Cause::Effect,
                    other => other,
                };
                self.leave(stack, source, uid, Zone::Trash, Event::Break, cause);
                Ok(())
            }
            Zone::Hand => {
                self.discard(uid);
                self.child(stack, Event::Handes, Ref::Card(source), Ref::Card(uid));
                Ok(())
            }
            _ => self.relocate(stack, source, uid, Zone::Trash),
        }
    }

    /// Effect.delete
    pub fn delete(&mut self, stack: &mut Stack, source: u8, uid: u8) -> Flow {
        match self.card(uid).zone {
            Zone::Nowhere | Zone::Joker => {}
            Zone::Field => {
                if !self.resists(source, uid, Keyword::消滅効果耐性) {
                    self.leave(stack, source, uid, Zone::Delete, Event::Delete, Cause::None);
                }
            }
            _ => self.relocate(stack, source, uid, Zone::Delete)?,
        }
        Ok(())
    }

    /// Effect.bounce。`to` は手札・デッキ・トリガーゾーン
    pub fn bounce(&mut self, stack: &mut Stack, source: u8, uid: u8, to: Zone) -> Flow {
        if self.state.on_field(uid) {
            if to != Zone::Hand || !self.resists(source, uid, Keyword::固着) {
                self.leave(stack, source, uid, to, Event::Bounce, Cause::None);
            }
            return Ok(());
        }
        let owner = self.player(self.owner(uid));
        let overflow = to == Zone::Hand && owner.hand.len() >= MAX_HAND
            || to == Zone::Trigger && owner.trigger.len() >= MAX_TRIGGER;
        self.relocate(stack, source, uid, if overflow { Zone::Trash } else { to })
    }

    /// 対戦相手の効果に対する耐性
    fn resists(&self, source: u8, uid: u8, keyword: Keyword) -> bool {
        self.owner(source) != self.owner(uid) && self.has(uid, keyword)
    }

    /// 離脱を予約する。実際の移動は、発生した Stack の解決後に行われる
    fn leave(
        &mut self,
        stack: &mut Stack,
        source: u8,
        uid: u8,
        to: Zone,
        event: Event,
        cause: Cause,
    ) {
        let leaving = self.card(uid).leaving;
        if matches!(leaving, Some((zone, _)) if zone == to) {
            return;
        }
        let child = self.child(stack, event, Ref::Card(source), Ref::Card(uid));
        child.cause = cause;
        let by = leaving.map_or(child.id, |(_, by)| by);
        self.state.card_mut(uid).leaving = Some((to, by));
    }

    /// 破壊された場合に true
    pub fn damage(
        &mut self,
        stack: &mut Stack,
        source: u8,
        uid: u8,
        value: f32,
        cause: Cause,
    ) -> Flow<bool> {
        self.damage_from(stack, (source, NO_CODE), uid, value, cause)
    }

    pub fn damage_from(
        &mut self,
        stack: &mut Stack,
        origin: (u8, u8),
        uid: u8,
        value: f32,
        cause: Cause,
    ) -> Flow<bool> {
        let source = origin.0;
        if !self.state.on_field(uid) {
            return Err(Stop::Thrown);
        }
        let (from, to) = (Ref::Card(source), Ref::Card(uid));
        if self.card(uid).leaving.is_some() {
            let child = self.child(stack, Event::Damage, from, to);
            (child.cause, child.value) = (cause, value);
            return Ok(false);
        }
        let by_effect = cause == Cause::Effect;
        let value = if by_effect && self.has(uid, Keyword::オーバーヒート) {
            value * 2.0
        } else {
            value
        };
        if self.has(uid, Keyword::不滅)
            || by_effect && self.resists(source, uid, Keyword::秩序の盾)
            || self.has(uid, Keyword::王の治癒力) && self.bp(uid) > value
        {
            return Ok(false);
        }
        if by_effect && self.info(uid).jeanne && !self.has(uid, Keyword::沈黙) {
            self.state.card_mut(uid).bp += value;
            return Ok(false);
        }
        let delta = Delta::new(Mod::Damage, value).turn_end().from(origin);
        self.state.push_delta(uid, delta);
        let child = self.child(stack, Event::Damage, from, to);
        (child.cause, child.value) = (cause, value);
        if self.bp(uid) <= 0.0 {
            self.destroy(stack, source, uid, Cause::Damage)?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Effect.modifyBP。`delta` がなければ基本 BP を変える
    pub fn modify_bp(
        &mut self,
        stack: &mut Stack,
        source: u8,
        uid: u8,
        value: f32,
        delta: Option<Delta>,
    ) -> Flow<bool> {
        if !self.state.on_field(uid) {
            return Err(Stop::Thrown);
        }
        if self.card(uid).leaving.is_some() || value == 0.0 {
            return Ok(false);
        }
        match delta {
            Some(delta) => self.state.push_delta(uid, delta),
            None => self.state.card_mut(uid).bp += value,
        }
        if self.bp(uid) <= 0.0 {
            self.destroy(stack, source, uid, Cause::Weakened)?;
            return Ok(true);
        }
        Ok(false)
    }

    pub fn dynamic_bp(
        &mut self,
        stack: &mut Stack,
        source: u8,
        uid: u8,
        formula: Formula,
        from: (u8, u8),
    ) -> Flow {
        if !self.state.on_field(uid) {
            return Err(Stop::Thrown);
        }
        let value = self.evaluate(formula, uid);
        self.state
            .push_delta(uid, Delta::new(Mod::DynamicBp(formula), value).from(from));
        if self.bp(uid) <= 0.0 {
            self.destroy(stack, source, uid, Cause::Weakened)?;
        }
        Ok(())
    }

    pub fn keyword(&mut self, stack: &mut Stack, source: u8, uid: u8, delta: Delta) -> Flow {
        if matches!(self.card(uid).zone, Zone::Trash | Zone::Delete) {
            return Ok(());
        }
        let silence = delta.effect == Mod::Keyword(Keyword::沈黙);
        if silence && self.resists(source, uid, Keyword::沈黙効果耐性) {
            return Ok(());
        }
        self.state.push_delta(uid, delta);
        if silence {
            self.unmount(uid, Some(stack))?;
        }
        Ok(())
    }

    pub fn speed_move(&mut self, uid: u8) {
        if !self.has(uid, Keyword::沈黙) {
            self.lift_restriction(uid);
        }
    }

    /// 行動権の消費・回復
    pub fn activate(&mut self, source: u8, uid: u8, active: bool) {
        if active || !self.resists(source, uid, Keyword::無我の境地) {
            self.state.card_mut(uid).active = active;
        }
    }

    pub fn modify_cp(&mut self, stack: &mut Stack, source: u8, player: u8, value: i32) {
        if value == 0 {
            return;
        }
        let cp = &mut self.player_mut(player).cp;
        *cp = (*cp + value).clamp(0, MAX_CP);
        let to = Ref::Player(player);
        let child = self.child(stack, Event::ModifyCp, Ref::Card(source), to);
        child.value = value as f32;
    }

    pub fn modify_purple(&mut self, stack: &mut Stack, source: u8, player: u8, value: i32) {
        if value == 0 {
            return;
        }
        self.player_mut(player).purple_seen = true;
        let purple = &mut self.player_mut(player).purple;
        *purple = (*purple + value).clamp(0, 5);
        let to = Ref::Player(player);
        let child = self.child(stack, Event::ModifyPurple, Ref::Card(source), to);
        child.value = value as f32;
    }

    pub fn modify_gauge(&mut self, player: u8, value: f32) {
        let gauge = &mut self.player_mut(player).gauge;
        *gauge = (*gauge + value).clamp(0.0, 100.0);
    }

    pub fn modify_life(&mut self, source: u8, player: u8, value: i32) {
        let suicide = self.owner(source) == player;
        for _ in value..0 {
            self.life_damage(player, suicide);
        }
        if value > 0 {
            let life = &mut self.player_mut(player).life;
            *life = (*life + value).min(MAX_LIFE);
        }
    }

    /// レベルの増減。`quietly` ならレベル 3 になってもオーバークロックしない
    pub fn clock(
        &mut self,
        stack: &mut Stack,
        source: u8,
        uid: u8,
        value: i8,
        quietly: bool,
    ) -> Flow {
        let info = self.info(uid);
        let card = self.state.card_mut(uid);
        let before = card.lv;
        let after = (before + value).clamp(1, 3);
        card.lv = after;
        if matches!(card.zone, Zone::Hand | Zone::Trigger) || after == before || !info.unit() {
            return Ok(());
        }
        let bp = |lv: i8| info.bp.get(lv as usize - 1).copied().unwrap_or(0.0);
        card.bp += bp(after) - bp(before);
        if value > 0 {
            self.state.retain_deltas(uid, |d| d.effect != Mod::Damage);
        }
        let event = if after > before {
            Event::ClockUp
        } else {
            Event::ClockDown
        };
        let (from, to) = (Ref::Card(source), Ref::Card(uid));
        self.child(stack, event, from, to).value = (after - before) as f32;
        if self.bp(uid) <= 0.0 {
            self.destroy(stack, uid, uid, Cause::System)?;
        } else if after == 3 {
            if quietly {
                self.state.card_mut(uid).overclocked = true;
            } else {
                self.child(stack, Event::Overclock, from, to);
            }
        } else if value < 0 {
            self.state.card_mut(uid).overclocked = false;
        }
        Ok(())
    }

    /// 【特殊召喚】。出せなかった場合は false
    pub fn summon(&mut self, stack: &mut Stack, source: u8, uid: u8, copy: bool) -> Flow<bool> {
        let info = self.info(uid);
        if self.player(self.owner(uid)).field.len() >= MAX_FIELD
            || info.kind == Kind::Advanced && !copy
        {
            return Ok(false);
        }
        self.state.take(uid);
        self.state.put(uid, Zone::Field);
        if !copy {
            self.init_bp(uid);
            self.state.card_mut(uid).active = true;
        }
        self.state
            .push_delta(uid, Delta::new(Mod::Keyword(Keyword::行動制限), 0.0));
        if info.boots() {
            self.state
                .push_delta(uid, Delta::new(Mod::Keyword(Keyword::起動), 0.0));
        }
        self.child(stack, Event::ExtraSummon, Ref::Card(source), Ref::Card(uid));
        Ok(true)
    }

    /// 【複製】
    pub fn copy_unit(
        &mut self,
        stack: &mut Stack,
        source: u8,
        uid: u8,
        owner: u8,
    ) -> Flow<Option<u8>> {
        let copy = self.duplicate(uid, owner);
        self.state.card_mut(copy).copy = true;
        let summoned = self.summon(stack, source, copy, true)?;
        if !summoned {
            self.state.clear_deltas(copy);
        }
        Ok(summoned.then_some(copy))
    }

    /// Unit.clone / Trigger.clone / Intercept.clone
    fn duplicate(&mut self, uid: u8, owner: u8) -> u8 {
        let original = *self.card(uid);
        let bp = self.bp(uid);
        let copy = self.state.create(self.db, owner, original.catalog);
        self.state.card_mut(copy).lv = original.lv;
        let info: &Info = self.info(uid);
        if info.unit() {
            let card = self.state.card_mut(copy);
            card.bp = bp;
            card.active = original.active;
            card.booted = original.booted;
        }
        for mut delta in self.state.copy_deltas(uid) {
            match (info.kind, delta.effect) {
                (Kind::Intercept, _) => {}
                (Kind::Trigger, _) => (delta.event, delta.source) = (Event::Never, NONE),
                (_, Mod::Bp | Mod::DynamicBp(_) | Mod::Damage | Mod::Banned)
                | (_, Mod::Keyword(Keyword::行動制限)) => continue,
                (_, Mod::DynamicCost(formula)) => {
                    delta = Delta::new(Mod::Cost, self.evaluate(formula, uid));
                }
                (_, Mod::Death | Mod::Life) => {}
                _ => (delta.event, delta.source) = (Event::Never, NONE),
            }
            self.state.push_delta(copy, delta);
        }
        copy
    }

    /// 手札やトリガーゾーンにカードの写しを作る
    pub fn make_copy(&mut self, player: u8, uid: u8, to: Zone) -> Option<u8> {
        if self.is_full(player, to) {
            return None;
        }
        let copy = self.duplicate(uid, player);
        if self.state.on_field(uid) {
            self.state.reset(self.db, copy, false);
            self.state.card_mut(copy).lv = self.lv(uid);
        }
        self.state.put(copy, to);
        Some(copy)
    }

    pub fn create(&mut self, player: u8, id: &str) -> u8 {
        let catalog = self.db.find(id).expect("カタログにないカード");
        self.state.create(self.db, player, catalog)
    }

    fn is_full(&self, player: u8, zone: Zone) -> bool {
        let player = self.player(player);
        match zone {
            Zone::Hand => player.hand.len() >= MAX_HAND,
            _ => player.trigger.len() >= MAX_TRIGGER,
        }
    }

    /// デスカウンターを与える。既にあれば数を上書きする
    pub fn death_counter(&mut self, uid: u8, count: i8) {
        if matches!(self.card(uid).zone, Zone::Trash | Zone::Delete) {
            return;
        }
        let deltas = self.state.deltas_mut(uid);
        if let Some(counter) = deltas.iter_mut().find(|d| d.effect == Mod::Death) {
            counter.count = count;
        } else {
            let delta = Delta::new(Mod::Death, 0.0).until(Event::TurnEnd, count);
            self.state.push_delta(uid, delta.owners_turn());
        }
    }

    /// 手札・トリガーゾーンのカードを使用不能にする
    pub fn ban(&mut self, uid: u8, delta: Delta) {
        if matches!(self.card(uid).zone, Zone::Hand | Zone::Trigger) {
            self.state.push_delta(uid, delta);
        }
    }
}
