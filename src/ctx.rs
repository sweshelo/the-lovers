//! カード効果の中から使う API。TS 版の `Effect` / `EffectHelper` / `EffectTemplate` に相当する。
//!
//! 命令の「効果元」は常に処理中のカード（`me`）になる。

use crate::agent::{Ask, Cards, Flow, Stop};
use crate::db::{Info, Kind, Species, COLORLESS};
use crate::game::{Cause, Game, Ref, Stack};
use crate::list::List;
use crate::state::*;

pub struct Ctx<'c, 'g> {
    pub g: &'c mut Game<'g>,
    pub s: &'c mut Stack,
    /// 処理中のカード（TS 版の `stack.processing`）
    pub me: u8,
}

impl<'g> std::ops::Deref for Ctx<'_, 'g> {
    type Target = Game<'g>;
    fn deref(&self) -> &Game<'g> {
        self.g
    }
}

/// ユニット選択の範囲
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// TS 版の 'owns' / 'opponents'。離脱が決まったユニットしかいなければ「選択できない」とみなす
    Owns,
    Opponents,
    /// 持ち主だけを見る関数フィルタ
    OwnsAny,
    OpponentsAny,
    /// TS 版の 'all' と、持ち主を問わない関数フィルタ
    All,
    Anyone,
}

/// フィールド効果の対象
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum To {
    Me,
    Owns,
    Opponents,
    /// ターンプレイヤーのユニットから並ぶ
    Both,
    OwnsHand,
    OpponentsHand,
    OpponentsTrigger,
}

/// フィールド効果が与える補正の出所。`Delta::from` に渡す
pub type Origin = (u8, u8);

pub fn kw(keyword: Keyword) -> Delta {
    Delta::new(Mod::Keyword(keyword), 0.0)
}

/// 次元干渉／コスト
pub fn pass(cost: i32) -> Delta {
    Delta::new(Mod::Keyword(Keyword::次元干渉), cost as f32)
}

/// ブロックされない
pub fn unblockable() -> Delta {
    Delta {
        barrier: Barrier::Everyone,
        ..pass(0)
    }
}

fn within(g: &Game, who: Who, player: u8, uid: u8) -> bool {
    match who {
        Who::Owns | Who::OwnsAny => g.owner(uid) == player,
        Who::Opponents | Who::OpponentsAny => g.owner(uid) != player,
        Who::All | Who::Anyone => true,
    }
}

impl Game<'_> {
    /// `player` が選べるユニットがあるか
    pub fn selectable(&self, player: u8, who: Who, filter: impl Fn(&Game, u8) -> bool) -> bool {
        let loose = matches!(who, Who::OwnsAny | Who::OpponentsAny | Who::Anyone);
        self.units().iter().any(|&u| {
            !self.has(u, Keyword::加護)
                && within(self, who, player, u)
                && (loose || self.card(u).leaving.is_none())
                && filter(self, u)
        })
    }

    /// EffectHelper.isVirusInjectable
    pub fn virus_injectable(&self, player: u8) -> bool {
        self.player(player).field.len() - self.count(player, Species::ウィルス) < MAX_FIELD
    }
}

impl Ctx<'_, '_> {
    // ---- 立場 ----

    pub fn own(&self) -> u8 {
        self.owner(self.me)
    }
    pub fn opp(&self) -> u8 {
        1 - self.own()
    }
    pub fn mine(&self) -> &Player {
        self.player(self.own())
    }
    pub fn theirs(&self) -> &Player {
        self.player(self.opp())
    }
    pub fn my_turn(&self) -> bool {
        self.turn_player() == self.own()
    }
    pub fn is_mine(&self, uid: u8) -> bool {
        self.owner(uid) == self.own()
    }

    // ---- イベント ----

    /// `stack.source` が自分のプレイヤー
    pub fn by_me(&self) -> bool {
        self.s.source == Ref::Player(self.own())
    }
    pub fn target(&self) -> Option<u8> {
        self.unit_of(self.s.target)
    }
    pub fn source(&self) -> Option<u8> {
        self.unit_of(self.s.source)
    }
    fn unit_of(&self, object: Ref) -> Option<u8> {
        match object {
            Ref::Card(uid) if self.info(uid).unit() => Some(uid),
            _ => None,
        }
    }
    pub fn my_target(&self) -> Option<u8> {
        self.target().filter(|&u| self.is_mine(u))
    }
    pub fn their_target(&self) -> Option<u8> {
        self.target().filter(|&u| !self.is_mine(u))
    }
    pub fn my_source(&self) -> Option<u8> {
        self.source().filter(|&u| self.is_mine(u))
    }
    /// 戦闘中の自分のユニット
    pub fn my_fighter(&self) -> Option<u8> {
        self.my_source().or(self.my_target())
    }
    /// 自分のプレイヤーが攻撃された・ゲージが変わったなど
    pub fn on_me(&self) -> bool {
        self.s.target == Ref::Player(self.own())
    }
    /// イベントの対象になったカード（ユニットに限らない）
    pub fn target_card(&self) -> Option<u8> {
        self.s.target.card()
    }
    pub fn source_card(&self) -> Option<u8> {
        self.s.source.card()
    }
    pub fn by_effect(&self) -> bool {
        self.s.cause == Cause::Effect
    }
    pub fn broken_by_effect(&self) -> bool {
        matches!(self.s.cause, Cause::Damage | Cause::Effect)
    }

    // ---- 選択 ----

    /// EffectHelper.isUnitSelectable
    pub fn can_pick(&self, who: Who) -> bool {
        self.selectable(self.own(), who, |_, _| true)
    }
    pub fn can_pick_if(&self, who: Who, filter: impl Fn(&Game, u8) -> bool) -> bool {
        self.selectable(self.own(), who, filter)
    }

    /// 自分がユニットを 1 体選ぶ
    pub fn pick(&mut self, who: Who) -> Flow<u8> {
        self.pick_if(who, |_, _| true)
    }

    pub fn pick_if(&mut self, who: Who, filter: impl Fn(&Game, u8) -> bool) -> Flow<u8> {
        Ok(self.pick_many(self.own(), who, 1, filter)?[0])
    }

    pub fn pick_n(&mut self, who: Who, count: usize) -> Flow<List<u8, 16>> {
        self.pick_many(self.own(), who, count, |_, _| true)
    }

    /// EffectHelper.pickUnit。`who` は選ぶプレイヤー `player` から見た範囲
    pub fn pick_many(
        &mut self,
        player: u8,
        who: Who,
        count: usize,
        filter: impl Fn(&Game, u8) -> bool,
    ) -> Flow<List<u8, 16>> {
        let mut selected: List<u8, 16> = List::default();
        while selected.len() < count {
            let mut options = self.units();
            options.retain(|u| {
                !selected.contains(u)
                    && !self.has(*u, Keyword::加護)
                    && within(self, who, player, *u)
                    && filter(self, *u)
            });
            if options.is_empty() {
                break;
            }
            let mut hacked = options;
            hacked.retain(|u| self.owner(*u) != player && self.has(*u, Keyword::セレクトハック));
            let shown = if hacked.is_empty() { options } else { hacked };
            let answer = self.g.ask(Ask::Unit, player, &shown, 1, false)?;
            selected.push(*answer.first().unwrap_or(&options[0]));
        }
        if selected.is_empty() {
            return Err(Stop::Thrown);
        }
        Ok(selected)
    }

    /// EffectHelper.selectCard。結果は候補の並び順になる
    pub fn select_n(&mut self, player: u8, from: &[u8], count: usize) -> Flow<Cards> {
        let answer = self.g.ask(Ask::Card, player, from, count, false)?;
        let chosen: Cards = from
            .iter()
            .copied()
            .filter(|c| answer.contains(c))
            .collect();
        if chosen.is_empty() {
            return Err(Stop::Thrown);
        }
        Ok(chosen)
    }

    pub fn select(&mut self, from: &[u8]) -> Flow<u8> {
        Ok(self.select_n(self.own(), from, 1)?[0])
    }

    /// 自分のデッキ全体から選ぶ。選んだあとデッキはシャッフルされる
    pub fn search(&mut self) -> Flow<u8> {
        Ok(self.search_n(1)?[0])
    }
    pub fn search_n(&mut self, count: usize) -> Flow<Cards> {
        let own = self.own();
        let deck = self.player(own).deck;
        let answer = self.g.ask(Ask::Card, own, &deck, count, false)?;
        let chosen: Cards = deck.into_iter().filter(|c| answer.contains(c)).collect();
        self.shuffle_deck();
        if chosen.is_empty() {
            return Err(Stop::Thrown);
        }
        Ok(chosen)
    }
    pub fn shuffle_deck(&mut self) {
        let own = self.own();
        let deck = self.g.shuffled(self.player(own).deck);
        self.g.player_mut(own).deck = deck;
    }

    /// EffectHelper.choice。選べるものがなければ 0、1 つだけなら尋ねずにその番号を返す
    pub fn choose(&mut self, player: u8, first: bool, second: bool) -> Flow<u8> {
        match (first, second) {
            (false, false) => Ok(0),
            (true, false) => Ok(1),
            (false, true) => Ok(2),
            (true, true) => {
                let answer = self.g.ask(Ask::Choice, player, &[1, 2], 1, false)?;
                Ok(answer.first().copied().unwrap_or(0))
            }
        }
    }

    /// EffectHelper.random
    pub fn random(&mut self, from: &[u8], count: usize) -> Cards {
        if from.is_empty() || count == 0 {
            return Cards::default();
        }
        let list: Cards = from.iter().copied().collect();
        let mut list = self.g.shuffled(list);
        list.truncate(count);
        list
    }

    pub fn random_one(&mut self, from: &[u8]) -> Option<u8> {
        self.random(from, 1).first().copied()
    }

    pub fn random_keyword(&mut self, from: [Keyword; 3]) -> Keyword {
        let order: List<u8, 3> = [0, 1, 2].into_iter().collect();
        from[self.g.shuffled(order)[0] as usize]
    }

    /// 0 以上 1 未満の乱数
    pub fn chance(&mut self) -> f64 {
        self.g.agent.random()
    }

    /// 条件に合うカードだけを取り出す
    pub fn only(&self, from: &[u8], filter: impl Fn(&Game, u8) -> bool) -> Cards {
        let from = from.iter().copied();
        from.filter(|&c| filter(self, c)).collect()
    }

    // ---- 盤面 ----

    /// 自分のフィールドのユニットの属性の数。無属性は `colorless` のときだけ数える
    pub fn colors(&self, colorless: bool) -> usize {
        let field = self.mine().field.into_iter();
        let bits = field.fold(0u8, |bits, u| bits | 1 << self.info(u).color);
        let hidden = if colorless { 0 } else { 1 << COLORLESS };
        (bits & !hidden).count_ones() as usize
    }
    pub fn has_color(&self, color: u8) -> bool {
        let field = &self.mine().field;
        field.iter().any(|&u| self.info(u).color == color)
    }
    /// 自分のフィールドに、その名前のユニットがいる
    pub fn has_unit(&self, title: &str) -> bool {
        let field = &self.mine().field;
        field.iter().any(|&u| self.info(u).title == title)
    }
    /// 自分のフィールドのユニットのうち、条件に合うもの
    pub fn allies(&self, filter: impl Fn(&Game, u8) -> bool) -> Cards {
        self.only(&self.mine().field, filter)
    }
    pub fn enemies(&self, filter: impl Fn(&Game, u8) -> bool) -> Cards {
        self.only(&self.theirs().field, filter)
    }
    fn sift(&self, from: &[u8], filter: impl Fn(&Info) -> bool) -> Cards {
        self.only(from, |g, c| filter(g.info(c)))
    }
    pub fn my_trash(&self, filter: impl Fn(&Info) -> bool) -> Cards {
        self.sift(&self.mine().trash, filter)
    }
    pub fn my_deck(&self, filter: impl Fn(&Info) -> bool) -> Cards {
        self.sift(&self.mine().deck, filter)
    }
    pub fn my_hand(&self, filter: impl Fn(&Info) -> bool) -> Cards {
        self.sift(&self.mine().hand, filter)
    }
    /// 最も BP の高いユニット。同じ BP なら複数になる
    pub fn strongest(&self, units: &[u8]) -> Cards {
        let max = units.iter().map(|&u| self.bp(u)).fold(f32::MIN, f32::max);
        self.only(units, |g, u| g.bp(u) == max)
    }
    /// 自分のフィールドの空き
    pub fn room(&self) -> usize {
        MAX_FIELD - self.mine().field.len()
    }
    /// 相手の手札・フィールド・トリガーゾーン
    pub fn enemy_cards(&self) -> Cards {
        let theirs = self.theirs();
        let cards = theirs.hand.into_iter().chain(theirs.field);
        cards.chain(theirs.trigger).collect()
    }
    /// EffectHelper.exceptSelf。ターンプレイヤーのユニットから並ぶ
    pub fn others(&self) -> Cards {
        let turn = self.turn_player();
        let first = self.player(turn).field.into_iter();
        first
            .chain(self.player(1 - turn).field)
            .filter(|&u| u != self.me)
            .collect()
    }

    // ---- 命令 ----

    pub fn damage(&mut self, uid: u8, value: f32) -> Flow<bool> {
        self.g.damage(self.s, self.me, uid, value, Cause::Effect)
    }
    /// あとで見分けられるように番号をつけたダメージ。番号は `mount` のものと重ねない
    pub fn marked_damage(&mut self, uid: u8, value: f32, code: u8) -> Flow<bool> {
        let origin = (self.me, code);
        self.g
            .damage_from(self.s, origin, uid, value, Cause::Effect)
    }
    pub fn marked(&self, uid: u8, code: u8) -> bool {
        let deltas = self.state.deltas(uid);
        deltas
            .iter()
            .any(|d| d.effect == Mod::Damage && d.code == code)
    }
    pub fn destroy(&mut self, uid: u8) -> Flow {
        self.g.destroy(self.s, self.me, uid, Cause::Effect)
    }
    pub fn delete(&mut self, uid: u8) -> Flow {
        self.g.delete(self.s, self.me, uid)
    }
    pub fn bounce(&mut self, uid: u8, to: Zone) -> Flow {
        self.g.bounce(self.s, self.me, uid, to)
    }
    pub fn relocate(&mut self, uid: u8, to: Zone) -> Flow {
        self.g.relocate(self.s, self.me, uid, to)
    }
    /// 基本 BP の増減
    pub fn base_bp(&mut self, uid: u8, value: f32) -> Flow<bool> {
        self.g.modify_bp(self.s, self.me, uid, value, None)
    }
    /// ターン終了時までの BP の増減
    pub fn turn_bp(&mut self, uid: u8, value: f32) -> Flow<bool> {
        let delta = Delta::new(Mod::Bp, value).turn_end();
        self.g.modify_bp(self.s, self.me, uid, value, Some(delta))
    }
    /// フィールド効果による BP の増減
    pub fn field_bp(&mut self, uid: u8, value: f32, from: Origin) -> Flow {
        let delta = Delta::new(Mod::Bp, value).from(from);
        self.g.modify_bp(self.s, self.me, uid, value, Some(delta))?;
        Ok(())
    }
    pub fn dynamic_bp(&mut self, uid: u8, formula: Formula, from: Origin) -> Flow {
        self.g.dynamic_bp(self.s, self.me, uid, formula, from)
    }
    pub fn dynamic_cost(&mut self, uid: u8, formula: Formula, from: Origin) {
        let value = self.evaluate(formula, uid);
        let delta = Delta::new(Mod::DynamicCost(formula), value).from(from);
        self.g.state.push_delta(uid, delta);
    }
    pub fn field_cost(&mut self, uid: u8, value: i32, from: Origin) {
        let delta = Delta::new(Mod::Cost, value as f32).from(from);
        self.g.state.push_delta(uid, delta);
    }
    /// 手札やトリガーゾーンのカードのレベルを、イベントを起こさずに上げる
    pub fn raise(&mut self, uid: u8, value: i8) {
        let card = self.g.state.card_mut(uid);
        card.lv = (card.lv + value).min(3);
    }
    /// カードのコストを増減する
    pub fn cost(&mut self, uid: u8, value: i32) {
        self.g
            .state
            .push_delta(uid, Delta::new(Mod::Cost, value as f32));
    }
    /// 期限のないキーワード能力を与える
    pub fn give(&mut self, uid: u8, keyword: Keyword) -> Flow {
        self.grant(uid, kw(keyword))
    }
    /// 期限や発生源を指定してキーワード能力を与える
    pub fn grant(&mut self, uid: u8, delta: Delta) -> Flow {
        self.g.keyword(self.s, self.me, uid, delta)
    }
    pub fn strip(&mut self, uid: u8, keyword: Keyword) {
        let keep = |d: &mut Delta| d.effect != Mod::Keyword(keyword);
        self.g.state.retain_deltas(uid, keep);
    }
    pub fn activate(&mut self, uid: u8, active: bool) {
        self.g.activate(self.me, uid, active);
    }
    pub fn speed_move(&mut self, uid: u8) {
        self.g.speed_move(uid);
    }
    pub fn clock(&mut self, uid: u8, value: i8) -> Flow {
        self.g.clock(self.s, self.me, uid, value, false)
    }
    pub fn cp(&mut self, player: u8, value: i32) {
        self.g.modify_cp(self.s, self.me, player, value);
    }
    pub fn purple(&mut self, player: u8, value: i32) {
        self.g.modify_purple(self.s, self.me, player, value);
    }
    pub fn life(&mut self, player: u8, value: i32) {
        self.g.modify_life(self.me, player, value);
    }
    pub fn summon(&mut self, uid: u8) -> Flow<bool> {
        self.g.summon(self.s, self.me, uid, false)
    }
    /// 新しいカードを作って自分のフィールドに【特殊召喚】する
    pub fn call(&mut self, id: &str) -> Flow {
        let unit = self.g.create(self.own(), id);
        self.summon(unit)?;
        Ok(())
    }
    /// 条件に合うカードをランダムに 1 枚、捨札から【特殊召喚】する
    pub fn raise_dead(&mut self, filter: impl Fn(&Info) -> bool) -> Flow {
        let targets = self.my_trash(filter);
        let Some(unit) = self.random_one(&targets) else {
            return Err(Stop::Thrown);
        };
        self.summon(unit)?;
        Ok(())
    }
    /// 【複製】して自分のフィールドに出す
    pub fn copy(&mut self, uid: u8) -> Flow<Option<u8>> {
        let own = self.own();
        self.g.copy_unit(self.s, self.me, uid, own)
    }

    // ---- 定型の効果 ----

    /// ハンデス。相手の手札をランダムに破壊する
    pub fn discard_theirs(&mut self, count: usize) -> Flow {
        let hand = self.theirs().hand;
        for card in self.random(&hand, count) {
            self.destroy(card)?;
        }
        Ok(())
    }

    /// 自分がカードを引く
    pub fn draw(&mut self, count: usize) {
        self.draw_for(self.own(), count);
    }
    pub fn draw_for(&mut self, player: u8, count: usize) {
        (0..count).for_each(|_| _ = self.g.draw(player));
    }

    /// EffectTemplate.reinforcements。条件に合うカードをデッキの上から探して引く
    pub fn fetch(&mut self, filter: impl Fn(&Info) -> bool) -> Flow<bool> {
        Ok(self.fetch_card(filter)?.is_some())
    }
    pub fn fetch_card(&mut self, filter: impl Fn(&Info) -> bool) -> Flow<Option<u8>> {
        self.fetch_for(self.own(), filter)
    }
    pub fn fetch_for(&mut self, player: u8, filter: impl Fn(&Info) -> bool) -> Flow<Option<u8>> {
        let player = self.player(player);
        if player.hand.len() >= MAX_HAND {
            return Ok(None);
        }
        let deck = player.deck.iter().copied();
        let Some(uid) = deck.into_iter().find(|&c| filter(self.info(c))) else {
            return Ok(None);
        };
        self.relocate(uid, Zone::Hand)?;
        Ok(Some(uid))
    }
    /// Effect.make。新しいカードを自分の手札に作る
    pub fn make(&mut self, id: &str) {
        let catalog = self.db.find(id).expect("カタログにないカード");
        self.make_catalog(catalog);
    }
    /// 【species】を持つすべてのカードからランダムに選んで手札に作る
    pub fn make_random(&mut self, species: Species, count: usize) {
        let pool = &self.db.members[species as usize];
        let list: List<u16, 160> = pool.iter().copied().collect();
        let mut list = self.g.shuffled(list);
        list.truncate(count);
        list.into_iter()
            .for_each(|catalog| self.make_catalog(catalog));
    }
    fn make_catalog(&mut self, catalog: u16) {
        let own = self.own();
        if self.mine().hand.len() < MAX_HAND {
            let uid = self.g.state.create(self.g.db, own, catalog);
            self.g.state.put(uid, Zone::Hand);
        }
    }

    /// 条件に合うカードをランダムに 1 枚、捨札から手札に加える
    pub fn salvage(&mut self, filter: impl Fn(&Info) -> bool) -> Flow {
        self.gain(self.my_trash(filter))
    }
    /// 条件に合うカードをランダムに 1 枚、デッキから手札に加える
    pub fn tutor(&mut self, filter: impl Fn(&Info) -> bool) -> Flow {
        self.gain(self.my_deck(filter))
    }
    fn gain(&mut self, from: Cards) -> Flow {
        match self.random_one(&from) {
            Some(card) => self.relocate(card, Zone::Hand),
            None => Ok(()),
        }
    }

    /// 属性の異なる【species】を 2 枚引く
    pub fn fetch_two_colors(&mut self, species: Species) -> Flow {
        let colors: List<u8, 5> = (1..=5).collect();
        let mut found = 0;
        for color in self.g.shuffled(colors) {
            found += self.fetch(|i| i.is(species) && i.color == color)? as i32;
            if found >= 2 {
                break;
            }
        }
        Ok(())
    }

    /// EffectTemplate.revive。捨札から選んで回収する
    pub fn revive(&mut self, count: usize) -> Flow {
        let Player { hand, trash, .. } = *self.mine();
        if hand.len() >= MAX_HAND || trash.is_empty() {
            return Ok(());
        }
        for card in self.select_n(self.own(), &trash, count)? {
            self.relocate(card, Zone::Hand)?;
        }
        Ok(())
    }

    /// EffectTemplate.reincarnate（武身転生）
    pub fn reincarnate(&mut self) -> Flow {
        let cost = self.info(self.me).cost;
        let deck = self.mine().deck;
        let targets = self.only(&deck, |g, c| {
            g.is(c, Species::武身) && (cost..=cost + 1).contains(&g.info(c).cost)
        });
        let target = self.random_one(&targets);
        if let Some(target) = target {
            if self.mine().field.len() < MAX_FIELD && self.info(target).unit() {
                self.summon(target)?;
                self.bounce(self.me, Zone::Deck)?;
            }
        }
        Ok(())
    }

    /// EffectTemplate.virusInject。前のウィルスは新しいウィルスに置き換わる
    pub fn inject(&mut self, player: u8, virus: &str) -> Flow {
        if !self.virus_injectable(player) {
            return Ok(());
        }
        for uid in self.player(player).field {
            if self.info(uid).kind == Kind::Virus {
                self.g.state.take(uid);
            }
        }
        let uid = self.g.create(player, virus);
        self.summon(uid)?;
        let life = Delta::new(Mod::Life, 0.0).until(Event::TurnEnd, 2);
        self.g.state.push_delta(uid, life.owners_turn());
        for keyword in [Keyword::攻撃禁止, Keyword::防御禁止] {
            self.g.keyword(self.s, uid, uid, kw(keyword))?;
        }
        Ok(())
    }

    /// EffectHelper.combo。このターンに自分が行ったこと
    pub fn did(&self, include_self: bool, filter: impl Fn(&Info) -> bool) -> bool {
        self.state.histories.iter().any(|h| {
            h.did == Did::Drive
                && (include_self || h.birth != self.card(self.me).birth)
                && h.owner == self.own()
                && filter(&self.db.cards[h.catalog as usize])
        })
    }

    /// 【武身】のターン開始時の能力。相手ターンでは【武身】が 4 体以上必要
    pub fn blades_ready(&self) -> bool {
        self.my_turn() || self.count(self.own(), Species::武身) >= 4
    }

    /// 【武身】の共通の能力。相手ターンの終わりに武身転生する
    pub fn rebirth(&mut self) -> Flow {
        if self.my_turn() {
            Ok(())
        } else {
            self.reincarnate()
        }
    }
    /// 【武身】のターン開始時の能力
    pub fn when_ready(&mut self, ability: fn(&mut Self) -> Flow) -> Flow {
        if self.blades_ready() {
            ability(self)
        } else {
            Ok(())
        }
    }

    /// GREEN_COMBO: コスト `cost` 以上の緑のユニットかインターセプトを使用した
    pub fn green_combo(&self, cost: i32) -> bool {
        self.did(false, |i| {
            i.color == crate::db::GREEN && i.cost >= cost && (i.body() || i.kind == Kind::Intercept)
        })
    }

    // ---- フィールド効果 ----

    /// PermanentEffect.mount。条件を満たす対象に補正を与え、満たさなくなれば取り除く。
    /// `code` は 1 体のユニットが複数の効果を持つときに見分けるための番号
    pub fn mount(
        &mut self,
        code: u8,
        to: To,
        condition: impl Fn(&Self, u8) -> bool,
        effect: impl Fn(&mut Self, u8, Origin) -> Flow,
    ) -> Flow {
        let origin = (self.me, code);
        let targets: List<u8, 16> = match to {
            To::Me => [self.me].into_iter().collect(),
            To::Owns => self.mine().field.into_iter().collect(),
            To::Opponents => self.theirs().field.into_iter().collect(),
            To::Both => {
                let turn = self.turn_player();
                let first = self.player(turn).field.into_iter();
                first.chain(self.player(1 - turn).field).collect()
            }
            To::OwnsHand => self.mine().hand,
            To::OpponentsHand => self.theirs().hand,
            To::OpponentsTrigger => self.theirs().trigger.into_iter().collect(),
        };
        for uid in targets {
            let ours = |d: &Delta| (d.source, d.code) == origin;
            let mounted = self.state.deltas(uid).iter().any(ours);
            if condition(self, uid) {
                if !mounted {
                    effect(self, uid, origin)?;
                }
            } else if mounted {
                self.g.state.retain_deltas(uid, |d| !ours(d));
            }
        }
        Ok(())
    }
}
