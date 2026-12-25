//! Stack の解決。TS 版の `src/package/core/class/stack.ts` に相当する。

use crate::agent::{Ask, Flow, Stop};
use crate::ctx::Ctx;
use crate::db::{Kind, On, COLORLESS};
use crate::game::{swallow, Cause, Game, Ref, Stack};
use crate::list::List;
use crate::state::*;

impl Game<'_> {
    fn run(&mut self, stack: &mut Stack, me: u8, effect: On) -> Flow {
        effect(&mut Ctx {
            g: self,
            s: stack,
            me,
        })
    }

    /// フィールド効果と手札効果を盤面に反映する。
    /// どの効果も盤面だけで決まるので、何も変えずに終わったら、次に盤面が変わるまで省ける
    fn field_effects(&mut self, stack: &mut Stack) -> Flow {
        if self.state.settled() {
            if cfg!(debug_assertions) {
                let before = (self.state.version(), stack.children.len());
                self.apply_field_effects(stack)?;
                let after = (self.state.version(), stack.children.len());
                assert_eq!(before, after, "省いたフィールド効果が盤面を変えた");
            }
            return Ok(());
        }
        let version = self.state.version();
        self.apply_field_effects(stack)?;
        if self.state.version() == version {
            self.state.settle();
        }
        Ok(())
    }

    fn apply_field_effects(&mut self, stack: &mut Stack) -> Flow {
        // 直前に BP を調べたときの盤面。そこから変わらず、尽きたユニットもいなければ調べ直さない
        let mut healthy = None;
        for unit in self.units() {
            if let Some(effect) = self.info(unit).field {
                if !self.has(unit, Keyword::沈黙) {
                    self.run(stack, unit, effect)?;
                }
            }
            self.refresh(unit);
            if healthy == Some(self.state.version()) {
                continue;
            }
            let mut spent = false;
            for target in self.units() {
                if self.bp(target) <= 0.0 && self.card(target).leaving.is_none() {
                    spent = true;
                    self.destroy(stack, unit, target, Cause::Effect)?;
                }
            }
            healthy = (!spent).then(|| self.state.version());
        }
        for player in 0..2 {
            let Player { hand, trigger, .. } = *self.player(player);
            for uid in hand.into_iter().chain(trigger) {
                if let Some(effect) = self.info(uid).hand {
                    self.run(stack, uid, effect)?;
                }
                self.refresh(uid);
            }
        }
        Ok(())
    }

    /// 動的な補正の値を計算し直す
    fn refresh(&mut self, uid: u8) {
        for i in 0..self.state.deltas(uid).len() {
            let delta = self.state.deltas(uid)[i];
            if let Mod::DynamicBp(formula) | Mod::DynamicCost(formula) = delta.effect {
                let value = self.evaluate(formula, uid);
                if value != delta.value {
                    self.state.deltas_mut(uid)[i].value = value;
                }
            }
        }
    }

    /// ユニットの効果を処理する。効果の中の例外はそのユニットの分だけを打ち切る
    fn card_effect(&mut self, stack: &mut Stack, uid: u8, effect: Option<On>) -> Flow {
        if let Some(effect) = effect {
            swallow(self.run(stack, uid, effect))?;
        }
        self.field_effects(stack)?;
        self.resolve_children(stack)
    }

    pub fn resolve(&mut self, stack: &mut Stack, only_self: bool) -> Flow {
        let turn = self.turn_player();
        let order = [turn, 1 - turn];
        let fields = order.map(|p| self.player(p).field);
        let event = stack.event as usize;

        if stack.event == Event::Overclock {
            let Ref::Card(uid) = stack.target else {
                return Ok(());
            };
            let on_field = self.state.on_field(uid);
            let card = self.state.card_mut(uid);
            if card.lv != 3 || card.overclocked || !on_field {
                return Ok(());
            }
            card.overclocked = true;
            card.active = true;
            self.lift_restriction(uid);
        }

        // イベントの当事者
        let parties = match (stack.event, stack.source, stack.target) {
            (Event::PlayerAttack, Ref::Card(uid), _) => [Some(uid), None],
            (Event::Battle, Ref::Card(a), Ref::Card(b)) => [Some(a), Some(b)],
            (Event::Joker, _, Ref::Card(uid)) => [Some(uid), None],
            (_, _, Ref::Card(uid)) if self.info(uid).unit() => [Some(uid), None],
            _ => [None, None],
        };
        for uid in parties.into_iter().flatten() {
            if stack.event == Event::Battle && !self.state.on_field(uid) {
                return Ok(());
            }
            if !self.has(uid, Keyword::沈黙) {
                self.card_effect(stack, uid, self.info(uid).on_self[event])?;
            }
        }
        if only_self {
            return Ok(());
        }

        for field in fields {
            for unit in field {
                if self.state.on_field(unit) && !self.has(unit, Keyword::沈黙) {
                    self.card_effect(stack, unit, self.info(unit).on[event])?;
                }
            }
        }

        if matches!(stack.event, Event::TurnStart | Event::TurnEnd) {
            for player in order {
                for uid in self.player(player).trash {
                    if let Some(effect) = self.info(uid).in_trash[event] {
                        swallow(self.run(stack, uid, effect))?;
                    }
                    self.resolve_children(stack)?;
                }
            }
        }

        for player in order {
            let mut index = 0;
            while let Some(&uid) = self.player(player).trigger.get(index) {
                if self.info(uid).kind != Kind::Trigger {
                    index += 1;
                    continue;
                }
                let fired = self.fire_trigger(stack, uid)?;
                self.resolve_children(stack)?;
                if !fired {
                    index += 1;
                }
            }
        }

        // インターセプト: 両者が続けて見送るまで交互に尋ねる
        let mut passed = 0;
        let mut index = 0;
        while passed < 2 {
            passed = if self.offer_intercept(stack, order[index % 2])? {
                0
            } else {
                passed + 1
            };
            self.resolve_children(stack)?;
            index += 1;
        }

        for player in order {
            let Player { field, hand, .. } = *self.player(player);
            for uid in field.into_iter().chain(hand) {
                self.expire(stack.event, uid, player == turn);
            }
        }

        loop {
            self.field_effects(stack)?;
            if stack.children.is_empty() {
                break;
            }
            self.resolve_children(stack)?;
        }
        self.check_life()
    }

    /// 期限つきの補正を 1 回分進める。カウンターは 0 になっても残し、ターン終了処理に任せる
    fn expire(&mut self, event: Event, uid: u8, owners_turn: bool) {
        self.state.retain_deltas(uid, |d| {
            if d.event == Event::Never {
                return true;
            }
            if d.event == event && (owners_turn || !d.only_owners_turn) {
                d.count -= 1;
            }
            d.count > 0 || matches!(d.effect, Mod::Death | Mod::Life)
        });
    }

    fn resolve_children(&mut self, stack: &mut Stack) -> Flow {
        if stack.children.is_empty() {
            return Ok(());
        }
        let mut children = std::mem::take(&mut stack.children);
        // 同時に発生した同種のイベントには、本人以外は 1 度しか反応しない
        let mut seen = [[false; 2]; 3];
        for child in &mut children {
            let once = match child.event {
                Event::Handes => Some(0),
                Event::Damage => Some(1),
                Event::Lost => Some(2),
                _ => None,
            };
            let repeated = match (once, child.target) {
                (Some(event), Ref::Card(uid)) => {
                    std::mem::replace(&mut seen[event][self.owner(uid) as usize], true)
                }
                _ => false,
            };
            self.resolve(child, repeated)?;
        }
        for child in &children {
            if let Ref::Card(uid) = child.target {
                match self.card(uid).leaving {
                    Some((zone, by)) if by == child.id => self.move_unit(uid, zone)?,
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn move_unit(&mut self, uid: u8, to: Zone) -> Flow {
        if !self.state.on_field(uid) {
            return Ok(());
        }
        self.state.take(uid);
        self.state.reset(self.db, uid, false);
        if self.card(uid).copy || self.info(uid).kind == Kind::Virus {
            return Ok(());
        }
        let overflow = to == Zone::Hand && self.player(self.owner(uid)).hand.len() >= MAX_HAND;
        let to = if overflow { Zone::Trash } else { to };
        if !matches!(to, Zone::Hand | Zone::Trigger) {
            self.state.clear_deltas(uid);
        }
        self.unmount(uid, None)?;
        self.state.put(uid, to);
        Ok(())
    }

    /// `source` が与えていたフィールド効果を取り除く。BP が尽きたユニットは自壊する
    pub(crate) fn unmount(&mut self, source: u8, mut stack: Option<&mut Stack>) -> Flow {
        let stays = |d: &mut Delta| d.event != Event::Never || d.source != source;
        for unit in self.units() {
            self.state.retain_deltas(unit, stays);
            if self.bp(unit) <= 0.0 && self.card(unit).leaving.is_none() {
                if let Some(stack) = stack.as_deref_mut() {
                    self.destroy(stack, unit, unit, Cause::System)?;
                } else {
                    let mut stack = self.stack(Event::Internal, Ref::Card(source), Ref::None);
                    self.destroy(&mut stack, unit, unit, Cause::System)?;
                    self.pending.push(stack);
                }
            }
        }
        for player in 0..2 {
            let Player { hand, trigger, .. } = *self.player(player);
            for uid in hand.into_iter().chain(trigger) {
                self.state.retain_deltas(uid, stays);
            }
        }
        Ok(())
    }

    // ---- トリガーとインターセプト ----

    fn reacts(&mut self, stack: &mut Stack, uid: u8) -> bool {
        let info = self.info(uid);
        if info.reacts & (1 << stack.event as u32) == 0 || self.banned(uid) {
            return false;
        }
        let ctx = Ctx {
            g: self,
            s: stack,
            me: uid,
        };
        info.check[ctx.s.event as usize].is_some_and(|check| check(&ctx))
    }

    fn fire_trigger(&mut self, stack: &mut Stack, uid: u8) -> Flow<bool> {
        if !self.reacts(stack, uid) {
            return Ok(false);
        }
        self.state.take(uid);
        self.state.put(uid, Zone::Called);
        let effect = self.info(uid).on[stack.event as usize].ok_or(Stop::Thrown)?;
        match self.run(stack, uid, effect) {
            Err(Stop::Thrown) => return Ok(false),
            other => other?,
        }
        let lv = self.lv(uid);
        self.discard(uid);
        self.remember(Did::Drive, uid);
        let player = Ref::Player(self.owner(uid));
        let child = self.child(stack, Event::Trigger, player, Ref::Card(uid));
        child.value = lv as f32;
        Ok(true)
    }

    fn offer_intercept(&mut self, stack: &mut Stack, player: u8) -> Flow<bool> {
        let Player {
            trigger, field, cp, ..
        } = *self.player(player);
        let mut options: List<u8, 8> = List::default();
        for uid in trigger {
            let info = self.info(uid);
            if info.kind == Kind::Intercept
                && (info.color == COLORLESS
                    || field.iter().any(|&u| self.info(u).color == info.color))
                && self.intercept_cost(uid) <= cp
                && self.reacts(stack, uid)
            {
                options.push(uid);
            }
        }
        if options.is_empty() {
            return Ok(false);
        }
        let answer = self.ask(Ask::Intercept, player, &options, 1, true)?;
        let Some(&uid) = answer.first() else {
            return Ok(false);
        };
        let effect = self.info(uid).on[stack.event as usize].ok_or(Stop::Thrown)?;
        let card = self.state.card_mut(uid);
        card.remain -= 1;
        let used_up = card.remain == 0;
        if used_up {
            self.state.take(uid);
            self.state.put(uid, Zone::Called);
        }
        let cost = self.intercept_cost(uid).max(0);
        self.player_mut(player).cp -= cost;
        self.run(stack, uid, effect)?;
        let lv = self.lv(uid);
        if used_up {
            if self.card(uid).zone == Zone::Called {
                self.discard(uid);
            } else {
                self.state.reset(self.db, uid, false);
            }
        }
        self.remember(Did::Drive, uid);
        let child = self.child(stack, Event::Intercept, Ref::Player(player), Ref::Card(uid));
        child.value = lv as f32;
        Ok(true)
    }

    /// インターセプトのコストには、動的な増減や下限が適用されない
    fn intercept_cost(&self, uid: u8) -> i32 {
        let deltas = self.state.deltas(uid).iter();
        deltas
            .filter(|d| d.effect == Mod::Cost)
            .fold(self.info(uid).cost, |cost, d| cost + d.value as i32)
    }
}
