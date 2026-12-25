//! TS 版（the-fool）との差分テスト。`tools/dump.ts` が書き出した対局を 1 手ずつ再生する。
//!
//! 対局ファイルは 1 行 1 項目で、行頭の文字が種類を表す。
//! カードは TS 版で生成された順の番号（`Card::birth`）で表す。
//!
//! - `G 先攻 山札0 ジョーカー0 山札1 ジョーカー1`: 対局の開始。カードは data/cards.tsv の行番号
//! - `A 操作 カード,...`: 操作
//! - `R 乱数,...` / `P 候補/答え;...`: その操作の間に使われた乱数と選択
//! - `S ターン 状態0 状態1`: 操作後の状態
//! - `E 理由 勝者`: 次の操作で決着がついた

use crate::agent::*;
use crate::db::Db;
use crate::game::{Action, Game};
use crate::state::*;
use std::fmt::Write;

type Births = Vec<u16>;

/// TS 版の乱数と答えをそのまま返し、候補が食い違えば記録するエージェント
struct Replay {
    randoms: std::vec::IntoIter<f64>,
    prompts: std::vec::IntoIter<(Births, Births)>,
    mismatch: Option<String>,
}

impl Replay {
    fn report(&mut self, problem: String) {
        self.mismatch.get_or_insert(problem);
    }
}

impl Agent for Replay {
    fn choose(&mut self, state: &State, prompt: &Prompt) -> Flow<Cards> {
        let label = |&uid: &u8| match prompt.ask {
            Ask::Choice => uid as u16,
            _ => state.card(uid).birth,
        };
        let options: Births = prompt.options.iter().map(label).collect();
        let Some((expected, answer)) = self.prompts.next() else {
            self.report(format!("TS にない選択 {:?} {options:?}", prompt.ask));
            return Ok(Cards::default());
        };
        if expected != options {
            self.report(format!(
                "候補 {:?} TS={expected:?} Rust={options:?}",
                prompt.ask
            ));
        }
        let chosen = prompt.options.into_iter();
        let mut chosen: Vec<u8> = chosen.filter(|u| answer.contains(&label(u))).collect();
        chosen.sort_by_key(|u| answer.iter().position(|a| *a == label(u)));
        Ok(chosen.into_iter().collect())
    }
    fn random(&mut self) -> f64 {
        self.randoms.next().unwrap_or_else(|| {
            self.report("TS より多く乱数を消費".into());
            0.0
        })
    }
}

fn numbers<T: std::str::FromStr>(text: &str) -> Vec<T> {
    let parts = text.split(',').filter(|s| !s.is_empty());
    parts.filter_map(|s| s.parse().ok()).collect()
}

fn snapshot(state: &mut State, db: &Db) -> String {
    let mut nobody = Inline::new(0);
    let snapshot = state.clone();
    let game = Game::new(state, db, &mut nobody);
    let mut out = format!("{}", snapshot.turn);
    let join = |cards: &[u8], show: &dyn Fn(u8) -> String| {
        cards.iter().map(|&u| show(u)).collect::<Vec<_>>().join(",")
    };
    let plain = |uid: u8| game.card(uid).birth.to_string();
    let kept = |uid: u8| {
        let Card {
            birth, catalog, lv, ..
        } = *game.card(uid);
        let deltas = game.state.deltas(uid).len();
        format!("{birth}:{catalog}:{lv}:{}:{deltas}", game.cost(uid))
    };
    let field = |uid: u8| {
        let c = game.card(uid);
        let flags = [c.active, c.overclocked, c.copy, c.booted].map(|b| if b { '1' } else { '0' });
        let keywords = KEYWORDS
            .iter()
            .enumerate()
            .fold(0u32, |bits, (i, &k)| bits | (game.has(uid, k) as u32) << i);
        format!(
            "{}:{}:{}:{}:{}:{}:{}:{keywords}",
            c.birth,
            c.catalog,
            c.lv,
            c.bp,
            game.bp(uid),
            flags.iter().collect::<String>(),
            game.state.deltas(uid).len(),
        )
    };
    let deck = |uid: u8| match game.card(uid) {
        Card { birth, lv, .. } if *lv > 1 => format!("{birth}*{lv}"),
        Card { birth, .. } => birth.to_string(),
    };
    for p in &snapshot.players {
        write!(
            out,
            " {}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            p.life,
            p.cp,
            p.gauge,
            p.purple,
            join(&p.hand, &kept),
            join(&p.field, &field),
            join(&p.trigger, &kept),
            join(&p.trash, &plain),
            join(&p.delete, &plain),
            join(&p.called, &plain),
            join(&p.deck, &deck),
        )
        .unwrap();
    }
    out
}

fn action(name: &str, cards: &[u8]) -> Action {
    match (name, cards) {
        ("TriggerSet", [a]) => Action::TriggerSet(*a),
        ("Override", [a, b]) => Action::Override(*a, *b),
        ("UnitDrive", [a]) => Action::UnitDrive(*a),
        ("EvolveDrive", [a, b]) => Action::EvolveDrive(*a, *b),
        ("Attack", [a]) => Action::Attack(*a),
        ("Boot", [a]) => Action::Boot(*a),
        ("JokerDrive", [a]) => Action::JokerDrive(*a),
        ("Withdrawal", [a]) => Action::Withdraw(*a),
        ("Discard", [a]) => Action::Discard(*a),
        ("TurnEnd", []) => Action::TurnEnd,
        other => panic!("未対応の操作: {other:?}"),
    }
}

#[derive(Default)]
pub struct Report {
    pub games: u32,
    pub failed: u32,
    pub steps: u32,
    pub endings: u32,
    /// 最初のいくつかの不一致の内容
    pub problems: Vec<String>,
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            f,
            "{} 試合 / {} 手を再生（決着まで比較 {}）: 不一致 {} 試合",
            self.games, self.steps, self.endings, self.failed
        )
    }
}

/// 書き出された対局を再生し、結果を `report` に加える
pub fn verify(db: &Db, text: &str, report: &mut Report) {
    let mut state: Option<State> = None;
    let mut ending: Option<GameOver> = None;
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let (tag, rest) = line.split_at(2.min(line.len()));
        match tag.trim() {
            "G" => {
                let f: Vec<&str> = rest.split(' ').collect();
                let decks = [numbers(f[1]), numbers(f[3])];
                let jokers = [numbers(f[2]), numbers(f[4])];
                state = Some(State::new(db, &decks, &jokers, f[0].parse().unwrap()));
                report.games += 1;
            }
            "E" => {
                let (reason, winner) = rest.split_once(' ').unwrap();
                ending = Some(GameOver {
                    by_limit: reason == "limit",
                    winner: winner.strip_prefix('p').and_then(|w| w.parse().ok()),
                });
            }
            "A" => {
                let mut field = || lines.next().unwrap()[1..].trim();
                let (randoms, prompts, expected) = (field(), field(), field());
                let ending = ending.take();
                let Some(s) = state.as_mut() else { continue };
                let pairs = prompts.split(';').filter_map(|s| s.split_once('/'));
                let mut agent = Replay {
                    randoms: numbers(randoms).into_iter(),
                    prompts: pairs
                        .map(|(a, b)| (numbers(a), numbers(b)))
                        .collect::<Vec<_>>()
                        .into_iter(),
                    mismatch: None,
                };
                report.steps += 1;
                if let Err(problem) = replay_step(db, s, &mut agent, rest, ending, expected) {
                    report.failed += 1;
                    if report.failed <= 5 {
                        let place = format!("(試合 {}, 操作 {rest})", report.games);
                        report.problems.push(format!("{place}: {problem}"));
                    }
                    state = None;
                } else if ending.is_some() {
                    report.endings += 1;
                }
            }
            _ => {}
        }
    }
}

fn replay_step(
    db: &Db,
    state: &mut State,
    agent: &mut Replay,
    step: &str,
    ending: Option<GameOver>,
    expected: &str,
) -> Result<(), String> {
    let (name, cards) = step.split_once(' ').unwrap_or((step, ""));
    let flow = if name == "Start" {
        let mut game = Game::new(state, db, agent);
        game.deal();
        for player in numbers(cards) {
            let _ = game.act(Action::Redraw(player));
        }
        game.act(Action::Begin)
    } else {
        let find = |birth: u16| {
            (0..CARDS as u8)
                .find(|&u| state.card(u).zone != Zone::Nowhere && state.card(u).birth == birth)
        };
        let births: Births = numbers(cards);
        let uids: Vec<u8> = births.iter().filter_map(|&b| find(b)).collect();
        if uids.len() != births.len() {
            return Err("操作対象のカードがない".into());
        }
        let action = action(name, &uids);
        let mut legal = Vec::new();
        let mut game = Game::new(state, db, agent);
        game.legal_actions(&mut legal);
        let mut sacrifices = Vec::new();
        game.legal_sacrifices(&mut sacrifices);
        legal.extend(sacrifices);
        if action != Action::TurnEnd && !legal.contains(&action) {
            return Err(format!("Rust では合法手でない: {action:?}"));
        }
        game.act(action)
    };
    if let Some(problem) = agent.mismatch.take() {
        return Err(problem);
    }
    if ending.is_some() {
        // TS 版は決着後も残りの Stack を処理し続けるため、勝者と理由だけを比べる
        return if state.over == ending {
            Ok(())
        } else {
            Err(format!("決着 TS={ending:?} Rust={:?}", state.over))
        };
    }
    if flow.is_err() {
        return Err(format!("Rust だけが決着 {:?}", state.over));
    }
    if agent.randoms.next().is_some() || agent.prompts.next().is_some() {
        return Err("乱数か選択が余った".into());
    }
    let actual = snapshot(state, db);
    if actual != expected {
        let pairs = expected.split(['|', ' ']).zip(actual.split(['|', ' ']));
        let diff: Vec<String> = pairs
            .enumerate()
            .filter(|(_, (a, b))| a != b)
            .map(|(i, (a, b))| format!("\n    [{i}] TS   {a}\n    [{i}] Rust {b}"))
            .collect();
        return Err(format!("状態{}", diff.concat()));
    }
    Ok(())
}
