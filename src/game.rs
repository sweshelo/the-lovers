//! 対局の進行と操作。TS 版の `src/package/core/operations` に相当する。

use crate::agent::{Agent, Ask, Cards, Flow, Prompt, Stop};
use crate::db::{Db, Info, Kind, Species};
use crate::list::List;
use crate::state::*;

/// ターン終了時に増えるジョーカーゲージ。持ち時間を半分残した場合の値
/// （config.yaml の minTurnEnd 2.5 〜 maxTurnEnd 15 を残り時間で按分する）
const TURN_END_GAUGE: f32 = 8.75;
const LIFE_DAMAGE_GAUGE: f32 = 10.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ref {
    None,
    Player(u8),
    Card(u8),
}

impl Ref {
    pub fn card(self) -> Option<u8> {
        match self {
            Ref::Card(uid) => Some(uid),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cause {
    None,
    Effect,
    /// BP の減少。【破壊効果耐性】では防げないが、破壊された側からは効果による破壊に見える
    Weakened,
    Battle,
    Damage,
    System,
}

pub struct Stack {
    pub id: u16,
    pub event: Event,
    pub source: Ref,
    pub target: Ref,
    pub cause: Cause,
    /// ダメージ量・CP の増減・レベルなど、イベントに付随する数値
    pub value: f32,
    pub children: Vec<Stack>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// 手札をすべて引き直す（マリガン）
    Redraw(u8),
    /// 両者のマリガンが済んだら対局を始める
    Begin,
    TriggerSet(u8),
    /// 前者に後者を重ねる
    Override(u8, u8),
    UnitDrive(u8),
    /// 前者を、後者のユニットから進化させる
    EvolveDrive(u8, u8),
    Attack(u8),
    Boot(u8),
    JokerDrive(u8),
    Withdraw(u8),
    Discard(u8),
    TurnEnd,
}

pub struct Game<'a> {
    pub state: &'a mut State,
    pub db: &'a Db,
    pub agent: &'a mut dyn Agent,
    /// TS 版の `core.stack`
    pub(crate) pending: Vec<Stack>,
}

/// TS 版の「Parry 以外の例外を握りつぶす catch」
pub fn swallow(flow: Flow) -> Flow {
    match flow {
        Err(Stop::Thrown) => Ok(()),
        other => other,
    }
}

impl<'a> Game<'a> {
    pub fn new(state: &'a mut State, db: &'a Db, agent: &'a mut dyn Agent) -> Self {
        Self {
            state,
            db,
            agent,
            pending: Vec::new(),
        }
    }

    // ---- 参照 ----

    pub fn info(&self, uid: u8) -> &'a Info {
        &self.db.cards[self.state.card(uid).catalog as usize]
    }
    pub fn is(&self, uid: u8, species: Species) -> bool {
        self.info(uid).is(species)
    }
    pub fn card(&self, uid: u8) -> &Card {
        self.state.card(uid)
    }
    pub fn owner(&self, uid: u8) -> u8 {
        self.state.card(uid).owner
    }
    pub fn player(&self, index: u8) -> &Player {
        &self.state.players[index as usize]
    }
    pub fn player_mut(&mut self, index: u8) -> &mut Player {
        self.state.player_mut(index)
    }
    pub fn has(&self, uid: u8, keyword: Keyword) -> bool {
        self.state.has(uid, keyword)
    }
    pub fn bp(&self, uid: u8) -> f32 {
        self.state.bp(uid)
    }
    pub fn lv(&self, uid: u8) -> i8 {
        self.state.card(uid).lv
    }
    pub fn active(&self, uid: u8) -> bool {
        self.state.card(uid).active
    }
    pub fn round(&self) -> i32 {
        self.state.round()
    }
    pub fn turn_player(&self) -> u8 {
        self.state.turn_player()
    }

    /// 両プレイヤーのユニット（プレイヤー順）
    pub fn units(&self) -> List<u8, 16> {
        let [a, b] = &self.state.players;
        a.field.iter().chain(b.field.iter()).copied().collect()
    }

    pub fn count(&self, player: u8, species: Species) -> usize {
        let field = &self.player(player).field;
        field.iter().filter(|&&u| self.is(u, species)).count()
    }

    pub fn cost(&self, uid: u8) -> i32 {
        let info = self.info(uid);
        let raw = self
            .state
            .deltas(uid)
            .iter()
            .fold(info.cost, |cost, d| match d.effect {
                Mod::Cost | Mod::DynamicCost(_) => cost + d.value as i32,
                _ => cost,
            });
        raw.max(info.cost_range.0).min(info.cost_range.1).max(0)
    }

    pub fn banned(&self, uid: u8) -> bool {
        self.state
            .deltas(uid)
            .iter()
            .any(|d| d.effect == Mod::Banned)
    }

    fn triggers(&self) -> usize {
        self.state.players.iter().map(|p| p.trigger.len()).sum()
    }

    pub fn evaluate(&self, formula: Formula, uid: u8) -> f32 {
        let owner = self.player(self.owner(uid));
        match formula {
            Formula::Round => self.round() as f32,
            Formula::RoundX1000 => self.round() as f32 * 1000.0,
            Formula::LostLifeX1000 => (MAX_LIFE - owner.life) as f32 * 1000.0,
            Formula::FieldX500 => owner.field.len() as f32 * 500.0,
            Formula::Allies(species, each) => {
                self.count(self.owner(uid), species) as f32 * each as f32
            }
            Formula::EitherX1000(a, b) => {
                let either = |c: &&u8| self.is(**c, a) || self.is(**c, b);
                owner.field.iter().filter(either).count() as f32 * 1000.0
            }
            Formula::TrashColor(color) => {
                let same = |c: &&u8| self.info(**c).color == color;
                -(owner.trash.iter().filter(same).count() as f32)
            }
            Formula::TrashSpecies(species) => {
                -(owner.trash.iter().filter(|&&c| self.is(c, species)).count() as f32)
            }
            Formula::Triggers => -(self.triggers() as f32),
            Formula::TriggersX1000 => self.triggers() as f32 * 1000.0,
            Formula::Resting => -(self.units().iter().filter(|&&u| !self.active(u)).count() as f32),
            Formula::Hand => -(owner.hand.len() as f32),
            Formula::Deleted => -(owner.delete.len() as f32),
            Formula::Silenced => {
                let silenced = |u: &&u8| self.has(**u, Keyword::沈黙);
                -(self.units().iter().filter(silenced).count() as f32)
            }
        }
    }

    // ---- 問い合わせ ----

    pub fn ask(
        &mut self,
        ask: Ask,
        player: u8,
        options: &[u8],
        count: usize,
        cancelable: bool,
    ) -> Flow<Cards> {
        let prompt = Prompt {
            ask,
            player,
            options: options.iter().copied().collect(),
            count,
            cancelable,
        };
        self.agent.choose(self.state, &prompt)
    }

    pub fn shuffled<T: Copy, const N: usize>(&mut self, mut list: List<T, N>) -> List<T, N> {
        for i in (1..list.len()).rev() {
            let r = (self.agent.random() * (i + 1) as f64) as usize;
            list.swap(i, r);
        }
        list
    }

    // ---- Stack ----

    pub fn stack(&mut self, event: Event, source: Ref, target: Ref) -> Stack {
        self.state.stacks = self.state.stacks.wrapping_add(1);
        Stack {
            id: self.state.stacks,
            event,
            source,
            target,
            cause: Cause::None,
            value: 0.0,
            children: Vec::new(),
        }
    }

    fn push(&mut self, event: Event, source: Ref, target: Ref) {
        let stack = self.stack(event, source, target);
        self.pending.push(stack);
    }

    /// `resolveStack`。例外が起きたら残りの Stack ごと捨てる
    pub fn resolve_pending(&mut self) -> Flow {
        while let Some(mut stack) = self.pending.pop() {
            match self.resolve(&mut stack, false) {
                Err(Stop::Thrown) => self.pending.clear(),
                other => other?,
            }
        }
        Ok(())
    }

    fn resolve_now(&mut self, event: Event, source: Ref, target: Ref) -> Flow {
        let mut stack = self.stack(event, source, target);
        self.resolve(&mut stack, false)
    }

    // ---- 対局の開始 ----

    /// 両者に最初の手札を配る
    pub fn deal(&mut self) {
        for player in 0..2 {
            (0..4).for_each(|_| _ = self.draw(player));
        }
    }

    fn redraw(&mut self, player: u8) {
        for uid in self.player(player).hand {
            self.state.take(uid);
            self.state.put(uid, Zone::Deck);
        }
        let deck = self.shuffled(self.player(player).deck);
        self.player_mut(player).deck = deck;
        (0..4).for_each(|_| _ = self.draw(player));
    }

    // ---- 操作 ----

    pub fn act(&mut self, action: Action) -> Flow {
        swallow(self.perform(action))
    }

    fn perform(&mut self, action: Action) -> Flow {
        let player = self.turn_player();
        match action {
            Action::Redraw(player) => {
                self.redraw(player);
                return Ok(());
            }
            Action::Begin => {
                self.state.turn = 1;
                self.state.touch();
                return self.begin_turn();
            }
            Action::TriggerSet(uid) => {
                self.state.take(uid);
                self.state.put(uid, Zone::Trigger);
            }
            Action::Override(parent, uid) => {
                self.state.card_mut(parent).lv += 1;
                self.discard(uid);
                if self.player(player).hand.len() < MAX_HAND {
                    self.draw(player);
                }
            }
            Action::UnitDrive(uid) => {
                self.pay(player, uid);
                self.drive(player, uid, None)?;
            }
            Action::EvolveDrive(uid, source) => {
                self.pay(player, uid);
                self.drive(player, uid, Some(source))?;
            }
            Action::Attack(uid) => self.attack(uid)?,
            Action::Boot(uid) => {
                self.remember(Did::Boot, uid);
                self.state.card_mut(uid).booted = true;
                self.push(Event::Boot, Ref::Player(player), Ref::Card(uid));
                self.resolve_pending()?;
            }
            Action::JokerDrive(uid) => {
                let info = self.info(uid);
                let owner = self.player_mut(player);
                owner.gauge -= info.gauge;
                owner.cp -= info.cost;
                self.remember(Did::Joker, uid);
                self.push(Event::Joker, Ref::Player(player), Ref::Card(uid));
                self.resolve_pending()?;
            }
            Action::Withdraw(uid) => {
                self.state.take(uid);
                if !self.card(uid).copy {
                    self.state.put(uid, Zone::Trash);
                }
                self.state.reset(self.db, uid, true);
                let mut stack = self.stack(Event::Internal, Ref::Card(uid), Ref::None);
                self.unmount(uid, Some(&mut stack))?;
                self.pending.push(stack);
                self.resolve_pending()?;
            }
            Action::Discard(uid) => self.discard(uid),
            Action::TurnEnd => self.end_turn()?,
        }
        self.push(Event::Internal, Ref::Player(self.turn_player()), Ref::None);
        self.resolve_pending()?;
        self.check_life()
    }

    /// 効果によらず捨札に置く
    pub(crate) fn discard(&mut self, uid: u8) {
        self.state.take(uid);
        self.state.reset(self.db, uid, true);
        self.state.put(uid, Zone::Trash);
    }

    pub(crate) fn remember(&mut self, did: Did, uid: u8) {
        let card = *self.card(uid);
        self.state.touch();
        if !self.state.histories.is_full() {
            self.state.histories.push(History {
                did,
                birth: card.birth,
                generation: card.generation,
                owner: card.owner,
                catalog: card.catalog,
            });
        }
    }

    /// 同色ユニットをトリガーゾーンに置いていれば、捨ててコストを 1 軽減できる
    fn mitigation(&self, player: u8, uid: u8) -> Option<u8> {
        let color = self.info(uid).color;
        let trigger = &self.player(player).trigger;
        let same = |&c: &u8| self.info(c).color == color && self.info(c).body();
        trigger.iter().copied().find(same)
    }

    fn pay(&mut self, player: u8, uid: u8) {
        let mitigation = self.mitigation(player, uid);
        let mut cost = self.cost(uid);
        if let Some(card) = mitigation {
            if cost > 0 {
                self.discard(card);
            }
            cost -= 1;
        }
        let cp = &mut self.player_mut(player).cp;
        *cp -= cost.clamp(0, (*cp).max(0));
    }

    /// 手札などからフィールドに出し、発生した Stack をすべて解決する
    pub fn drive(&mut self, player: u8, uid: u8, source: Option<u8>) -> Flow {
        self.state.take(uid);
        self.state.clear_deltas(uid);
        let mut before = self.stack(Event::Internal, Ref::Player(player), Ref::None);
        if let Some(source) = source {
            let index = self.player(player).field.iter().position(|&u| u == source);
            let index = index.ok_or(Stop::Thrown)?;
            let Card { active, copy, .. } = *self.card(source);
            self.state.card_mut(uid).active = active;
            self.state.card_mut(uid).zone = Zone::Field;
            self.player_mut(player).field[index] = uid;
            self.state.card_mut(source).zone = Zone::Nowhere;
            if !copy {
                self.state.put(source, Zone::Trash);
                self.state.reset(self.db, source, true);
            }
        } else {
            self.state.card_mut(uid).active = true;
            self.state.put(uid, Zone::Field);
            self.state
                .push_delta(uid, Delta::new(Mod::Keyword(Keyword::行動制限), 0.0));
        }
        self.init_bp(uid);
        if self.info(uid).boots() {
            self.state
                .push_delta(uid, Delta::new(Mod::Keyword(Keyword::起動), 0.0));
        }
        self.remember(Did::Drive, uid);
        let mut drive = self.stack(Event::Drive, Ref::Player(player), Ref::Card(uid));
        if self.lv(uid) == 3 {
            self.push(Event::Overclock, Ref::Card(uid), Ref::Card(uid));
        }
        if let Some(source) = source {
            self.unmount(source, Some(&mut before))?;
        }
        drive.children.push(before);
        self.pending.push(drive);
        self.resolve_pending()
    }

    pub(crate) fn init_bp(&mut self, uid: u8) {
        let bp = self.info(uid).bp;
        let card = self.state.card_mut(uid);
        card.bp = bp.get(card.lv as usize - 1).copied().unwrap_or(0.0);
    }

    // ---- 戦闘 ----

    fn can_attack(&self, uid: u8) -> bool {
        self.active(uid)
            && !self.has(uid, Keyword::行動制限)
            && !self.has(uid, Keyword::攻撃禁止)
            && self.state.turn > 1
    }

    pub fn attack(&mut self, attacker: u8) -> Flow {
        if !self.can_attack(attacker) || !self.state.on_field(attacker) {
            return Ok(());
        }
        let owner = self.owner(attacker);
        self.resolve_now(Event::Attack, Ref::Player(owner), Ref::Card(attacker))?;
        if !self.state.on_field(attacker) {
            return Ok(());
        }

        let mut blocker = None;
        match self.engage(attacker, &mut blocker) {
            Ok(true) | Err(Stop::Thrown | Stop::Parried) => {}
            Ok(false) => {
                self.state.card_mut(attacker).active = false;
                return Ok(());
            }
            Err(stop) => return Err(stop),
        }
        self.state.card_mut(attacker).active = false;

        if let Some(blocker) = blocker {
            return self.battle(attacker, blocker);
        }
        self.life_damage(1 - owner, false);
        self.resolve_now(Event::PostBattle, Ref::Player(owner), Ref::Card(attacker))?;
        self.resolve_now(
            Event::PlayerAttack,
            Ref::Card(attacker),
            Ref::Player(1 - owner),
        )
    }

    /// ブロックと戦闘前の処理。アタッカーかブロッカーがいなくなったら false
    fn engage(&mut self, attacker: u8, blocker: &mut Option<u8>) -> Flow<bool> {
        let chosen = self.block(attacker)?;
        *blocker = chosen;
        let alive =
            |g: &Self| g.state.on_field(attacker) && chosen.is_none_or(|b| g.state.on_field(b));
        if !alive(self) {
            return Ok(false);
        }
        if let Some(blocker) = chosen {
            self.resolve_now(Event::Battle, Ref::Card(attacker), Ref::Card(blocker))?;
        }
        Ok(alive(self))
    }

    fn blockable(&self, attacker: u8, unit: u8) -> bool {
        let avoids = |d: &Delta| {
            d.effect == Mod::Keyword(Keyword::次元干渉)
                && match d.barrier {
                    Barrier::Cost => d.value <= self.info(unit).cost as f32,
                    Barrier::Everyone => true,
                }
        };
        self.active(unit)
            && !self.has(unit, Keyword::防御禁止)
            && !(self.has(attacker, Keyword::次元干渉)
                && self.state.deltas(attacker).iter().any(avoids))
    }

    fn block(&mut self, attacker: u8) -> Flow<Option<u8>> {
        let player = 1 - self.owner(attacker);
        let mut options = self.player(player).field;
        options.retain(|u| self.blockable(attacker, *u));
        let mut forced = options;
        forced.retain(|u| self.has(*u, Keyword::強制防御));
        let must = !forced.is_empty();
        let options = if must { forced } else { options };
        if options.is_empty() {
            return Ok(None);
        }
        let answer = self.ask(Ask::Block, player, &options, 1, !must)?;
        let blocker = answer.first().copied();
        if let Some(uid) = blocker {
            self.resolve_now(Event::Block, Ref::Card(attacker), Ref::Card(uid))?;
        }
        Ok(blocker)
    }

    fn battle(&mut self, attacker: u8, blocker: u8) -> Flow {
        let (a, b) = (self.bp(attacker), self.bp(blocker));
        let immortal = |g: &Self, u| g.has(u, Keyword::不滅);
        let (winner, loser) =
            if b > a || (a == b && immortal(self, blocker) && !immortal(self, attacker)) {
                (blocker, attacker)
            } else {
                (attacker, blocker)
            };
        let mut stack = self.stack(Event::PostBattle, Ref::Card(attacker), Ref::Card(blocker));
        let (loser_damage, winner_damage) = (self.bp(winner), self.bp(loser));
        let loser_breaks = !immortal(self, loser);
        let winner_breaks = if immortal(self, winner)
            || (self.has(winner, Keyword::王の治癒力) && loser_damage > winner_damage)
        {
            false
        } else if self.lv(winner) >= 3 || !loser_breaks {
            self.damage(&mut stack, loser, winner, winner_damage, Cause::Battle)?
        } else {
            winner_damage == loser_damage
        };
        if loser_breaks && self.card(loser).leaving.is_none() {
            self.destroy(&mut stack, winner, loser, Cause::Battle)?;
        }
        if winner_breaks && self.card(winner).leaving.is_none() {
            self.destroy(&mut stack, loser, winner, Cause::Battle)?;
        }
        self.resolve(&mut stack, false)?;

        if winner_breaks || !loser_breaks {
            return Ok(());
        }
        if winner == attacker && self.has(winner, Keyword::貫通) {
            self.life_damage(self.owner(loser), false);
        }
        if self.state.on_field(winner) {
            if self.lv(winner) < 3 {
                let mut clock = self.stack(Event::Internal, Ref::Card(loser), Ref::Card(winner));
                self.clock(&mut clock, loser, winner, 1, false)?;
                self.resolve(&mut clock, false)?;
            }
            self.resolve_now(Event::Win, Ref::Card(loser), Ref::Card(winner))?;
        }
        Ok(())
    }

    /// 1 ライフダメージ。自傷ではジョーカーゲージが増えない
    pub fn life_damage(&mut self, player: u8, suicide: bool) {
        let player = self.player_mut(player);
        player.life -= 1;
        if !suicide {
            player.gauge = (player.gauge + LIFE_DAMAGE_GAUGE).min(100.0);
        }
    }

    // ---- ターン ----

    fn end_turn(&mut self) -> Flow {
        let player = self.turn_player();
        let gauge = &mut self.player_mut(player).gauge;
        *gauge = (*gauge + TURN_END_GAUGE).min(100.0);
        self.push(Event::TurnEnd, Ref::Player(player), Ref::None);
        self.resolve_pending()?;

        let expired = |g: &Self, uid: u8, effect: Mod| {
            let deltas = g.state.deltas(uid);
            deltas.iter().any(|d| d.effect == effect && d.count <= 0)
        };
        let mut check = self.stack(Event::Internal, Ref::Player(player), Ref::None);
        for uid in self.player(player).field {
            if self.has(uid, Keyword::不屈) {
                self.state.card_mut(uid).active = true;
            }
            if expired(self, uid, Mod::Death) && !expired(self, uid, Mod::Life) {
                self.destroy(&mut check, uid, uid, Cause::Effect)?;
            }
        }
        self.pending.push(check);
        self.resolve_pending()?;
        for uid in self.player(player).field {
            if expired(self, uid, Mod::Life) {
                self.state.take(uid);
            }
        }

        if self.state.turn as i32 == LAST_ROUND * 2 {
            let [a, b] = [0, 1].map(|p| self.player(p).life);
            let winner = if a == b { player } else { (b > a) as u8 };
            self.state.over = Some(GameOver {
                winner: Some(winner),
                by_limit: true,
            });
            return Err(Stop::GameOver);
        }
        self.state.turn += 1;
        self.state.touch();
        self.begin_turn()
    }

    fn begin_turn(&mut self) -> Flow {
        let player = self.turn_player();
        let first = self.state.turn == 1;
        let handicap = (self.state.turn == 2) as i32;
        self.player_mut(player).cp = (2 + self.round() - 1 + handicap).min(7);
        for _ in 0..2 {
            if !first && self.player(player).hand.len() < MAX_HAND {
                self.draw(player);
            }
        }
        for uid in self.player(player).field {
            if !self.has(uid, Keyword::呪縛) {
                self.state.card_mut(uid).active = true;
            }
            self.state.card_mut(uid).booted = false;
            self.lift_restriction(uid);
        }
        self.state.histories.clear();
        self.state.touch();
        self.push(Event::TurnStart, Ref::Player(player), Ref::None);
        self.resolve_pending()?;
        for uid in self.player(player).field {
            if self.has(uid, Keyword::狂戦士) {
                self.attack(uid)?;
            }
        }
        Ok(())
    }

    pub(crate) fn lift_restriction(&mut self, uid: u8) {
        self.state
            .retain_deltas(uid, |d| d.effect != Mod::Keyword(Keyword::行動制限));
    }

    pub(crate) fn check_life(&mut self) -> Flow {
        let alive = |p: u8| self.player(p).life > 0;
        if alive(0) && alive(1) {
            return Ok(());
        }
        let winner = (0..2).find(|&p| alive(p));
        self.state.over = Some(GameOver {
            winner,
            by_limit: false,
        });
        Err(Stop::GameOver)
    }

    // ---- 合法手 ----

    pub fn can_boot(&self, uid: u8) -> bool {
        let info = self.info(uid);
        let card = self.card(uid);
        let used = |h: &History| {
            h.did == Did::Boot && h.birth == card.birth && h.generation == card.generation
        };
        info.boots()
            && !card.booted
            && card.leaving.is_none()
            && !self.has(uid, Keyword::沈黙)
            && !self.state.histories.iter().any(used)
            && info.usable.is_some_and(|usable| usable(self, uid))
    }

    pub fn can_joker(&self, uid: u8) -> bool {
        let info = self.info(uid);
        let player = self.player(self.owner(uid));
        player.cp >= info.cost
            && player.gauge >= info.gauge
            && !self.state.histories.iter().any(|h| h.did == Did::Joker)
            && info.usable.is_some_and(|usable| usable(self, uid))
    }

    /// ターンプレイヤーが取れる操作。ターン終了は常に可能なので含めない
    pub fn legal_actions(&self, out: &mut Vec<Action>) {
        out.clear();
        let index = self.turn_player();
        let player = self.player(index);
        for &uid in player.hand.iter() {
            let info = self.info(uid);
            if player.trigger.len() < MAX_TRIGGER {
                out.push(Action::TriggerSet(uid));
            }
            if self.lv(uid) < 3 {
                let same = |&&c: &&u8| c != uid && self.info(c).name == info.name;
                if let Some(&other) = player.hand.iter().find(same) {
                    out.push(Action::Override(uid, other));
                }
            }
            let discount = self.mitigation(index, uid).is_some() as i32;
            if !info.unit() || self.banned(uid) || self.cost(uid) - discount > player.cp {
                continue;
            }
            if info.kind == Kind::Advanced {
                for &source in player.field.iter() {
                    if self.info(source).color == info.color
                        && !self.is(source, Species::ウィルス)
                        && !self.has(source, Keyword::進化禁止)
                    {
                        out.push(Action::EvolveDrive(uid, source));
                    }
                }
            } else if player.field.len() < MAX_FIELD {
                out.push(Action::UnitDrive(uid));
            }
        }
        for &uid in player.field.iter() {
            if self.can_attack(uid) {
                out.push(Action::Attack(uid));
            }
            if self.can_boot(uid) {
                out.push(Action::Boot(uid));
            }
        }
        for &uid in player.jokers.iter() {
            if self.can_joker(uid) {
                out.push(Action::JokerDrive(uid));
            }
        }
    }

    /// 損にしかならないことが多い操作。`legal_actions` とは分けておく
    pub fn legal_sacrifices(&self, out: &mut Vec<Action>) {
        let player = self.player(self.turn_player());
        for &uid in player.field.iter() {
            if !self.has(uid, Keyword::撤退禁止) && !self.is(uid, Species::ウィルス) {
                out.push(Action::Withdraw(uid));
            }
        }
        out.extend(player.hand.iter().map(|&uid| Action::Discard(uid)));
    }
}
