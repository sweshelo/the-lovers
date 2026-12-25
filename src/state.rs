//! 盤面。ポインタもヒープも持たない固定長データなので、`clone()` は単なる memcpy になる。

pub use crate::agent::Cards;
use crate::db::{Db, Species};
pub use crate::list::List;

/// カードの置き場の数。複製・作成・山札の作り直しで生まれるカードもここに入る
pub const CARDS: usize = 240;
/// 補正を持つカードの最大数と、1 枚が持つ補正の最大数
const SLOTS: usize = 48;
const DELTAS: usize = 24;
pub const NONE: u8 = u8::MAX;
/// `Ctx::mount` の番号と重ならない、フィールド効果ではない補正の番号
pub const NO_CODE: u8 = u8::MAX;

pub const MAX_LIFE: i32 = 8;
pub const MAX_HAND: usize = 7;
pub const MAX_FIELD: usize = 5;
pub const MAX_TRIGGER: usize = 4;
pub const MAX_CP: i32 = 12;
pub const LAST_ROUND: i32 = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum Zone {
    #[default]
    Nowhere,
    Deck,
    Hand,
    Field,
    Trigger,
    Trash,
    Delete,
    Called,
    Joker,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum Event {
    /// どのイベントでもない（Delta の期限なしを表す）
    #[default]
    Never,
    Drive,
    ClockUp,
    ClockDown,
    Overclock,
    Attack,
    Block,
    Battle,
    PlayerAttack,
    Win,
    Damage,
    Break,
    Delete,
    Bounce,
    Handes,
    Lost,
    Move,
    ExtraSummon,
    Boot,
    Joker,
    ModifyCp,
    ModifyPurple,
    TurnStart,
    TurnEnd,
    Intercept,
    Trigger,
    PostBattle,
    /// 名前が `_` で始まるその他の内部イベント。反応するカードはない
    Internal,
}
pub const EVENTS: usize = Event::Internal as usize + 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Keyword {
    行動制限,
    不屈,
    貫通,
    無我の境地,
    固着,
    加護,
    次元干渉,
    呪縛,
    不滅,
    王の治癒力,
    秩序の盾,
    沈黙,
    強制防御,
    攻撃禁止,
    防御禁止,
    破壊効果耐性,
    消滅効果耐性,
    進化禁止,
    セレクトハック,
    狂戦士,
    神託,
    オーバーヒート,
    沈黙効果耐性,
    撤退禁止,
    起動,
}

pub const KEYWORDS: [Keyword; 25] = {
    use Keyword::*;
    [
        行動制限,
        不屈,
        貫通,
        無我の境地,
        固着,
        加護,
        次元干渉,
        呪縛,
        不滅,
        王の治癒力,
        秩序の盾,
        沈黙,
        強制防御,
        攻撃禁止,
        防御禁止,
        破壊効果耐性,
        消滅効果耐性,
        進化禁止,
        セレクトハック,
        狂戦士,
        神託,
        オーバーヒート,
        沈黙効果耐性,
        撤退禁止,
        起動,
    ]
};

/// 状況に応じて変わる数値。TS 版ではクロージャだが、盤面を複製できるよう列挙にする
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Formula {
    /// ラウンド数
    Round,
    /// ラウンド数 × 1000
    RoundX1000,
    /// 失ったライフ × 1000
    LostLifeX1000,
    /// 自分のフィールドのユニット数 × 500
    FieldX500,
    /// 自分のフィールドの【種族】の数 × 係数
    Allies(Species, i16),
    /// 自分のフィールドの、どちらかの種族を持つユニットの数 × 1000
    EitherX1000(Species, Species),
    /// 自分の捨札にあるその属性のカードの数 × -1
    TrashColor(u8),
    /// 自分の捨札の【種族】の数 × -1
    TrashSpecies(Species),
    /// 両者のトリガーゾーンのカードの数 × -1
    Triggers,
    /// 両者のトリガーゾーンのカードの数 × 1000
    TriggersX1000,
    /// 両者のフィールドの行動済みのユニットの数 × -1
    Resting,
    /// 両者のフィールドの【沈黙】を持つユニットの数 × -1
    Silenced,
    /// 自分の手札の枚数 × -1
    Hand,
    /// 自分の消滅したカードの枚数 × -1
    Deleted,
}

/// 次元干渉でブロックできない相手
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum Barrier {
    /// 指定コスト以上のユニット
    #[default]
    Cost,
    Everyone,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mod {
    #[default]
    Nothing,
    Keyword(Keyword),
    Bp,
    DynamicBp(Formula),
    Damage,
    Cost,
    DynamicCost(Formula),
    Death,
    Life,
    Banned,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Delta {
    pub effect: Mod,
    /// BP・コスト・ダメージの値。次元干渉ではコスト
    pub value: f32,
    /// `event` が `count` 回起きると消える
    pub event: Event,
    pub count: i8,
    pub barrier: Barrier,
    /// フィールド効果の発生源と、発生源の中での識別番号
    pub source: u8,
    pub code: u8,
    pub only_owners_turn: bool,
    /// 領域を移動しても残る
    pub permanent: bool,
}

impl Delta {
    pub fn new(effect: Mod, value: f32) -> Self {
        Self {
            effect,
            value,
            source: NONE,
            ..Self::default()
        }
    }
    pub fn until(mut self, event: Event, count: i8) -> Self {
        (self.event, self.count) = (event, count);
        self
    }
    pub fn turn_end(self) -> Self {
        self.until(Event::TurnEnd, 1)
    }
    pub fn owners_turn(mut self) -> Self {
        self.only_owners_turn = true;
        self
    }
    pub fn permanent(mut self) -> Self {
        self.permanent = true;
        self
    }
    pub fn from(mut self, (source, code): (u8, u8)) -> Self {
        (self.source, self.code) = (source, code);
        self
    }
}

/// 発生源も期限も同じ補正を 1 つにまとめる。まとめても合計値と消える時期は変わらない
fn compact(list: &mut List<Delta, DELTAS>) {
    let mut merged: List<Delta, DELTAS> = List::default();
    for delta in *list {
        let same = |d: &&mut Delta| {
            let value = d.value;
            **d == Delta { value, ..delta }
        };
        let additive = matches!(delta.effect, Mod::Bp | Mod::Damage | Mod::Cost);
        match merged.iter_mut().find(same) {
            Some(kept) if additive => kept.value += delta.value,
            Some(kept) if kept.value == delta.value => {}
            _ => merged.push(delta),
        }
    }
    *list = merged;
}

#[derive(Clone, Copy, Default)]
pub struct Card {
    pub catalog: u16,
    /// 生成された順番。置き場は使い回すため、同じカードかどうかはこれで分かる
    pub birth: u16,
    pub owner: u8,
    pub lv: i8,
    pub zone: Zone,
    pub generation: u8,
    pub remain: u8,
    pub active: bool,
    pub overclocked: bool,
    pub copy: bool,
    pub booted: bool,
    slot: u8,
    /// 離脱が確定したユニットの行き先と、離脱を引き起こした Stack
    pub leaving: Option<(Zone, u16)>,
    pub bp: f32,
}

#[derive(Clone, Copy, Default)]
pub struct Player {
    pub life: i32,
    pub cp: i32,
    pub gauge: f32,
    pub purple: i32,
    /// 紫ゲージが一度でも増減した（TS 版で undefined でなくなった）
    pub purple_seen: bool,
    pub deck: Cards,
    pub trash: Cards,
    pub delete: Cards,
    pub hand: List<u8, 16>,
    pub field: List<u8, 8>,
    pub trigger: List<u8, 8>,
    pub called: List<u8, 8>,
    pub jokers: List<u8, 2>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Did {
    #[default]
    Drive,
    Boot,
    Joker,
}

/// このターンに行われたこと
#[derive(Clone, Copy, Default)]
pub struct History {
    pub did: Did,
    pub birth: u16,
    pub generation: u8,
    pub owner: u8,
    pub catalog: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GameOver {
    /// 勝者。引き分けなら None
    pub winner: Option<u8>,
    pub by_limit: bool,
}

pub struct State {
    pub cards: [Card; CARDS],
    deltas: [List<Delta, DELTAS>; SLOTS],
    slots: u64,
    pub players: [Player; 2],
    pub library: [[u16; 40]; 2],
    pub histories: List<History, 64>,
    pub first: u8,
    /// 0 ならマリガン中
    pub turn: u16,
    pub stacks: u16,
    born: u16,
    cursor: u8,
    /// 盤面が変わるたびに増える番号と、常時効果をかけ直しても何も変わらないと分かっている番号
    version: u32,
    settled: u32,
    pub over: Option<GameOver>,
}

impl Clone for State {
    fn clone(&self) -> Self {
        Self { ..*self }
    }
    /// 使われている補正の置き場だけを写すので、`clone` より速い
    fn clone_from(&mut self, source: &Self) {
        let mut used = source.slots;
        while used != 0 {
            let slot = used.trailing_zeros() as usize;
            self.deltas[slot] = source.deltas[slot];
            used &= used - 1;
        }
        self.slots = source.slots;
        self.cards = source.cards;
        self.players = source.players;
        self.library = source.library;
        self.histories = source.histories;
        self.first = source.first;
        self.turn = source.turn;
        self.stacks = source.stacks;
        self.born = source.born;
        self.cursor = source.cursor;
        self.version = source.version;
        self.settled = source.settled;
        self.over = source.over;
    }
}

impl State {
    /// `decks` は上から順に並んだ山札
    pub fn new(db: &Db, decks: &[Vec<u16>; 2], jokers: &[Vec<u16>; 2], first: u8) -> Self {
        let mut state = Self {
            cards: [Card {
                slot: NONE,
                ..Card::default()
            }; CARDS],
            deltas: [List::default(); SLOTS],
            slots: 0,
            players: [Player {
                life: MAX_LIFE,
                ..Player::default()
            }; 2],
            library: [[0; 40]; 2],
            histories: List::default(),
            first,
            turn: 0,
            stacks: 0,
            born: 0,
            cursor: 0,
            version: 1,
            settled: 0,
            over: None,
        };
        for owner in 0..2 {
            for (i, &catalog) in decks[owner].iter().enumerate() {
                state.library[owner][i] = catalog;
                let uid = state.create(db, owner as u8, catalog);
                state.put(uid, Zone::Deck);
            }
            for &catalog in &jokers[owner] {
                let uid = state.create(db, owner as u8, catalog);
                state.card_mut(uid).zone = Zone::Joker;
                state.players[owner].jokers.push(uid);
            }
        }
        state
    }

    /// 新しいカードを作る。まだどの領域にも属さない
    pub fn create(&mut self, db: &Db, owner: u8, catalog: u16) -> u8 {
        // 空いたばかりの置き場は、まだ補正の発生源として参照されていることがあるので最後に回す
        while self.cards[self.cursor as usize].zone != Zone::Nowhere {
            self.cursor = (self.cursor + 1) % CARDS as u8;
        }
        let uid = self.cursor as usize;
        self.cursor = (self.cursor + 1) % CARDS as u8;
        self.clear_deltas(uid as u8);
        let info = &db.cards[catalog as usize];
        self.cards[uid] = Card {
            catalog,
            birth: self.born,
            owner,
            lv: 1,
            generation: 1,
            remain: info.uses,
            active: true,
            slot: NONE,
            bp: info.bp[0],
            ..Card::default()
        };
        self.born = self.born.wrapping_add(1);
        uid as u8
    }

    pub fn round(&self) -> i32 {
        (self.turn as i32 + 1) / 2
    }
    pub fn turn_player(&self) -> u8 {
        ((self.turn + self.first as u16 + 1) % 2) as u8
    }
    pub fn card(&self, uid: u8) -> &Card {
        &self.cards[uid as usize]
    }
    pub fn card_mut(&mut self, uid: u8) -> &mut Card {
        self.touch();
        &mut self.cards[uid as usize]
    }
    pub fn player_mut(&mut self, index: u8) -> &mut Player {
        self.touch();
        &mut self.players[index as usize]
    }

    /// 盤面を直接書き換えたことを知らせる。`card_mut` などを通す場合は自動で呼ばれる
    pub fn touch(&mut self) {
        self.version = self.version.wrapping_add(1);
    }
    pub fn version(&self) -> u32 {
        self.version
    }
    /// 今の盤面では、常時効果をかけ直しても何も変わらない
    pub fn settled(&self) -> bool {
        self.settled == self.version
    }
    pub fn settle(&mut self) {
        self.settled = self.version;
    }

    pub fn on_field(&self, uid: u8) -> bool {
        self.card(uid).zone == Zone::Field
    }

    // ---- 補正 ----

    pub fn deltas(&self, uid: u8) -> &[Delta] {
        match self.card(uid).slot {
            NONE => &[],
            slot => &self.deltas[slot as usize],
        }
    }
    pub fn deltas_mut(&mut self, uid: u8) -> &mut [Delta] {
        self.touch();
        match self.card(uid).slot {
            NONE => &mut [],
            slot => &mut self.deltas[slot as usize],
        }
    }
    pub fn push_delta(&mut self, uid: u8, delta: Delta) {
        self.touch();
        let slot = match self.card(uid).slot {
            NONE => {
                let slot = self.slots.trailing_ones() as u8;
                self.slots |= 1 << slot;
                self.deltas[slot as usize].clear();
                self.card_mut(uid).slot = slot;
                slot
            }
            slot => slot,
        };
        let list = &mut self.deltas[slot as usize];
        if list.is_full() {
            compact(list);
            assert!(!list.is_full(), "1 枚のカードが持てる補正の数を超えた");
        }
        list.push(delta);
    }
    /// `keep` が書き換えてよいのは `count` だけ
    pub fn retain_deltas(&mut self, uid: u8, keep: impl FnMut(&mut Delta) -> bool) {
        let slot = self.card(uid).slot;
        if slot != NONE {
            let list = &mut self.deltas[slot as usize];
            let before = list.len();
            list.retain(keep);
            let after = list.len();
            if after == 0 {
                self.clear_deltas(uid);
            } else if after != before {
                self.touch();
            }
        }
    }
    pub fn clear_deltas(&mut self, uid: u8) {
        let slot = std::mem::replace(&mut self.cards[uid as usize].slot, NONE);
        if slot != NONE {
            self.touch();
            self.slots &= !(1 << slot);
        }
    }
    pub fn copy_deltas(&self, uid: u8) -> List<Delta, DELTAS> {
        match self.card(uid).slot {
            NONE => List::default(),
            slot => self.deltas[slot as usize],
        }
    }

    pub fn bp(&self, uid: u8) -> f32 {
        self.deltas(uid)
            .iter()
            .fold(self.card(uid).bp, |bp, d| match d.effect {
                Mod::Bp | Mod::DynamicBp(_) => bp + d.value,
                Mod::Damage => bp - d.value,
                _ => bp,
            })
    }

    pub fn has(&self, uid: u8, keyword: Keyword) -> bool {
        let deltas = self.deltas(uid);
        let find = |k| deltas.iter().any(|d| d.effect == Mod::Keyword(k));
        match keyword {
            Keyword::沈黙 | Keyword::行動制限 | Keyword::起動 => find(keyword),
            _ => find(keyword) && !find(Keyword::沈黙),
        }
    }

    /// Card.reset / Unit.reset
    pub fn reset(&mut self, db: &Db, uid: u8, force: bool) {
        if force {
            self.clear_deltas(uid);
        } else {
            self.retain_deltas(uid, |d| d.permanent);
        }
        let card = self.card_mut(uid);
        card.lv = 1;
        card.generation = card.generation.wrapping_add(1);
        card.bp = 0.0;
        card.active = false;
        card.overclocked = false;
        card.leaving = None;
        card.booted = false;
        card.remain = db.cards[card.catalog as usize].uses;
    }

    // ---- 領域 ----

    pub fn take(&mut self, uid: u8) {
        let Card { owner, zone, .. } = *self.card(uid);
        let player = &mut self.players[owner as usize];
        match zone {
            Zone::Nowhere | Zone::Joker => {}
            Zone::Deck => player.deck.retain(|c| *c != uid),
            Zone::Hand => player.hand.retain(|c| *c != uid),
            Zone::Field => player.field.retain(|c| *c != uid),
            Zone::Trigger => player.trigger.retain(|c| *c != uid),
            Zone::Trash => player.trash.retain(|c| *c != uid),
            Zone::Delete => player.delete.retain(|c| *c != uid),
            Zone::Called => player.called.retain(|c| *c != uid),
        }
        self.card_mut(uid).zone = Zone::Nowhere;
    }

    pub fn put(&mut self, uid: u8, zone: Zone) {
        self.card_mut(uid).zone = zone;
        let player = &mut self.players[self.cards[uid as usize].owner as usize];
        match zone {
            Zone::Nowhere | Zone::Joker => {}
            Zone::Deck => player.deck.push(uid),
            Zone::Hand => player.hand.push(uid),
            Zone::Field => player.field.push(uid),
            Zone::Trigger => player.trigger.push(uid),
            Zone::Trash => player.trash.push(uid),
            Zone::Delete => player.delete.push(uid),
            Zone::Called => player.called.push(uid),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_keeps_totals() {
        let damage = |source| {
            Delta::new(Mod::Damage, 1000.0)
                .turn_end()
                .from((source, NO_CODE))
        };
        let keyword = Delta::new(Mod::Keyword(Keyword::加護), 0.0);
        let mut list: List<Delta, DELTAS> = List::default();
        for source in [1, 2, 1, 1, 2] {
            list.push(damage(source));
        }
        list.push(keyword);
        list.push(keyword);
        compact(&mut list);
        let values: Vec<f32> = list.iter().map(|d| d.value).collect();
        assert_eq!(values, [3000.0, 2000.0, 0.0]);
    }
}
