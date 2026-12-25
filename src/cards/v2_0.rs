use super::prelude::*;

fn gae_bolg(c: &mut Ctx) -> Flow {
    for unit in c.theirs().field {
        c.base_bp(unit, -1500.0)?;
    }
    Ok(())
}

fn gandiva(c: &mut Ctx) -> Flow {
    if c.can_pick_if(OwnsAny, |g, u| g.is(u, 武身)) {
        let target = c.pick_if(OwnsAny, |g, u| g.is(u, 武身))?;
        c.give(target, 破壊効果耐性)?;
    }
    Ok(())
}

fn erode_trash(c: &mut Ctx) -> Flow {
    let trash = c.mine().trash;
    for card in c.random(&trash, 2) {
        c.delete(card)?;
    }
    Ok(())
}

fn machine_shot(c: &mut Ctx) -> Flow {
    if c.can_pick(OpponentsAny) {
        let target = c.pick(OpponentsAny)?;
        c.damage(target, 2000.0)?;
    }
    Ok(())
}

pub fn cards() -> Vec<Def> {
    vec![
        // ヒートドラゴン
        card("2-0-001").on_self(Drive, |c| {
            if c.can_pick_if(OwnsAny, |g, u| g.is(u, ドラゴン)) {
                let target = c.pick_if(OwnsAny, |g, u| g.is(u, ドラゴン))?;
                c.clock(target, 1)?;
            }
            c.fetch(|i| i.is(ドラゴン))?;
            Ok(())
        }),
        // ミノタウロス
        card("2-0-004")
            .on_self(Drive, |c| {
                c.give(c.me, 狂戦士)?;
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(Attack, |c| {
                c.turn_bp(c.me, 2000.0)?;
                Ok(())
            })
            .on_self(Battle, |c| {
                if c.source() == Some(c.me) {
                    let field = c.theirs().field;
                    if let Some(unit) = c.random_one(&field) {
                        c.damage(unit, 5000.0)?;
                    }
                }
                Ok(())
            }),
        // 創世竜ティアマト
        card("2-0-006")
            .on_self(Drive, |c| c.give(c.me, 固着))
            .on_self(Win, |c| {
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.damage(target, 3000.0)?;
                }
                Ok(())
            })
            .on(ClockUp, |c| {
                if c.lv(c.me) == 3 {
                    for unit in c.theirs().field {
                        let hand = c.theirs().hand.len();
                        c.damage(unit, hand as f32 * 2000.0)?;
                    }
                    c.clock(c.me, -2)?;
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Opponents,
                    |c, u| c.info(u).cost <= 3,
                    |c, u, from| c.grant(u, kw(狂戦士).from(from)),
                )
            }),
        // 朝空のニコラ
        card("2-0-007").on_self(Drive, |c| {
            (0..2).for_each(|p| c.draw_for(p, 1));
            Ok(())
        }),
        // ゴールド・ダルマン
        card("2-0-008")
            .on_self(Overclock, |c| {
                for unit in c.units() {
                    c.bounce(unit, Zone::Hand)?;
                }
                Ok(())
            })
            .on_self(Block, |c| {
                c.turn_bp(c.me, 4000.0)?;
                Ok(())
            }),
        // 白ずきんちゃん
        card("2-0-009")
            .on_self(Drive, |c| c.give(c.me, 神託))
            .on(PlayerAttack, |c| {
                if c.has(c.me, 神託) && c.s.target == Ref::Player(c.own()) {
                    c.life(c.own(), 1);
                    c.strip(c.me, 神託);
                }
                Ok(())
            }),
        // 天空神機ゼウス
        card("2-0-012")
            .on_self(Drive, |c| {
                let me = c.me;
                let own = c.mine().field.iter().filter(|&&u| u != me).count();
                if own + c.theirs().field.len() > 0 {
                    let turn = c.turn_player();
                    let units = c.player(turn).field.into_iter();
                    for unit in units.chain(c.player(1 - turn).field) {
                        if unit != me {
                            c.delete(unit)?;
                        }
                    }
                }
                if own >= 2 {
                    c.base_bp(me, 2000.0)?;
                    c.give(me, 加護)?;
                }
                c.give(me, 進化禁止)
            })
            .field(|c| {
                c.mount(
                    0,
                    To::OpponentsHand,
                    |c, u| c.info(u).unit() && c.info(u).cost >= 6,
                    |c, u, from| {
                        c.g.ban(u, Delta::new(Mod::Banned, 0.0).from(from));
                        Ok(())
                    },
                )
            }),
        // レヴィアタン
        card("2-0-017")
            .in_trash(TurnStart, |c| {
                let blue = c
                    .mine()
                    .trash
                    .iter()
                    .filter(|&&u| c.info(u).color == BLUE)
                    .count();
                if !c.my_turn() && blue >= 20 && c.mine().field.len() < MAX_FIELD {
                    c.summon(c.me)?;
                }
                Ok(())
            })
            .on_self(Attack, erode_trash)
            .on_self(Block, erode_trash)
            .on_self(Break, erode_trash)
            .on_self(ClockUp, |c| {
                if c.lv(c.me) == 3 {
                    for unit in c.theirs().field {
                        c.g.clock(c.s, c.me, unit, 1, true)?;
                    }
                }
                Ok(())
            }),
        // 邪眼天使サリエル
        card("2-0-018")
            .on_self(Drive, |c| c.revive(1))
            .on_self(Attack, |c| {
                if !c.theirs().field.is_empty() && c.mine().trigger.len() >= 2 {
                    let field = c.theirs().field;
                    for unit in c.random(&field, 2) {
                        c.destroy(unit)?;
                    }
                    let trigger = c.mine().trigger;
                    for card in c.random(&trigger, 2) {
                        c.destroy(card)?;
                    }
                }
                Ok(())
            }),
        // ドーバーデーモン
        card("2-0-019").on_self(Drive, |c| {
            c.draw(1);
            c.cp(c.own(), 1);
            Ok(())
        }),
        // プラウドドラゴン
        card("2-0-022").on_self(Drive, |c| {
            if c.green_combo(2) && c.can_pick(OpponentsAny) {
                let target = c.pick(OpponentsAny)?;
                c.base_bp(target, -5000.0)?;
            }
            Ok(())
        }),
        // 烈槍・ゲイボルグ
        card("2-0-023")
            .on_self(Drive, gae_bolg)
            .on(TurnStart, |c| {
                if c.blades_ready() {
                    gae_bolg(c)
                } else {
                    Ok(())
                }
            })
            .on(
                TurnEnd,
                |c| if c.my_turn() { Ok(()) } else { c.reincarnate() },
            ),
        // 聖少女ブリギッド
        card("2-0-024")
            .on_self(Drive, |c| {
                let hand = c.mine().hand;
                if !hand.is_empty() {
                    let discard = c.select(&hand)?;
                    c.destroy(discard)?;
                }
                let deck = c.mine().deck;
                let units = c.only(&deck, |g, u| g.info(u).unit() && g.info(u).cost == 3);
                if let Some(card) = c.random_one(&units) {
                    c.relocate(card, Zone::Hand)?;
                }
                Ok(())
            })
            .on(Drive, |c| {
                let Some(ally) = c
                    .my_target()
                    .filter(|&u| u != c.me && c.info(u).cost >= 2 && c.state.on_field(u))
                else {
                    return Ok(());
                };
                if !c.state.on_field(c.me) || !c.can_pick(Opponents) {
                    return Ok(());
                }
                let enemy = c.pick(Opponents)?;
                let (a, b) = (c.bp(ally), c.bp(enemy));
                c.damage(enemy, a)?;
                c.damage(ally, b)?;
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, _| c.mine().field.len() <= 2,
                    |c, u, from| c.grant(u, kw(秩序の盾).from(from)),
                )
            }),
        // ニャザード
        card("2-0-025").on_self(Drive, |c| {
            c.fetch(|i| i.body() && i.color == PURPLE)?;
            Ok(())
        }),
        // タイニードラコ
        card("2-0-027").on_self(Break, |c| {
            let trash = c.mine().trash;
            let targets = c.only(&trash, |g, u| g.info(u).kind == Kind::Intercept);
            if let Some(card) = c.random_one(&targets) {
                c.relocate(card, Zone::Hand)?;
            }
            c.purple(c.own(), 1);
            Ok(())
        }),
        // ムーンリターナーかぐや
        card("2-0-038").on_self(Drive, |c| {
            if c.mine().purple <= 1 {
                c.bounce(c.me, Zone::Hand)?;
                c.purple(c.own(), 2);
            }
            Ok(())
        }),
        // マスティマ
        card("2-0-041")
            .on(TurnStart, |c| {
                if c.can_pick(All) {
                    let target = c.pick(All)?;
                    c.clock(target, 1)?;
                }
                Ok(())
            })
            .on_self(ClockUp, |c| {
                c.fetch(|i| i.kind == Kind::Advanced)?;
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, u| c.lv(u) == 2,
                    |c, u, from| c.grant(u, kw(加護).from(from)),
                )
            })
            .on(PlayerAttack, |c| {
                if c.on_me() {
                    if c.can_pick_if(OpponentsAny, |g, u| g.lv(u) >= 2) {
                        let target = c.pick_if(OpponentsAny, |g, u| g.lv(u) >= 2)?;
                        c.destroy(target)?;
                    }
                    c.purple(c.own(), 1);
                }
                Ok(())
            }),
        // 愛しき来訪者
        card("2-0-045").react(
            Drive,
            |c| c.by_me(),
            |c| {
                c.fetch(|i| i.body())?;
                Ok(())
            },
        ),
        // ターニングポイント
        card("2-0-047").react(
            Drive,
            |c| c.by_me(),
            |c| {
                c.fetch(|i| matches!(i.kind, Kind::Intercept | Kind::Trigger))?;
                Ok(())
            },
        ),
        // 救いの神風
        card("2-0-060").react(
            Drive,
            |c| {
                let green = |u: &&u8| c.info(**u).color == GREEN;
                c.my_target().is_some() && c.mine().trash.iter().filter(green).count() >= 10
            },
            |c| {
                c.cp(c.own(), 5);
                Ok(())
            },
        ),
        // 封札の紫呪印
        card("2-0-066").react(
            Drive,
            |c| {
                c.target()
                    .is_some_and(|u| !c.is_mine(u) && c.state.on_field(u))
            },
            |c| {
                let Some(target) = c.target() else {
                    return Ok(());
                };
                if c.lv(target) == 3 {
                    c.bounce(target, Zone::Deck)?;
                    c.purple(c.own(), 3);
                } else {
                    c.grant(target, kw(進化禁止).turn_end())?;
                    c.fetch(|i| i.kind == Kind::Intercept)?;
                    c.purple(c.own(), 1);
                }
                Ok(())
            },
        ),
        // ビッグマシン
        card("2-0-104")
            .on_self(Drive, machine_shot)
            .on(Drive, |c| match c.my_target() {
                Some(target) if target != c.me && c.is(target, 機械) => machine_shot(c),
                _ => Ok(()),
            })
            .on(Intercept, |c| {
                if c.by_me() {
                    c.base_bp(c.me, 2000.0)?;
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, u| c.bp(u) >= 8000.0,
                    |c, u, from| c.grant(u, kw(貫通).from(from)),
                )
            }),
        // スティンガー
        card("2-0-106")
            .on_self(Drive, |c| c.give(c.me, 神託))
            .on_self(Attack, |c| {
                if c.has(c.me, 神託) && c.can_pick(Opponents) {
                    for unit in c.pick_n(Opponents, 2)? {
                        c.activate(unit, false);
                    }
                    c.strip(c.me, 神託);
                }
                Ok(())
            }),
        // アルカイオス
        card("2-0-109")
            .on_self(Drive, |c| c.give(c.me, 神託))
            .on_self(Battle, |c| {
                let rival = [c.source(), c.target()]
                    .into_iter()
                    .flatten()
                    .find(|&u| u != c.me);
                if let Some(rival) = rival {
                    if c.has(c.me, 神託) {
                        c.bounce(rival, Zone::Deck)?;
                        c.strip(c.me, 神託);
                    }
                }
                Ok(())
            }),
        // 光弓・ガーンデーヴァ
        card("2-0-110")
            .on_self(Drive, gandiva)
            .on(TurnStart, |c| {
                if c.blades_ready() {
                    gandiva(c)
                } else {
                    Ok(())
                }
            })
            .on(
                TurnEnd,
                |c| if c.my_turn() { Ok(()) } else { c.reincarnate() },
            ),
        // シメツノトクリ
        card("2-0-111").on_self(Drive, |c| {
            let field = c.theirs().field;
            match c.random_one(&field) {
                Some(unit) => c.give(unit, 沈黙),
                None => Ok(()),
            }
        }),
        // グレイブガーディアン
        card("2-0-112")
            .in_trash(TurnStart, |c| {
                if !c.my_turn() && c.mine().field.len() <= 2 && c.theirs().hand.len() <= 2 {
                    c.summon(c.me)?;
                }
                Ok(())
            })
            .on_self(Break, |c| {
                let hand = c.theirs().hand;
                if hand.len() >= 2 {
                    let card = c.select_n(c.opp(), &hand, 1)?[0];
                    c.destroy(card)?;
                }
                Ok(())
            }),
        // 飛翔のジズ
        card("2-0-120")
            .on_self(Drive, |c| {
                if c.green_combo(2) {
                    for unit in c.mine().field {
                        c.base_bp(unit, 1000.0)?;
                    }
                    for unit in c.theirs().field {
                        c.base_bp(unit, -1000.0)?;
                    }
                }
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                c.bounce(c.me, Zone::Hand)?;
                c.cp(c.own(), 2);
                Ok(())
            }),
        // カパじい
        card("2-0-121").on_self(Overclock, |c| {
            for _ in 0..2 {
                c.fetch(|i| i.is(珍獣))?;
            }
            Ok(())
        }),
        // 軍姫エリス
        card("2-0-132")
            .on_self(Drive, |c| {
                if c.mine().purple >= 4 && c.can_pick(Opponents) {
                    for unit in c.pick_n(Opponents, 3)? {
                        c.bounce(unit, Zone::Hand)?;
                    }
                    c.purple(c.own(), -4);
                }
                c.give(c.me, セレクトハック)
            })
            .on(TurnStart, |c| {
                let hand = c.theirs().hand;
                if c.mine().purple >= 1 && hand.len() == 7 && !c.by_me() {
                    for card in c.random(&hand, 2) {
                        c.destroy(card)?;
                    }
                }
                Ok(())
            }),
        // 玲瓏の鉱脈
        card("2-0-136")
            .react(
                Break,
                |c| c.my_target().is_some(),
                |c| {
                    c.cp(c.own(), 1);
                    Ok(())
                },
            )
            .react(
                PlayerAttack,
                |c| c.my_source().is_some(),
                |c| {
                    c.cp(c.own(), 2);
                    Ok(())
                },
            )
            .react(
                TurnEnd,
                |c| c.my_turn(),
                |c| {
                    c.cp(c.own(), 4);
                    Ok(())
                },
            ),
        // ナイトガーデン
        card("2-0-148").react(
            Drive,
            |c| c.my_target().is_some() && c.mine().purple >= 3,
            |c| {
                c.cp(c.own(), 2);
                c.draw(1);
                Ok(())
            },
        ),
        // シュヴァルツティーガー
        card("2-0-207")
            .on_self(Drive, |c| {
                if !c.enemies(|g, u| !g.active(u)).is_empty() {
                    c.speed_move(c.me);
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.can_pick_if(OpponentsAny, |g, u| !g.active(u)) {
                    let target = c.pick_if(OpponentsAny, |g, u| !g.active(u))?;
                    c.damage(target, 4000.0)?;
                }
                Ok(())
            }),
        // ライトニングドラゴン
        card("2-0-208").on_self(Drive, |c| {
            let field = c.theirs().field;
            if !field.is_empty() {
                let targets = c.enemies(|g, u| g.info(u).cost >= 3);
                if c.choose(c.own(), true, !targets.is_empty())? == 1 {
                    for unit in field {
                        c.give(unit, 呪縛)?;
                    }
                } else {
                    for unit in targets {
                        c.activate(unit, false);
                    }
                }
            }
            c.give(c.me, 加護)
        }),
        // 英剣・デュランダル
        card("2-0-216")
            .on_self(Drive, |c| {
                c.cp(c.own(), 1);
                Ok(())
            })
            .on(TurnStart, |c| {
                if c.blades_ready() {
                    c.cp(c.own(), 1);
                }
                Ok(())
            })
            .on(
                TurnEnd,
                |c| if c.my_turn() { Ok(()) } else { c.reincarnate() },
            ),
        // 大航海時代
        card("2-0-222").react(
            TurnStart,
            |c| c.by_me(),
            |c| {
                for card in c.mine().hand {
                    if c.info(card).cost >= 2 {
                        let discount = Delta::new(Mod::Cost, -1.0).turn_end();
                        c.g.state.push_delta(card, discount);
                    }
                }
                Ok(())
            },
        ),
        // 意志の継承
        card("2-0-224").react(
            Drive,
            |c| c.mine().field.iter().any(|&u| c.has(u, 沈黙)),
            |c| {
                for unit in c.mine().field {
                    c.strip(unit, 沈黙);
                }
                Ok(())
            },
        ),
        // 夜魔女王リリス
        card("2-0-306")
            .on_self(Drive, |c| {
                let deck = c.mine().deck;
                let blank = MAX_TRIGGER - c.mine().trigger.len();
                for card in c.random(&deck, blank) {
                    c.relocate(card, Zone::Trigger)?;
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                let selectable = c.can_pick(Opponents);
                let (mine, theirs) = (c.mine().trigger, c.theirs().trigger);
                if mine.is_empty() && theirs.is_empty() {
                    return Ok(());
                }
                for zone in [mine, theirs] {
                    if let Some(card) = c.random_one(&zone) {
                        c.destroy(card)?;
                    }
                }
                if selectable {
                    let target = c.pick(Opponents)?;
                    c.damage(target, 3000.0)?;
                }
                Ok(())
            })
            .on_self(ClockUp, |c| {
                let deck = c.mine().deck;
                match c.random_one(&deck) {
                    Some(card) => c.relocate(card, Zone::Trigger),
                    None => Ok(()),
                }
            }),
        // エテシンバル
        card("2-0-307").on_self(Drive, |c| c.bounce(c.me, Zone::Hand)),
        // 夜光のヴィヴィアン
        card("2-0-308").on_self(Drive, |c| {
            let field = c.theirs().field;
            let ready = c.only(&field, |g, u| g.active(u));
            let tired = c.only(&field, |g, u| !g.active(u));
            match c.choose(c.own(), !ready.is_empty(), !tired.is_empty())? {
                1 => {
                    if let Some(target) = c.random_one(&ready) {
                        c.activate(target, false);
                    }
                }
                2 => {
                    if let Some(target) = c.random_one(&tired) {
                        c.give(target, 呪縛)?;
                    }
                }
                _ => {}
            }
            Ok(())
        }),
        // ジンニーヤ
        card("2-0-310")
            .on_self(Drive, |c| {
                let spirits = c.count(c.own(), 精霊);
                let field = c.theirs().field;
                if spirits < 2 || field.is_empty() {
                    return Ok(());
                }
                if c.choose(c.own(), true, c.mine().cp >= 3)? == 1 {
                    for unit in c.random(&field, spirits) {
                        c.activate(unit, false);
                    }
                } else {
                    c.cp(c.own(), -3);
                    for unit in c.random(&field, 2) {
                        c.bounce(unit, Zone::Deck)?;
                    }
                }
                Ok(())
            })
            .on_self(Attack, djinn)
            .on(Attack, |c| match c.my_target() {
                Some(target) if target != c.me => djinn(c),
                _ => Ok(()),
            }),
        // 聖剣・エクスカリバー
        card("2-0-312")
            .on_self(Drive, excalibur)
            .on(TurnStart, |c| {
                if c.blades_ready() {
                    excalibur(c)
                } else {
                    Ok(())
                }
            })
            .on(
                TurnEnd,
                |c| if c.my_turn() { Ok(()) } else { c.reincarnate() },
            ),
        // レイヴンテング
        card("2-0-313")
            .on_self(Drive, |c| {
                if c.can_pick(Opponents) {
                    let target = c.pick(OpponentsAny)?;
                    c.give(target, 沈黙)?;
                }
                Ok(())
            })
            .on_self(Break, |c| {
                let trash = c.mine().trash;
                let targets = c.only(&trash, |g, u| g.is(u, 盗賊));
                match c.random_one(&targets) {
                    Some(card) => c.relocate(card, Zone::Hand),
                    None => Ok(()),
                }
            }),
        // のろいのはにわ
        card("2-0-315").on_self(Drive, |c| {
            let hand = c.theirs().hand;
            match c.choose(c.own(), !hand.is_empty(), true)? {
                1 => {
                    if let Some(card) = c.random_one(&hand) {
                        c.destroy(card)?;
                    }
                }
                2 => _ = c.fetch(|i| i.is(珍獣))?,
                _ => {}
            }
            Ok(())
        }),
        // 英霊王ギルガメッシュ
        card("2-0-317").on_self(Drive, |c| {
            let field = c.theirs().field;
            if field.is_empty() {
                return Ok(());
            }
            let grown = c.only(&field, |g, u| g.lv(u) >= 3);
            if c.choose(c.own(), !grown.is_empty(), true)? == 1 {
                for unit in grown {
                    c.destroy(unit)?;
                }
            } else {
                for unit in field {
                    c.give(unit, 沈黙)?;
                }
            }
            Ok(())
        }),
        // 冥裁者ラダマンティス
        card("2-0-318")
            .on_self(Drive, |c| {
                if c.can_pick_if(OpponentsAny, |g, u| g.lv(u) >= 2) {
                    let target = c.pick_if(OpponentsAny, |g, u| g.lv(u) >= 2)?;
                    c.destroy(target)?;
                }
                Ok(())
            })
            .on_self(Break, |c| c.bounce(c.me, Zone::Hand))
            .on_self(Overclock, |c| {
                if c.choose(c.own(), true, true)? == 1 {
                    let theirs = c.theirs().field;
                    for unit in c.mine().field.into_iter().chain(theirs) {
                        c.turn_bp(unit, 5000.0)?;
                    }
                } else {
                    c.fetch(|i| i.kind == Kind::Intercept)?;
                }
                Ok(())
            }),
        // 魔法少女マジカルなっくる
        card("2-0-323").on_self(Drive, |c| {
            let first = c.mine().field.len() < MAX_FIELD;
            let second = !c.theirs().field.is_empty();
            match c.choose(c.own(), first, second)? {
                1 => {
                    let deck = c.mine().deck;
                    let targets = c.only(&deck, |g, u| {
                        let i = g.info(u);
                        i.kind == Kind::Unit && i.is(魔導士) && i.cost <= 3
                    });
                    if let Some(unit) = c.random_one(&targets) {
                        c.summon(unit)?;
                    }
                }
                2 => {
                    let value = c.count(c.own(), 魔導士) as f32 * -1000.0;
                    for unit in c.theirs().field {
                        c.base_bp(unit, value)?;
                    }
                }
                _ => {}
            }
            c.give(c.me, 貫通)
        }),
        // 星天女アンドロメダ
        card("2-0-324")
            .on_self(Drive, |c| {
                let deck = c.mine().deck;
                let units = c.only(&deck, |g, u| {
                    g.info(u).kind == Kind::Unit && g.info(u).cost <= 7
                });
                if !units.is_empty() && c.mine().field.len() < MAX_FIELD {
                    let target = c.select(&units)?;
                    c.give(c.me, 不屈)?;
                    c.summon(target)?;
                }
                Ok(())
            })
            .on(TurnStart, |c| {
                let deck = c.mine().deck;
                let units = c.only(&deck, |g, u| {
                    g.info(u).kind == Kind::Unit && g.info(u).cost <= 3
                });
                let target = c.random_one(&units);
                if let Some(target) = target {
                    if c.my_turn() && c.mine().field.len() < MAX_FIELD {
                        c.summon(target)?;
                    }
                }
                Ok(())
            }),
        // ヘカトンケイル
        card("2-0-333")
            .on_self(Drive, |c| {
                let targets = c.enemies(|g, u| g.bp(u) >= 6000.0);
                if c.mine().purple >= 4 && !targets.is_empty() {
                    for unit in targets {
                        c.destroy(unit)?;
                    }
                    c.purple(c.own(), -4);
                }
                Ok(())
            })
            .on(Break, |c| {
                let purple = c.my_target().is_some_and(|u| c.info(u).color == PURPLE);
                if !c.my_turn() && purple && c.broken_by_effect() {
                    let trash = c.mine().trash;
                    let targets = c.only(&trash, |g, u| g.info(u).kind == Kind::Intercept);
                    if let Some(card) = c.random_one(&targets) {
                        c.relocate(card, Zone::Hand)?;
                    }
                    c.purple(c.own(), 1);
                }
                Ok(())
            })
            .on(Intercept, |c| {
                if c.can_pick(All) {
                    let target = c.pick(All)?;
                    c.base_bp(target, 2000.0)?;
                }
                Ok(())
            }),
        // 虹の架け橋
        card("2-0-336").react(
            TurnStart,
            |c| c.by_me(),
            |c| {
                c.cp(c.own(), c.colors(true) as i32);
                Ok(())
            },
        ),
        // 掘り出し物
        card("2-0-337").react(
            Drive,
            |c| c.by_me() && c.mine().trash.len() >= 20,
            |c| {
                c.revive(1)?;
                for card in c.mine().trash {
                    c.g.state.take(card);
                    c.g.state.put(card, Zone::Deck);
                }
                Ok(())
            },
        ),
        // 鍛冶神の業物
        card("2-0-343").react(
            TurnEnd,
            |c| {
                !c.by_me()
                    && c.mine().field.len() < MAX_FIELD
                    && c.can_pick_if(OwnsAny, |g, u| g.is(u, 武身))
            },
            |c| {
                let target = c.pick_if(OwnsAny, |g, u| g.is(u, 武身))?;
                let cost = c.info(target).cost + 1;
                c.bounce(target, Zone::Deck)?;
                let deck = c.mine().deck;
                let targets = c.only(&deck, |g, u| {
                    let i = g.info(u);
                    i.kind == Kind::Unit && i.is(武身) && i.cost == cost
                });
                if let Some(unit) = c.random_one(&targets) {
                    c.summon(unit)?;
                }
                Ok(())
            },
        ),
    ]
}

fn djinn(c: &mut Ctx) -> Flow {
    if c.target().is_some_and(|u| c.is(u, 精霊))
        && c.can_pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2)
    {
        let target = c.pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2)?;
        c.activate(target, false);
    }
    Ok(())
}

fn excalibur(c: &mut Ctx) -> Flow {
    let field = c.theirs().field;
    for unit in c.only(&field, |g, u| g.info(u).cost <= 3) {
        c.delete(unit)?;
    }
    Ok(())
}
