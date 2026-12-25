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

fn gain_3cp(c: &mut Ctx) -> Flow {
    c.cp(c.own(), 3);
    Ok(())
}

fn laevateinn(c: &mut Ctx) -> Flow {
    if c.can_pick(OpponentsAny) {
        let target = c.pick(OpponentsAny)?;
        c.damage(target, 3000.0)?;
    }
    Ok(())
}

fn astra(c: &mut Ctx) -> Flow {
    if c.can_pick_if(OpponentsAny, |g, u| g.card(u).bp >= 7000.0) {
        let target = c.pick_if(OpponentsAny, |g, u| g.card(u).bp >= 7000.0)?;
        c.destroy(target)?;
    }
    Ok(())
}

fn brionac(c: &mut Ctx) -> Flow {
    for unit in c.mine().field {
        c.clock(unit, 1)?;
    }
    Ok(())
}

fn erode_one(c: &mut Ctx) -> Flow {
    let trash = c.mine().trash;
    match c.random_one(&trash) {
        Some(card) => c.delete(card),
        None => Ok(()),
    }
}

fn targets_my_field(c: &Ctx) -> bool {
    c.my_target().is_some_and(|u| c.state.on_field(u))
}
fn give_target(c: &mut Ctx, keyword: Keyword) -> Flow {
    match c.target() {
        Some(target) => c.give(target, keyword),
        None => Ok(()),
    }
}

fn dream_flute(c: &mut Ctx, unit: u8) -> Flow {
    c.base_bp(unit, 1000.0)?;
    let keyword = c.random_keyword([固着, 無我の境地, 消滅効果耐性]);
    c.give(unit, keyword)
}

fn earth_blade(c: &mut Ctx) -> Flow {
    let samurai = c.my_trash(|i| i.kind == Kind::Unit && i.cost <= 3 && i.is(侍));
    if let Some(unit) = c.random_one(&samurai) {
        c.summon(unit)?;
    }
    Ok(())
}

fn mount_tai(c: &mut Ctx) -> Flow {
    if c.can_pick(OpponentsAny) {
        let target = c.pick(OpponentsAny)?;
        c.base_bp(target, c.count(c.own(), 侍) as f32 * -2000.0)?;
    }
    Ok(())
}

/// 相手の手札にあるコスト 1 以下のユニット
fn infants(c: &Ctx) -> Cards {
    c.only(&c.theirs().hand, |g, u| {
        g.info(u).body() && g.info(u).cost <= 1
    })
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
        // 炎剣・レーヴァテイン
        card("2-0-005")
            .on_self(Drive, laevateinn)
            .on(TurnStart, |c| c.when_ready(laevateinn))
            .on(TurnEnd, |c| c.rebirth()),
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
        // ユニコーン
        card("2-0-011")
            .on_self(Drive, |c| c.give(c.me, 神託))
            .on(TurnStart, |c| {
                let Player { hand, deck, .. } = c.mine();
                let able = !deck.is_empty() && hand.len() < MAX_HAND;
                if able && c.my_turn() && c.has(c.me, 神託) {
                    let card = c.search()?;
                    c.relocate(card, Zone::Hand)?;
                    c.strip(c.me, 神託);
                }
                Ok(())
            })
            .on_self(Battle, |c| {
                let trigger = c.theirs().trigger;
                match c.random_one(&trigger) {
                    Some(card) => c.bounce(card, Zone::Hand),
                    None => Ok(()),
                }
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
        // 獣忍白狼
        card("2-0-013")
            .on_self(Drive, |c| c.give(c.me, 不滅))
            .on_self(Win, |c| c.destroy(c.me)),
        // 天然魔道士ミーナ
        card("2-0-014")
            .in_trash(TurnStart, |c| {
                if !c.my_turn() && c.my_trash(|i| i.color == BLUE).len() >= 15 && c.room() > 0 {
                    c.summon(c.me)?;
                }
                Ok(())
            })
            .on_self(Attack, erode_one)
            .on_self(Block, erode_one)
            .on_self(Break, erode_one),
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
        // なすカウ
        card("2-0-026").on_self(Drive, |c| {
            c.fetch(|i| i.kind == Kind::Intercept && i.color == PURPLE)?;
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
        // パープルバニー
        card("2-0-028")
            .on_self(Drive, |c| {
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.damage(target, 2000.0)?;
                }
                c.purple(c.own(), 1);
                Ok(())
            })
            .on(Break, |c| {
                if c.source_card() == Some(c.me) && c.s.cause == Cause::Damage {
                    c.purple(c.own(), 1);
                }
                Ok(())
            }),
        // 魔導女学院生エリン
        card("2-0-032").on_self(Drive, |c| {
            c.purple(c.own(), 1);
            c.fetch(|i| i.is(魔導士))?;
            Ok(())
        }),
        // 舞踏のクロエ
        card("2-0-033").on_self(Drive, |c| {
            if c.mine().purple <= 2 {
                c.salvage(|i| i.color == PURPLE)?;
                c.purple(c.own(), 1);
            }
            c.give(c.me, 秩序の盾)
        }),
        // ムーンリターナーかぐや
        card("2-0-038").on_self(Drive, |c| {
            if c.mine().purple <= 1 {
                c.bounce(c.me, Zone::Hand)?;
                c.purple(c.own(), 2);
            }
            Ok(())
        }),
        // 紫燕のミヤビ
        card("2-0-039")
            .on_self(PlayerAttack, |c| {
                if c.mine().purple == 0 {
                    c.activate(c.me, true);
                    c.purple(c.own(), 2);
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, _| c.mine().purple == 0,
                    |c, u, from| c.grant(u, unblockable().from(from)),
                )
            }),
        // 背徳の翼アザゼル
        card("2-0-040")
            .on_self(Drive, |c| {
                c.fetch(|i| i.kind == Kind::Intercept)?;
                c.purple(c.own(), 1);
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.mine().purple <= 2 {
                    c.purple(c.own(), 1);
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
        // パイモン
        card("2-0-042")
            .on_self(Attack, |c| {
                if c.mine().purple >= 3 {
                    for unit in c.theirs().field {
                        c.base_bp(unit, -1000.0)?;
                    }
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, _| c.mine().purple <= 4,
                    |c, u, from| c.grant(u, kw(加護).from(from)),
                )?;
                let bp = c.mine().purple as f32 * 500.0;
                c.mount(
                    1,
                    To::Owns,
                    |_, _| true,
                    |c, u, from| c.field_bp(u, bp, from),
                )
            }),
        // 魔天ルシファー
        card("2-0-044")
            .on_self(Drive, |c| {
                let targets =
                    c.my_trash(|i| i.color == PURPLE && i.cost <= 3 && i.kind == Kind::Unit);
                if c.mine().purple >= 4 && targets.len() >= 2 && c.room() >= 2 {
                    let selected = c.random(&targets, 2);
                    c.summon(selected[0])?;
                    c.purple(c.own(), -4);
                    c.summon(selected[1])?;
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                let purple = c.mine().purple;
                if purple > 0 {
                    for unit in c.allies(|g, u| g.info(u).color == PURPLE) {
                        c.give(unit, 貫通)?;
                    }
                    for unit in c.mine().field {
                        c.turn_bp(unit, purple as f32 * 1000.0)?;
                    }
                    c.purple(c.own(), -purple);
                }
                Ok(())
            })
            .field(|c| {
                for unit in c.allies(|g, u| g.info(u).color == PURPLE && g.has(u, 行動制限)) {
                    c.speed_move(unit);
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
        // 受け継がれし英雄譚
        card("2-0-046").react(
            Drive,
            |c| {
                let fits = |u| !c.is(u, 英雄) || c.is_mine(u) && c.state.on_field(u);
                c.by_me() && c.target().is_some_and(fits)
            },
            |c| {
                let Some(target) = c.target() else {
                    return Ok(());
                };
                if c.is(target, 英雄) {
                    c.base_bp(target, 2000.0)?;
                    c.give(target, 不屈)
                } else {
                    c.fetch(|i| i.is(英雄))?;
                    Ok(())
                }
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
        // チョークスリーパー
        card("2-0-055").react(
            TurnStart,
            |c| c.by_me() && c.can_pick(Owns),
            |c| {
                let keep = c.pick(Owns)?;
                for unit in c.others() {
                    if unit != keep {
                        c.activate(unit, false);
                    }
                }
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
        // 魔性のペンダント
        card("2-0-063").react(
            Drive,
            |c| c.my_target().is_some(),
            |c| {
                if c.lv(c.me) >= 2 {
                    c.fetch(|i| i.kind == Kind::Intercept)?;
                }
                c.purple(c.own(), 1);
                Ok(())
            },
        ),
        // ニードルレイン
        card("2-0-064").react(
            Drive,
            |c| c.my_target().is_some() && c.mine().purple >= 3,
            |c| {
                let strong = c.mine().purple >= 5;
                for unit in c.units() {
                    c.damage(unit, if strong { 3000.0 } else { 2000.0 })?;
                }
                if strong {
                    c.fetch(|i| i.kind == Kind::Intercept)?;
                } else {
                    c.draw(1);
                }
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
        // ダークプリズン
        card("2-0-067").react(
            Drive,
            |c| c.my_target().is_some() && !c.theirs().trigger.is_empty(),
            |c| {
                let trigger = c.theirs().trigger;
                let count = if c.mine().purple >= 3 { 2 } else { 1 };
                for card in c.random(&trigger, count) {
                    c.destroy(card)?;
                }
                Ok(())
            },
        ),
        // ヤドキャリー
        card("2-0-102").field(|c| {
            c.mount(
                0,
                To::Me,
                |_, _| true,
                |c, u, from| c.dynamic_bp(u, Formula::TriggersX1000, from),
            )
        }),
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
        // ケルベロス
        card("2-0-105")
            .on(TurnStart, |c| {
                if !c.my_turn() && c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.grant(target, kw(狂戦士).turn_end())?;
                }
                Ok(())
            })
            .on(PlayerAttack, |c| {
                let Some(attacker) = c.source() else {
                    return Ok(());
                };
                if c.is_mine(attacker) {
                    c.destroy(c.me)?;
                }
                let trigger = c.theirs().trigger;
                match c.random_one(&trigger) {
                    Some(card) => c.destroy(card),
                    None => Ok(()),
                }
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
        // 神弾・ストラ
        card("2-0-115")
            .on_self(Drive, astra)
            .on(TurnStart, |c| c.when_ready(astra))
            .on(TurnEnd, |c| c.rebirth()),
        // ウォーハウンド
        card("2-0-117").on_self(Overclock, |c| {
            if c.can_pick(OpponentsAny) {
                let target = c.pick(OpponentsAny)?;
                c.base_bp(target, -5000.0)?;
            }
            c.draw(1);
            Ok(())
        }),
        // 泰山の侍
        card("2-0-119")
            .on_self(Drive, mount_tai)
            .on_self(Break, mount_tai),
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
        // 彼岸のメイカ
        card("2-0-124")
            .on_self(Drive, |c| {
                c.activate(c.me, false);
                c.purple(c.own(), 2);
                Ok(())
            })
            .on_self(Block, |c| {
                c.turn_bp(c.me, 2000.0)?;
                Ok(())
            }),
        // ルキフグス
        card("2-0-131")
            .on_self(Drive, |c| c.give(c.me, 固着))
            .on(TurnStart, |c| {
                if c.by_me() && c.mine().purple >= 5 {
                    c.fetch(|i| i.color == PURPLE && i.kind == Kind::Intercept)?;
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                c.purple(c.own(), 1);
                Ok(())
            })
            .on(PlayerAttack, |c| {
                if c.on_me() {
                    c.base_bp(c.me, 1000.0)?;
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
        // 混沌神カオス
        card("2-0-133")
            .on_self(Drive, |c| {
                let purple = c.mine().purple;
                if purple > 0 {
                    for unit in c.theirs().field {
                        c.damage(unit, purple as f32 * 2000.0)?;
                    }
                    c.purple(c.own(), -purple);
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.mine().purple >= 2 && c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.bounce(target, Zone::Hand)?;
                    c.purple(c.own(), -2);
                }
                Ok(())
            })
            .on_self(Break, |c| {
                c.purple(c.own(), 2);
                Ok(())
            }),
        // グランドライブラリ
        card("2-0-134").react(
            Drive,
            |c| c.by_me(),
            |c| match c.target().map(|u| c.info(u).color) {
                Some(color) => c.tutor(|i| i.kind == Kind::Intercept && i.color == color),
                None => Ok(()),
            },
        ),
        // 神獣の住む秘境
        card("2-0-135").react(
            Drive,
            |c| {
                c.my_target()
                    .is_some_and(|u| !c.is(u, 神獣) || c.state.on_field(u))
            },
            |c| {
                let Some(target) = c.target() else {
                    return Ok(());
                };
                if c.is(target, 神獣) {
                    c.base_bp(target, 2000.0)?;
                    c.grant(target, pass(0))
                } else {
                    c.fetch(|i| i.is(神獣))?;
                    Ok(())
                }
            },
        ),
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
        // 花の高原
        card("2-0-139")
            .react(
                TurnStart,
                |c| c.my_turn() && c.mine().field.is_empty(),
                gain_3cp,
            )
            .react(
                Drive,
                |c| {
                    let evolved = |u| c.info(u).kind == Kind::Advanced && c.info(u).cost >= 2;
                    c.my_target().is_some_and(evolved)
                },
                gain_3cp,
            ),
        // サンドストーム
        card("2-0-141").react(
            Attack,
            |c| c.my_target().is_some() && !c.enemies(|g, u| !g.active(u)).is_empty(),
            |c| {
                for unit in c.enemies(|g, u| !g.active(u)) {
                    c.damage(unit, 5000.0)?;
                }
                Ok(())
            },
        ),
        // 悪意のプレリュード
        card("2-0-145").react(
            Drive,
            |c| c.by_me() && c.mine().purple >= 3 && c.can_pick(OpponentsAny),
            |c| {
                let damage = if c.mine().purple >= 5 { 5000.0 } else { 4000.0 };
                let target = c.pick(OpponentsAny)?;
                c.damage(target, damage)?;
                c.draw(1);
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
        // 夢笛のアリア
        card("2-0-202")
            .on_self(Drive, |c| {
                c.fetch(|i| i.is(神獣))?;
                dream_flute(c, c.me)
            })
            .on(Drive, |c| match c.target() {
                Some(target) if target != c.me && c.is(target, 神獣) => dream_flute(c, target),
                _ => Ok(()),
            }),
        // クイーンアント
        card("2-0-203")
            .on(TurnEnd, |c| {
                if c.my_turn() {
                    let fits = |i: &Info| i.kind == Kind::Unit && i.cost <= 2 && i.is(昆虫);
                    let insects = c.my_trash(fits);
                    if let Some(unit) = c.random_one(&insects) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.can_pick_if(OwnsAny, |g, u| g.is(u, 昆虫)) {
                    let target = c.pick_if(OwnsAny, |g, u| g.is(u, 昆虫))?;
                    c.speed_move(target);
                }
                Ok(())
            }),
        // ジャック・ザ・リッパー
        card("2-0-204")
            .on_self(Drive, |c| {
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(Attack, |c| {
                for unit in c.units() {
                    if unit != c.me {
                        c.damage(unit, 1000.0)?;
                    }
                }
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                let trigger = c.mine().trigger;
                if trigger.len() >= 2 {
                    for card in c.random(&trigger, 2) {
                        c.destroy(card)?;
                    }
                    c.bounce(c.me, Zone::Hand)?;
                }
                Ok(())
            }),
        // 寝坊のヒュプノス
        card("2-0-206").on(TurnStart, |c| {
            if !c.my_turn() {
                if c.theirs().hand.len() == 7 {
                    c.discard_theirs(1)?;
                }
            } else if c.mine().hand.len() == 7 && c.can_pick(OpponentsAny) {
                let target = c.pick(OpponentsAny)?;
                c.bounce(target, Zone::Hand)?;
            }
            Ok(())
        }),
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
        // 流精ティターニア
        card("2-0-209").on_self(Drive, |c| {
            if c.choose(c.own(), true, !c.my_trash(Info::unit).is_empty())? == 1 {
                c.fetch(|i| i.kind == Kind::Intercept)?;
                Ok(())
            } else {
                c.salvage(Info::unit)
            }
        }),
        // 地剣の土方
        card("2-0-212")
            .on_self(Drive, earth_blade)
            .on_self(Break, |c| {
                if c.broken_by_effect() {
                    earth_blade(c)
                } else {
                    Ok(())
                }
            })
            .on_self(Battle, |c| {
                if c.source() == Some(c.me) && c.count(c.own(), 侍) >= 3 {
                    if let Some(rival) = c.target() {
                        c.give(rival, 沈黙)?;
                        c.destroy(rival)?;
                    }
                }
                Ok(())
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
        // 転生・毘沙門
        card("2-0-220").on_self(Drive, |c| {
            if c.mine().purple >= 4 && c.units().len() > 1 {
                for unit in c.others() {
                    c.destroy(unit)?;
                }
                c.purple(c.own(), -4);
            }
            Ok(())
        }),
        // ディメンションゲート
        card("2-0-221").react(
            Drive,
            |c| {
                let relative = |u| {
                    !c.my_deck(|i| i.kind == Kind::Unit && i.cost == c.info(u).cost)
                        .is_empty()
                };
                c.by_me() && c.room() > 0 && c.target().is_some_and(relative)
            },
            |c| {
                if let Some(target) = c.target() {
                    let cost = c.info(target).cost;
                    let units = c.my_deck(|i| i.kind == Kind::Unit && i.cost == cost);
                    if let Some(unit) = c.random_one(&units) {
                        c.summon(unit)?;
                    }
                    c.destroy(target)?;
                }
                Ok(())
            },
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
        // ターゲットインサイト
        card("2-0-223").react(
            Drive,
            |c| {
                c.by_me()
                    && !c
                        .my_hand(|i| i.unit() && i.kind != Kind::Advanced)
                        .is_empty()
            },
            |c| {
                let units = c.my_hand(|i| i.unit() && i.kind != Kind::Advanced);
                if !units.is_empty() {
                    let selected = c.select(&units)?;
                    c.destroy(selected)?;
                    let cost = c.info(selected).cost;
                    for unit in c.units() {
                        if c.info(unit).cost == cost {
                            c.destroy(unit)?;
                        }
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
        // ブロンズバク
        card("2-0-301").on(Drive, |c| {
            if c.my_target().is_some_and(|u| u != c.me && c.is(u, 獣)) {
                c.fetch(|i| i.is(獣))?;
            }
            Ok(())
        }),
        // 春花のコレー
        card("2-0-302")
            .on_self(PlayerAttack, |c| {
                for unit in c.enemies(|g, u| g.has(u, 防御禁止)) {
                    c.damage(unit, 5000.0)?;
                }
                Ok(())
            })
            .on(PlayerAttack, |c| {
                let attacked = c
                    .source()
                    .is_some_and(|u| !c.is_mine(u) && c.state.on_field(u));
                if attacked && c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.give(target, 防御禁止)?;
                }
                Ok(())
            }),
        // 閃槍・ブリューナク
        card("2-0-305")
            .on_self(Drive, brionac)
            .on(TurnStart, |c| c.when_ready(brionac))
            .on(TurnEnd, |c| c.rebirth())
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 武身),
                    |c, u, from| c.grant(u, kw(無我の境地).from(from)),
                )
            }),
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
        // ハーピー
        card("2-0-311")
            .on_self(Drive, |c| c.give(c.me, 神託))
            .on_self(Attack, |c| {
                if c.has(c.me, 神託) {
                    c.grant(c.me, pass(0).until(Event::PostBattle, 1))?;
                    c.strip(c.me, 神託);
                }
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.activate(target, false);
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                let trash = c.theirs().trash;
                if c.by_me() {
                    for card in c.random(&trash, 3) {
                        c.delete(card)?;
                    }
                }
                Ok(())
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
        // 宵闇の魔導書
        card("2-0-335").react(
            Drive,
            |c| c.by_me(),
            |c| {
                c.fetch(|i| i.color == PURPLE)?;
                Ok(())
            },
        ),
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
        // パラライズ・フォグ
        card("2-0-338").react(
            PlayerAttack,
            |c| c.on_me() && !c.mine().hand.is_empty() && !c.units().is_empty(),
            |c| {
                let hand = c.mine().hand;
                if let Some(card) = c.random_one(&hand) {
                    c.destroy(card)?;
                    for unit in c.units() {
                        c.activate(unit, false);
                        c.give(unit, 呪縛)?;
                    }
                }
                Ok(())
            },
        ),
        // マルチタレント
        card("2-0-339")
            .react(Drive, targets_my_field, |c| give_target(c, 固着))
            .react(Win, targets_my_field, |c| give_target(c, セレクトハック))
            .react(Attack, targets_my_field, |c| give_target(c, 不屈)),
        // 抑制剤
        card("2-0-340").react(
            Drive,
            |c| c.target().is_some_and(|u| c.lv(u) >= 2),
            |c| {
                if let Some(target) = c.target() {
                    c.clock(target, -1)?;
                    c.fetch(|i| i.kind == Kind::Intercept)?;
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
        // 灼熱の大地
        card("2-0-344").react(
            Drive,
            |c| c.target().is_some(),
            |c| {
                if let Some(target) = c.target() {
                    for unit in c.units() {
                        c.damage(unit, c.info(target).cost as f32 * 1000.0)?;
                    }
                }
                Ok(())
            },
        ),
        // タイタンの撃砕
        card("2-0-349")
            .react(
                Attack,
                |c| c.by_me() && c.can_pick_if(OpponentsAny, |g, u| g.info(u).cost <= 3),
                |c| {
                    let target = c.pick_if(OpponentsAny, |g, u| g.info(u).cost <= 3)?;
                    c.activate(target, false);
                    Ok(())
                },
            )
            .react(
                TurnStart,
                |c| c.by_me() && c.can_pick(Opponents),
                |c| {
                    let target = c.pick(Opponents)?;
                    c.give(target, 呪縛)
                },
            ),
        // 災厄の教室
        card("2-0-357").react(
            Overclock,
            |c| c.their_target().is_some() && !infants(c).is_empty(),
            |c| {
                for card in infants(c) {
                    c.destroy(card)?;
                }
                Ok(())
            },
        ),
        // 不可侵光壁
        card("2-0-360").react(
            Battle,
            |c| {
                let alive = |unit: Option<u8>| unit.is_some_and(|u| c.state.on_field(u));
                alive(c.source()) && alive(c.target())
            },
            |c| {
                if let (Some(source), Some(target)) = (c.source(), c.target()) {
                    let mine = c.is_mine(source);
                    let (own, rival) = if mine {
                        (source, target)
                    } else {
                        (target, source)
                    };
                    c.turn_bp(own, c.bp(rival))?;
                }
                Ok(())
            },
        ),
        // ホーミングバレット
        card("2-0-367").react(
            Drive,
            |c| c.my_target().is_some() && !c.theirs().field.is_empty(),
            |c| {
                let count = if c.mine().purple <= 2 { 3 } else { 7 };
                for _ in 0..count {
                    let field = c.theirs().field;
                    if let Some(unit) = c.random_one(&field) {
                        c.damage(unit, 1000.0)?;
                    }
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
