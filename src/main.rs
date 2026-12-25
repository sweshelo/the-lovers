//! verify <対局ファイル>...  : TS 版が書き出した対局を 1 手ずつ再生し、状態が一致するか確かめる
//! bench <秒> <スレッド> <inline|tape> [デッキ.json]
//!                          : ランダム対ランダムのスループットを測る
//! digest <試合数> <seed> [デッキ.json]
//!                          : 決まった対局を行い、全手の盤面のハッシュを出す。高速化の前後で挙動が同じか確かめる
//! ported                   : 効果を移植済みのカード ID を並べる

use std::collections::BTreeSet;
use std::time::{Duration, Instant};
use the_lovers::agent::*;
use the_lovers::db::{Db, Kind};
use the_lovers::game::{Action, Game};
use the_lovers::replay::{self, Report};
use the_lovers::state::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let db = Db::parse(include_str!("../data/cards.tsv"));
    match args.first().map(String::as_str) {
        Some("verify") => verify(&db, &args[1..]),
        Some("bench") => bench(&db, &args[1..]),
        Some("digest") => digest(&db, &args[1..]),
        Some("ported") => {
            let ids: BTreeSet<&str> = the_lovers::cards::all().iter().map(|d| d.id).collect();
            ids.iter().for_each(|id| println!("{id}"));
        }
        _ => {
            eprintln!("使い方: the-lovers <verify|bench|digest|ported> ...");
            std::process::exit(2);
        }
    }
}

fn verify(db: &Db, files: &[String]) {
    let mut report = Report::default();
    for file in files {
        replay::verify(db, &std::fs::read_to_string(file).unwrap(), &mut report);
    }
    report.problems.iter().for_each(|p| println!("不一致 {p}"));
    println!("{report}");
    std::process::exit((report.failed > 0) as i32);
}

// ---- 速度 ----

#[derive(Default)]
struct Totals {
    games: u64,
    decisions: u64,
    actions: u64,
    turns: u64,
    limits: u64,
}

struct Deck {
    cards: Vec<u16>,
    jokers: Vec<u16>,
}

fn bench(db: &Db, args: &[String]) {
    let limit = Duration::from_secs_f64(args[0].parse().unwrap());
    let threads: usize = args[1].parse().unwrap();
    let tape = args[2] == "tape";
    let decks = args.get(3).map_or(Vec::new(), |path| read_decks(db, path));
    let decks = &decks;
    let started = Instant::now();
    let totals = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|i| {
                scope.spawn(move || {
                    let started = Instant::now();
                    let more = |_| started.elapsed() < limit;
                    play(db, more, i as u64 + 1, tape, decks, |_| {})
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|w| w.join().unwrap())
            .fold(Totals::default(), |a, b| Totals {
                games: a.games + b.games,
                decisions: a.decisions + b.decisions,
                actions: a.actions + b.actions,
                turns: a.turns + b.turns,
                limits: a.limits + b.limits,
            })
    });
    let seconds = started.elapsed().as_secs_f64();
    let per_game = |n: u64| n as f64 / totals.games as f64;
    println!(
        "{} threads={threads} decks={}: {:.0} games/s, {:.0} decisions/s, {:.3} us/decision/thread | 1試合あたり 判断 {:.1} 操作 {:.1} ターン {:.1} 時間切れ {:.0}%",
        args[2],
        if decks.is_empty() { "random".into() } else { decks.len().to_string() },
        totals.games as f64 / seconds,
        totals.decisions as f64 / seconds,
        seconds * 1e6 * threads as f64 / totals.decisions as f64,
        per_game(totals.decisions),
        per_game(totals.actions),
        per_game(totals.turns),
        per_game(totals.limits) * 100.0,
    );
    let mut state = State::new(db, &[vec![0; 40], vec![0; 40]], &[vec![], vec![]], 0);
    let clones = 200_000u32;
    let started = Instant::now();
    let source = state.clone();
    for _ in 0..clones {
        state.clone_from(std::hint::black_box(&source));
        std::hint::black_box(&state);
    }
    println!(
        "盤面 {} バイト, 複製 {:.0} ns",
        std::mem::size_of::<State>(),
        started.elapsed().as_nanos() as f64 / clones as f64
    );
}

/// 移植済みのカードだけで組まれたデッキを読む。JSON の `cards`（または `fixed`）と `jokers` だけを見る
fn read_decks(db: &Db, path: &str) -> Vec<Deck> {
    let text = std::fs::read_to_string(path).unwrap();
    let list = |object: &str, key: &str| -> Option<Vec<u16>> {
        let start = object.find(&format!("\"{key}\""))?;
        let open = start + object[start..].find('[')?;
        let close = open + object[open..].find(']')?;
        let ids = object[open + 1..close].split(',');
        ids.map(|id| id.trim().trim_matches('"'))
            .filter(|id| !id.is_empty())
            .map(|id| db.find(id).filter(|&c| db.cards[c as usize].ported))
            .collect()
    };
    let decks: Vec<Deck> = text
        .split("\"name\"")
        .skip(1)
        .filter_map(|object| {
            Some(Deck {
                cards: list(object, "cards").or_else(|| list(object, "fixed"))?,
                jokers: list(object, "jokers")?,
            })
        })
        .filter(|deck| deck.cards.len() == 40)
        .collect();
    assert!(
        !decks.is_empty(),
        "移植済みカードだけで組まれたデッキがありません"
    );
    decks
}

fn digest(db: &Db, args: &[String]) {
    let games: u64 = args[0].parse().unwrap();
    let seed = args[1].parse().unwrap();
    let decks = args.get(2).map_or(Vec::new(), |path| read_decks(db, path));
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let totals = play(
        db,
        |n| n < games,
        seed,
        false,
        &decks,
        |state| {
            let mut add = |value: u32| hash = (hash ^ value as u64).wrapping_mul(0x100_0000_01b3);
            add(state.turn as u32);
            for player in &state.players {
                add(player.life as u32);
                add(player.cp as u32);
                add(player.gauge.to_bits());
                add(player.purple as u32);
            }
            for uid in 0..CARDS as u8 {
                let card = state.card(uid);
                if card.zone == Zone::Nowhere {
                    continue;
                }
                add(u32::from_le_bytes([
                    uid,
                    card.zone as u8,
                    card.lv as u8,
                    card.active as u8,
                ]));
                add(card.bp.to_bits());
                add((card.catalog as u32) << 16 | card.birth as u32);
                for delta in state.deltas(uid) {
                    add(delta.value.to_bits());
                    add(u32::from_le_bytes([
                        delta.event as u8,
                        delta.count as u8,
                        delta.source,
                        delta.code,
                    ]));
                }
            }
        },
    );
    println!(
        "{hash:016x} {} 試合 {} 判断",
        totals.games, totals.decisions
    );
}

/// `more(試合数)` が真の間ランダム対ランダムで遊び、操作のたびに盤面を `observe` に渡す
fn play(
    db: &Db,
    more: impl Fn(u64) -> bool,
    seed: u64,
    tape: bool,
    decks: &[Deck],
    mut observe: impl FnMut(&State),
) -> Totals {
    let pool = |kind: Kind| -> Vec<u16> {
        (0..db.cards.len() as u16)
            .filter(|&i| db.cards[i as usize].kind == kind && db.cards[i as usize].ported)
            .filter(|&i| db.cards[i as usize].has_effect())
            .collect()
    };
    let mix = [
        (pool(Kind::Unit), 21),
        (pool(Kind::Advanced), 5),
        (pool(Kind::Trigger), 6),
        (pool(Kind::Intercept), 8),
    ];
    let jokers = pool(Kind::Joker);

    let mut policy = Rng(seed);
    let mut totals = Totals::default();
    let mut actions = Vec::new();
    while more(totals.games) {
        let mut deck = || {
            let (mut cards, jokers) = if decks.is_empty() {
                let mut take = |from: &[u16], n: usize| -> Vec<u16> {
                    (0..n).map(|_| from[policy.below(from.len())]).collect()
                };
                let cards = mix.iter().flat_map(|(from, n)| take(from, *n)).collect();
                (cards, take(&jokers, 2))
            } else {
                let deck = &decks[policy.below(decks.len())];
                (deck.cards.clone(), deck.jokers.clone())
            };
            for i in (1..cards.len()).rev() {
                cards.swap(i, policy.below(i + 1));
            }
            (cards, jokers)
        };
        let ((deck0, jokers0), (deck1, jokers1)) = (deck(), deck());
        let first = policy.below(2) as u8;
        let mut state = State::new(db, &[deck0, deck1], &[jokers0, jokers1], first);
        let mut agent = Inline::new(policy.draw());
        let mut game = Game::new(&mut state, db, &mut agent);
        game.deal();
        let _ = game.act(Action::Begin);
        totals.decisions += 2; // マリガン

        let (mut turn, mut in_turn) = (0, 0);
        while state.over.is_none() {
            if state.turn != turn {
                turn = state.turn;
                in_turn = 0;
            }
            Game::new(&mut state, db, &mut agent).legal_actions(&mut actions);
            totals.decisions += 1;
            totals.actions += 1;
            let stop = actions.is_empty() || in_turn > 40 || policy.unit() < 0.125;
            in_turn += 1;
            let action = if stop {
                Action::TurnEnd
            } else {
                actions[policy.below(actions.len())]
            };
            if tape {
                totals.decisions +=
                    act_with_tape(&mut state, db, &mut agent.rng, &mut policy, action);
            } else {
                let _ = Game::new(&mut state, db, &mut agent).act(action);
            }
            observe(&state);
        }
        totals.games += 1;
        totals.decisions += agent.decisions;
        totals.turns += state.turn as u64;
        totals.limits += state.over.is_some_and(|o| o.by_limit) as u64;
    }
    totals
}

/// 選択のたびに中断し、外から答えをもらって操作の先頭からやり直す。
/// 学習・探索で使うときの形。盤面の複製と再実行のコストを含む。
fn act_with_tape(
    state: &mut State,
    db: &Db,
    rng: &mut Rng,
    policy: &mut Rng,
    action: Action,
) -> u64 {
    let mut tape = Tape {
        rng: rng.clone(),
        answers: Vec::new(),
        cursor: 0,
        pending: None,
    };
    let mut asked = 0;
    let mut next = state.clone();
    loop {
        next.clone_from(state);
        tape.cursor = 0;
        tape.rng = rng.clone();
        match Game::new(&mut next, db, &mut tape).act(action) {
            Err(Stop::NeedChoice) => {
                let prompt = tape.pending.take().unwrap();
                tape.answers.push(random_answer(policy, &prompt));
                asked += 1;
            }
            _ => {
                state.clone_from(&next);
                *rng = tape.rng;
                return asked;
            }
        }
    }
}
