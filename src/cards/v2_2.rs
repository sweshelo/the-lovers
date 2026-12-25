use super::prelude::*;

fn find_star(c: &mut Ctx, title: &str) -> Flow {
    c.fetch(|i| i.title == title)?;
    Ok(())
}

fn recall_deleted(c: &mut Ctx, count: usize) -> Flow {
    let deleted = c.mine().delete;
    for card in c.random(&deleted, count) {
        c.relocate(card, Zone::Hand)?;
    }
    Ok(())
}

pub fn is_star(info: &crate::db::Info) -> bool {
    ["織女星ベガ", "牽牛星アルタイル", "天川星デネブ"].contains(&info.title.as_str())
}

pub fn cards() -> Vec<Def> {
    vec![
        // タケミナカタ
        card("2-2-004")
            .on_self(Drive, |c| {
                if c.count(c.own(), 機械) >= 3 {
                    c.speed_move(c.me);
                }
                c.give(c.me, 消滅効果耐性)
            })
            .on_self(Attack, |c| {
                let mine = c.mine();
                let ready = !mine.deck.is_empty() && mine.trigger.len() < MAX_TRIGGER;
                if c.count(c.own(), 機械) >= 3 && ready {
                    let card = c.search()?;
                    c.relocate(card, Zone::Trigger)?;
                }
                Ok(())
            }),
        // 織女星ベガ
        card("2-2-010")
            .on_self(Drive, |c| find_star(c, "天川星デネブ"))
            .on(Drive, |c| {
                match c.my_target().map(|u| c.info(u).title.as_str()) {
                    Some("天川星デネブ") => {
                        c.fetch(|i| i.kind == Kind::Trigger)?;
                        Ok(())
                    }
                    Some("牽牛星アルタイル") => {
                        for unit in c.allies(|g, u| is_star(g.info(u))) {
                            c.grant(unit, pass(3))?;
                            c.base_bp(unit, 1000.0)?;
                        }
                        Ok(())
                    }
                    _ => Ok(()),
                }
            }),
        // ヴァイスドラッヘ
        card("2-2-011")
            .on_self(Drive, |c| {
                let machines = c.allies(|g, u| g.is(u, 機械));
                let selected = if c.can_pick_if(OpponentsAny, |g, u| !g.active(u)) {
                    Some(c.pick_if(OpponentsAny, |g, u| !g.active(u))?)
                } else {
                    None
                };
                for unit in machines {
                    c.clock(unit, 1)?;
                }
                match selected {
                    Some(target) => c.delete(target),
                    None => Ok(()),
                }
            })
            .on(Drive, |c| {
                let machine = c.my_target().is_some_and(|u| u != c.me && c.is(u, 機械));
                if machine {
                    for unit in c.allies(|g, u| g.is(u, 機械)) {
                        c.clock(unit, 1)?;
                    }
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                if c.can_pick_if(OwnsAny, |g, u| g.is(u, 機械)) {
                    for unit in c.pick_many(c.own(), OwnsAny, 2, |g, u| g.is(u, 機械))? {
                        c.give(unit, 加護)?;
                    }
                }
                Ok(())
            }),
        // 完善神アフラ・マズダ
        card("2-2-012")
            .on_self(Drive, |c| c.give(c.me, 加護))
            .usable(|g, me| {
                let own = g.owner(me);
                g.selectable(own, Owns, |_, _| true) && g.selectable(own, Opponents, |_, _| true)
            })
            .on_self(Boot, |c| {
                let targets = [c.pick(Owns)?, c.pick(Opponents)?];
                for unit in targets {
                    c.delete(unit)?;
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                let deleted = c.mine().delete;
                let units = c.only(&deleted, |g, u| {
                    g.info(u).kind == Kind::Unit && g.info(u).cost <= 3
                });
                if c.my_turn() && c.mine().field.len() < MAX_FIELD {
                    if let Some(unit) = c.random_one(&units) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            }),
        // マリンステラガール
        card("2-2-014")
            .on_self(Drive, |c| {
                c.fetch(|i| i.is(海洋))?;
                Ok(())
            })
            .usable(|g, me| !g.player(g.owner(me)).hand.is_empty())
            .on_self(Boot, |c| {
                let hand = c.mine().hand;
                let card = c.select(&hand)?;
                c.destroy(card)?;
                c.draw(1);
                Ok(())
            }),
        // 牽牛星アルタイル
        card("2-2-016")
            .on_self(Drive, |c| find_star(c, "織女星ベガ"))
            .on(Drive, |c| {
                match c.my_target().map(|u| c.info(u).title.as_str()) {
                    Some("織女星ベガ") => {
                        c.fetch(|i| i.kind == Kind::Intercept)?;
                        Ok(())
                    }
                    Some("天川星デネブ") => {
                        let field = c.theirs().field;
                        for unit in c.random(&field, 3) {
                            c.give(unit, 沈黙)?;
                            c.base_bp(unit, -1000.0)?;
                        }
                        Ok(())
                    }
                    _ => Ok(()),
                }
            }),
        // 雪解刀のヤヨイ
        card("2-2-017")
            .on_self(Drive, |c| {
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.clock(target, 2)?;
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                let hand = c.theirs().hand;
                if !hand.is_empty() {
                    let card = c.select(&hand)?;
                    c.destroy(card)?;
                }
                Ok(())
            }),
        // 虚悪神アンラ・マンユ
        card("2-2-018")
            .on_self(Drive, |c| c.give(c.me, 不滅))
            .usable(|g, me| {
                let own = g.owner(me);
                g.player(own).trash.len() >= 3 && g.selectable(own, Opponents, |_, _| true)
            })
            .on_self(Boot, |c| {
                let target = c.pick(Opponents)?;
                let trash = c.mine().trash;
                for card in c.random(&trash, 3) {
                    c.relocate(card, Zone::Deck)?;
                }
                c.give(target, 沈黙)?;
                c.destroy(target)
            })
            .on(TurnEnd, |c| {
                if c.my_turn() {
                    let deck = c.mine().deck;
                    for card in c.random(&deck, 5) {
                        c.destroy(card)?;
                    }
                }
                Ok(())
            })
            .on_self(Battle, |c| {
                c.base_bp(c.me, -3000.0)?;
                Ok(())
            }),
        // 勇機バトルキッド
        card("2-2-021")
            .on_self(Drive, |c| c.give(c.me, 秩序の盾))
            .on_self(Battle, |c| {
                if c.choose(c.own(), true, true)? == 1 {
                    c.turn_bp(c.me, 2000.0)?;
                } else {
                    c.draw(1);
                }
                Ok(())
            }),
        // 天川星デネブ
        card("2-2-022")
            .on_self(Drive, |c| find_star(c, "牽牛星アルタイル"))
            .on(Drive, |c| {
                match c.my_target().map(|u| c.info(u).title.as_str()) {
                    Some("牽牛星アルタイル") => {
                        let hand = c.mine().hand;
                        if !hand.is_empty() {
                            let card = c.select(&hand)?;
                            c.destroy(card)?;
                            c.draw(1);
                        }
                        Ok(())
                    }
                    Some("織女星ベガ") => {
                        for unit in c.allies(|g, u| is_star(g.info(u))) {
                            c.give(unit, 秩序の盾)?;
                            c.base_bp(unit, 1000.0)?;
                        }
                        Ok(())
                    }
                    _ => Ok(()),
                }
            }),
        // 轟戦機ヴァルドライバー
        card("2-2-024")
            .usable(|g, me| g.selectable(g.owner(me), OwnsAny, |_, u| u != me))
            .on_self(Boot, |c| {
                let me = c.me;
                let target = c.pick_if(OwnsAny, |_, u| u != me)?;
                c.bounce(target, Zone::Hand)?;
                c.cp(c.own(), 1);
                c.base_bp(me, 1000.0)?;
                Ok(())
            })
            .on_self(Drive, |c| {
                let space = c.mine().field.len() < MAX_FIELD;
                for unit in c.theirs().field {
                    c.base_bp(unit, -1000.0)?;
                }
                if space {
                    let deck = c.mine().deck;
                    let targets = c.only(&deck, |g, u| {
                        g.info(u).kind == Kind::Unit && g.info(u).cost == 3
                    });
                    if let Some(unit) = c.random_one(&targets) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            }),
        // ジャック・オー・ランタン
        card("2-2-030")
            .usable(|_, _| true)
            .on_self(Boot, |c| {
                c.base_bp(c.me, -1000.0)?;
                c.purple(c.own(), 1);
                Ok(())
            })
            .on_self(Break, |c| {
                let hand = c.mine().hand;
                let targets = c.only(&hand, |g, u| g.info(u).kind == Kind::Intercept);
                if let Some(card) = c.random_one(&targets) {
                    c.cost(card, -1);
                }
                Ok(())
            }),
        // 月虹のささめき
        card("2-2-035").react(
            Drive,
            |c| {
                let mine = c.mine();
                c.by_me() && c.colors(true) >= 3 && mine.hand.len() >= 2 && mine.deck.len() >= 2
            },
            |c| {
                let hand = c.mine().hand;
                let discarded = c.select_n(c.own(), &hand, 2)?;
                let drawn = c.search_n(2)?;
                for card in discarded {
                    c.destroy(card)?;
                }
                for card in drawn {
                    c.relocate(card, Zone::Hand)?;
                }
                Ok(())
            },
        ),
        // 至上のコレクター
        card("2-2-038").react(
            TurnEnd,
            |c| {
                let units = c.mine().trash.into_iter().filter(|&u| c.info(u).unit());
                let species = units.fold(0, |bits, u| bits | c.info(u).species);
                c.my_turn() && species.count_ones() >= 8
            },
            |c| {
                for card in c.mine().trash {
                    c.relocate(card, Zone::Deck)?;
                }
                c.shuffle_deck();
                c.draw(2);
                Ok(())
            },
        ),
        // 結集セシ化身タチ
        card("2-2-046").react(
            Drive,
            |c| {
                c.mine().field.len() < MAX_FIELD
                    && c.my_target().is_some_and(|u| c.is(u, 武身))
                    && c.mine()
                        .deck
                        .iter()
                        .any(|&u| c.is(u, 武身) && c.info(u).cost <= 5)
            },
            |c| {
                let deck = c.mine().deck;
                let targets = c.only(&deck, |g, u| g.is(u, 武身) && g.info(u).cost <= 5);
                if let Some(unit) = c.random_one(&targets) {
                    c.summon(unit)?;
                }
                Ok(())
            },
        ),
        // 未知との遭遇
        card("2-2-057").react(
            Drive,
            |c| c.by_me() && c.has_color(GREEN) && c.has_color(PURPLE),
            |c| {
                if let Some(target) = c.target() {
                    c.base_bp(target, 2000.0)?;
                    c.cp(c.own(), 1);
                    c.purple(c.own(), 1);
                }
                Ok(())
            },
        ),
        // カーネージ
        card("2-2-059").react(
            Drive,
            |c| c.by_me() && c.has_color(RED) && c.can_pick(Opponents),
            |c| {
                let target = c.pick(Opponents)?;
                c.give(target, オーバーヒート)?;
                c.damage(target, 1500.0)?;
                c.purple(c.own(), 1);
                Ok(())
            },
        ),
        // 未来探偵ホームズ
        card("2-2-105")
            .on_self(Drive, |c| {
                let field = c.mine().field;
                for card in c.mine().hand.into_iter().chain(field) {
                    c.clock(card, 1)?;
                }
                Ok(())
            })
            .on(Overclock, |c| {
                if c.my_target().is_some() && c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.damage(target, 3000.0)?;
                }
                Ok(())
            })
            .on_self(Break, |c| {
                for card in c.mine().hand {
                    if c.info(card).unit() && c.info(card).color == RED {
                        c.cost(card, -1);
                    }
                }
                Ok(())
            }),
        // 空戦型キャタピワラシ
        card("2-2-107")
            .usable(|g, me| {
                let field = &g.player(1 - g.owner(me)).field;
                field.iter().any(|&u| !g.active(u))
            })
            .on_self(Boot, |c| {
                for unit in c.enemies(|g, u| !g.active(u)) {
                    c.damage(unit, 2000.0)?;
                }
                Ok(())
            })
            .on_self(Drive, |c| {
                let filter = |g: &Game, u| g.is(u, 機械) && g.info(u).cost <= 3;
                if c.mine().field.len() < MAX_FIELD && c.can_pick_if(Anyone, filter) {
                    let target = c.pick_if(Anyone, filter)?;
                    c.copy(target)?;
                }
                Ok(())
            }),
        // ガンメタルドラゴン
        card("2-2-112")
            .usable(|g, me| {
                let own = g.owner(me);
                g.selectable(own, Owns, |_, _| true) && g.selectable(own, Opponents, |_, _| true)
            })
            .on_self(Boot, |c| {
                if c.can_pick(Owns) && c.can_pick(Opponents) {
                    for unit in [c.pick(Owns)?, c.pick(Opponents)?] {
                        c.give(unit, 沈黙)?;
                    }
                }
                Ok(())
            })
            .on(TurnStart, |c| {
                if c.by_me() && c.can_pick_if(OpponentsAny, |g, u| g.has(u, 沈黙)) {
                    let target = c.pick_if(OpponentsAny, |g, u| g.has(u, 沈黙))?;
                    c.destroy(target)?;
                }
                Ok(())
            }),
        // 暴戦士モルドレッド
        card("2-2-119")
            .usable(|g, me| {
                let own = g.owner(me);
                g.player(own).cp >= 1 && g.selectable(own, Opponents, |_, _| true)
            })
            .on_self(Boot, |c| {
                if !c.theirs().field.is_empty() {
                    let target = c.pick(Opponents)?;
                    c.give(target, 強制防御)?;
                    c.cp(c.own(), -1);
                }
                Ok(())
            })
            .on_self(Drive, |c| {
                let trash = c.mine().trash;
                for card in trash {
                    c.relocate(card, Zone::Deck)?;
                }
                for unit in c.allies(|g, u| g.is(u, 英雄)) {
                    c.base_bp(unit, trash.len() as f32 * 500.0)?;
                }
                c.give(c.me, 貫通)
            }),
        // 巨狼少女フェンリル
        card("2-2-120")
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, _| c.theirs().field.len() >= 2 && c.mine().field.is_empty(),
                    |c, u, from| {
                        c.field_cost(u, -3, from);
                        Ok(())
                    },
                )
            })
            .on_self(Drive, |c| {
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    let bp = c.bp(target);
                    c.destroy(target)?;
                    c.base_bp(c.me, bp)?;
                }
                Ok(())
            })
            .on(Intercept, |c| {
                if !c.by_me() {
                    for unit in c.theirs().field {
                        c.base_bp(unit, -1000.0)?;
                    }
                }
                Ok(())
            }),
        // 遊魔戦姫プルソン
        card("2-2-126")
            .on_self(Drive, |c| {
                c.purple(c.own(), c.mine().trigger.len() as i32);
                Ok(())
            })
            .on(TurnEnd, |c| {
                if c.my_turn() && c.mine().trigger.len() < MAX_TRIGGER {
                    let deck = c.mine().deck;
                    let targets = c.only(&deck, |g, u| g.info(u).kind == Kind::Intercept);
                    if let Some(card) = c.random_one(&targets) {
                        c.relocate(card, Zone::Trigger)?;
                    }
                }
                Ok(())
            }),
        // 謎の来訪者
        card("2-2-130")
            .react(Drive, |c| c.by_me(), |c| recall_deleted(c, 1))
            .react(TurnEnd, |c| c.by_me(), |c| recall_deleted(c, 2)),
    ]
}
