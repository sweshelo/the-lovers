//! カードの静的な情報と、効果の登録。

use crate::agent::Flow;
use crate::ctx::Ctx;
use crate::game::Game;
use crate::state::{Event, EVENTS};
use std::collections::HashMap;

pub const RED: u8 = 1;
pub const YELLOW: u8 = 2;
pub const BLUE: u8 = 3;
pub const GREEN: u8 = 4;
pub const PURPLE: u8 = 5;
pub const COLORLESS: u8 = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Unit,
    Advanced,
    Virus,
    Trigger,
    Intercept,
    Joker,
}

macro_rules! species {
    ($($name:ident)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[repr(u8)]
        pub enum Species { $($name,)* }
        const SPECIES: &[(&str, Species)] = &[$((stringify!($name), Species::$name),)*];
    };
}
species! {
    ウィルス ドラゴン 不死 侍 四聖獣 天使 巨人 忍者 悪魔 戦士 昆虫 機械 武身 海洋 獣 珍獣 盗賊 神 神獣 精霊 舞姫 英雄 道化師 魔導士
}

/// `on〜Self` / `on〜` / `on〜InTrash` / `fieldEffect` / `handEffect`
pub type On = fn(&mut Ctx) -> Flow;
/// `check〜`
pub type Check = fn(&Ctx) -> bool;
/// `isBootable` / `checkJoker`。引数は起動するユニット、またはジョーカー
pub type Usable = fn(&Game, u8) -> bool;

/// 1 枚分の効果。TS 版の 1 カード 1 ファイルに相当する
#[derive(Default)]
pub struct Def {
    pub id: &'static str,
    on_self: Vec<(Event, On)>,
    on: Vec<(Event, On)>,
    in_trash: Vec<(Event, On)>,
    check: Vec<(Event, Check)>,
    field: Option<On>,
    hand: Option<On>,
    usable: Option<Usable>,
}

pub fn card(id: &'static str) -> Def {
    Def {
        id,
        ..Def::default()
    }
}

impl Def {
    pub fn on_self(mut self, event: Event, run: On) -> Self {
        self.on_self.push((event, run));
        self
    }
    pub fn on(mut self, event: Event, run: On) -> Self {
        self.on.push((event, run));
        self
    }
    pub fn in_trash(mut self, event: Event, run: On) -> Self {
        self.in_trash.push((event, run));
        self
    }
    /// トリガー・インターセプトの `check〜` と `on〜` の組
    pub fn react(mut self, event: Event, check: Check, run: On) -> Self {
        self.check.push((event, check));
        self.on.push((event, run));
        self
    }
    pub fn field(mut self, run: On) -> Self {
        self.field = Some(run);
        self
    }
    pub fn hand(mut self, run: On) -> Self {
        self.hand = Some(run);
        self
    }
    pub fn usable(mut self, check: Usable) -> Self {
        self.usable = Some(check);
        self
    }
}

pub struct Info {
    pub id: String,
    pub title: String,
    /// 効果の実体があるカードの ID。効果がなければ `-`
    pub effect: String,
    pub kind: Kind,
    pub color: u8,
    pub cost: i32,
    pub cost_range: (i32, i32),
    pub bp: [f32; 3],
    /// 同名カードかどうかの比較に使う番号
    pub name: u16,
    /// 効果で使われる前に使用できる回数
    pub uses: u8,
    /// ジョーカーの使用に必要なゲージ
    pub gauge: f32,
    pub jeanne: bool,
    /// 効果が移植済み（または効果を持たない）
    pub ported: bool,
    /// 種族のビット集合
    pub species: u32,
    /// カタログに書かれた順の種族
    pub species_order: Vec<Species>,
    /// 反応しうるイベントのビット集合。関数表を引く前にこれで弾く
    pub reacts: u32,
    pub on_self: [Option<On>; EVENTS],
    pub on: [Option<On>; EVENTS],
    pub in_trash: [Option<On>; EVENTS],
    pub check: [Option<Check>; EVENTS],
    pub field: Option<On>,
    pub hand: Option<On>,
    pub usable: Option<Usable>,
}

impl Info {
    pub fn has_effect(&self) -> bool {
        let used = |list: &[Option<On>]| list.iter().any(Option::is_some);
        used(&self.on_self)
            || used(&self.on)
            || used(&self.in_trash)
            || self.field.is_some()
            || self.hand.is_some()
    }
    pub fn is(&self, species: Species) -> bool {
        self.species & (1 << species as u8) != 0
    }
    /// TS 版の `instanceof Unit`（進化・ウィルスを含む）
    pub fn unit(&self) -> bool {
        matches!(self.kind, Kind::Unit | Kind::Advanced | Kind::Virus)
    }
    /// カタログの種別が unit か advanced_unit
    pub fn body(&self) -> bool {
        matches!(self.kind, Kind::Unit | Kind::Advanced)
    }
    pub fn boots(&self) -> bool {
        self.on_self[Event::Boot as usize].is_some()
    }
}

pub struct Db {
    pub cards: Vec<Info>,
    /// 種族ごとの、カタログ順のカード
    pub members: Vec<Vec<u16>>,
    ids: HashMap<String, u16>,
}

impl Db {
    /// `tools/dump.ts` が書き出すタブ区切りの一覧（data/cards.tsv）を読む
    pub fn parse(text: &str) -> Self {
        let defs: HashMap<&str, Def> = crate::cards::all().into_iter().map(|d| (d.id, d)).collect();
        let cards: Vec<Info> = text.lines().map(|line| parse_line(line, &defs)).collect();
        for id in defs.keys() {
            assert!(
                cards.iter().any(|c| c.effect == *id),
                "カタログにない効果: {id}"
            );
        }
        let ids = cards
            .iter()
            .enumerate()
            .map(|(i, c)| (c.id.clone(), i as u16))
            .collect();
        let members = |species: usize| {
            let ids = 0..cards.len() as u16;
            ids.filter(|&i| cards[i as usize].species & (1 << species) != 0)
                .collect()
        };
        Self {
            members: (0..SPECIES.len()).map(members).collect(),
            cards,
            ids,
        }
    }

    pub fn find(&self, id: &str) -> Option<u16> {
        self.ids.get(id).copied()
    }
}

fn parse_line(line: &str, defs: &HashMap<&str, Def>) -> Info {
    let f: Vec<&str> = line.split('\t').collect();
    let int = |i: usize| f[i].parse::<i32>().unwrap();
    let effect = f[12];
    let mut info = Info {
        id: f[0].into(),
        title: f[13].into(),
        effect: effect.into(),
        kind: match f[1] {
            "unit" => Kind::Unit,
            "advanced_unit" => Kind::Advanced,
            "virus" => Kind::Virus,
            "trigger" => Kind::Trigger,
            "intercept" => Kind::Intercept,
            "joker" => Kind::Joker,
            other => panic!("未対応の種別: {other}"),
        },
        color: int(2) as u8,
        cost: int(3),
        cost_range: (int(4), int(5)),
        bp: [6, 7, 8].map(|i| f[i].parse().unwrap()),
        name: int(9) as u16,
        uses: int(10) as u8,
        gauge: f[11].parse().unwrap(),
        jeanne: f[13] == "戦女神ジャンヌダルク",
        ported: effect == "-",
        species: 0,
        species_order: Vec::new(),
        reacts: 0,
        on_self: [None; EVENTS],
        on: [None; EVENTS],
        in_trash: [None; EVENTS],
        check: [None; EVENTS],
        field: None,
        hand: None,
        usable: None,
    };
    for name in f[14].split(',').filter(|s| !s.is_empty()) {
        let (_, species) = *SPECIES.iter().find(|(s, _)| *s == name).unwrap();
        info.species |= 1 << species as u8;
        info.species_order.push(species);
    }
    if let Some(def) = defs.get(effect) {
        info.ported = true;
        for &(event, run) in &def.on_self {
            info.on_self[event as usize] = Some(run);
        }
        for &(event, run) in &def.on {
            info.on[event as usize] = Some(run);
            info.reacts |= 1 << event as u32;
        }
        for &(event, run) in &def.in_trash {
            info.in_trash[event as usize] = Some(run);
        }
        for &(event, run) in &def.check {
            info.check[event as usize] = Some(run);
        }
        (info.field, info.hand, info.usable) = (def.field, def.hand, def.usable);
    }
    info
}
