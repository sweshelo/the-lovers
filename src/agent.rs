//! エンジンが外に問い合わせるもの（選択と乱数）。

use crate::list::List;
use crate::state::State;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stop {
    /// 選択が必要になった。呼び出し側が答えを足して操作の先頭からやり直す
    NeedChoice,
    /// 勝敗が決まった
    GameOver,
    /// TS 版が例外を投げる状況。効果の途中で打ち切り、呼び出し元の catch 相当の場所で握りつぶす
    Thrown,
    /// 残りの戦闘前の処理をすべて打ち切って、戦闘の結果に進む
    Parried,
}

pub type Flow<T = ()> = Result<T, Stop>;

/// カード番号（または選択肢の番号）の一覧
pub type Cards = List<u8, 96>;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ask {
    /// 使用するインターセプト（見送り可）
    Intercept,
    /// ブロックするユニット
    Block,
    /// 効果の対象にするユニット
    Unit,
    /// カード（複数枚のことがある）
    Card,
    /// 選略・選告。`options` はカード番号ではなく選択肢の番号
    Choice,
}

#[derive(Clone, Copy)]
pub struct Prompt {
    pub ask: Ask,
    pub player: u8,
    pub options: Cards,
    pub count: usize,
    pub cancelable: bool,
}

impl Prompt {
    /// 答えが 1 通りしかない
    pub fn is_forced(&self) -> bool {
        !self.cancelable && self.options.len() <= self.count
    }
}

pub trait Agent {
    /// `state` は選択の時点の盤面（効果の処理中のことがある）
    fn choose(&mut self, state: &State, prompt: &Prompt) -> Flow<Cards>;
    /// [0, 1) の乱数
    fn random(&mut self) -> f64;
}

#[derive(Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn draw(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    pub fn unit(&mut self) -> f64 {
        (self.draw() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn below(&mut self, n: usize) -> usize {
        (((self.draw() >> 32) * n as u64) >> 32) as usize
    }
}

pub fn random_answer(rng: &mut Rng, prompt: &Prompt) -> Cards {
    let mut picks = Cards::default();
    if prompt.cancelable && rng.unit() >= 0.5 {
        return picks;
    }
    let mut rest = prompt.options;
    while picks.len() < prompt.count && !rest.is_empty() {
        let index = rng.below(rest.len());
        picks.push(rest.remove(index));
    }
    picks
}

/// その場でランダムに答えるエージェント（ロールアウト用）
pub struct Inline {
    pub rng: Rng,
    pub decisions: u64,
}

impl Inline {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Rng(seed),
            decisions: 0,
        }
    }
}

impl Agent for Inline {
    fn choose(&mut self, _: &State, prompt: &Prompt) -> Flow<Cards> {
        if !prompt.is_forced() {
            self.decisions += 1;
        }
        Ok(random_answer(&mut self.rng, prompt))
    }
    fn random(&mut self) -> f64 {
        self.rng.unit()
    }
}

/// 外部（ニューラルネットや探索）に選択を委ねるエージェント。
/// 用意された答えが尽きたら `NeedChoice` で中断し、問い合わせを `pending` に残す。
pub struct Tape {
    pub rng: Rng,
    pub answers: Vec<Cards>,
    pub cursor: usize,
    pub pending: Option<Prompt>,
}

impl Agent for Tape {
    fn choose(&mut self, _: &State, prompt: &Prompt) -> Flow<Cards> {
        if prompt.is_forced() {
            return Ok(prompt.options);
        }
        if let Some(answer) = self.answers.get(self.cursor) {
            self.cursor += 1;
            return Ok(*answer);
        }
        self.pending = Some(*prompt);
        Err(Stop::NeedChoice)
    }
    fn random(&mut self) -> f64 {
        self.rng.unit()
    }
}
