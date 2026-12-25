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

fn evil_eye(c: &mut Ctx) -> Flow {
    let field = c.theirs().field;
    if let Some(target) = c.random_one(&field) {
        c.damage(target, 3000.0)?;
    }
    Ok(())
}

fn gram(c: &mut Ctx) -> Flow {
    if c.can_pick_if(OpponentsAny, |g, u| g.lv(u) >= 2) {
        let target = c.pick_if(OpponentsAny, |g, u| g.lv(u) >= 2)?;
        c.destroy(target)?;
    }
    Ok(())
}

/// デッキにある、コストが同じで種族が 1 つも重ならないユニット
fn strangers(c: &Ctx, unit: u8) -> Cards {
    let Info { cost, species, .. } = *c.info(unit);
    c.my_deck(|i| i.kind == Kind::Unit && i.cost == cost && i.species & species == 0)
}

pub fn cards() -> Vec<Def> {
    vec![
        // ブラスター・レイア
        card("2-2-003")
            .on_self(Drive, |c| {
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.choose(c.own(), true, c.can_pick(OpponentsAny))? == 1 {
                    c.turn_bp(c.me, 3000.0)?;
                } else {
                    let target = c.pick(OpponentsAny)?;
                    c.damage(target, 3000.0)?;
                }
                Ok(())
            }),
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
        // 邪神エキドナ
        card("2-2-005")
            .on(Drive, |c| match c.their_target() {
                Some(target) => c.give(target, オーバーヒート),
                None => Ok(()),
            })
            .on_self(Break, |c| {
                let theirs = c.theirs().field;
                for unit in c.mine().field.into_iter().chain(theirs) {
                    c.damage(unit, theirs.len() as f32 * 1000.0)?;
                }
                Ok(())
            }),
        // 魔眼王バロール
        card("2-2-006")
            .usable(|g, me| g.count(g.owner(me), 巨人) >= 2)
            .on_self(Boot, |c| {
                let resting = c.allies(|g, u| g.is(u, 巨人) && !g.active(u));
                if c.count(c.own(), 巨人) >= 2 {
                    if let Some(target) = c.random_one(&resting) {
                        c.activate(target, true);
                    }
                }
                Ok(())
            })
            .on_self(Drive, |c| {
                for _ in 0..5 {
                    evil_eye(c)?;
                }
                Ok(())
            })
            .on(Attack, |c| match c.my_target() {
                Some(attacker) if c.is(attacker, 巨人) => evil_eye(c),
                _ => Ok(()),
            }),
        // ONI店長
        card("2-2-007")
            .on_self(Drive, |c| c.give(c.me, 神託))
            .usable(|g, me| !g.player(1 - g.owner(me)).field.is_empty())
            .on_self(Boot, |c| {
                let field = c.theirs().field;
                match c.random_one(&field) {
                    Some(unit) => c.give(unit, 呪縛),
                    None => Ok(()),
                }
            })
            .on(TurnStart, |c| {
                if c.my_turn() && c.has(c.me, 神託) && c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.activate(target, false);
                    c.strip(c.me, 神託);
                }
                Ok(())
            }),
        // ゴッドマムート
        card("2-2-008")
            .on_self(Drive, |c| c.give(c.me, 破壊効果耐性))
            .on_self(Attack, |c| {
                if c.count(c.own(), 神獣) >= 3 {
                    for unit in c.theirs().field {
                        c.activate(unit, false);
                    }
                }
                Ok(())
            })
            .on(Block, |c| {
                if c.my_target().is_some() {
                    for unit in c.allies(|g, u| g.is(u, 神獣)) {
                        c.turn_bp(unit, 1000.0)?;
                    }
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
        // ケロルド・ダンゾウ
        card("2-2-013").on(TurnStart, |c| {
            if !c.my_turn() && c.theirs().hand.len() >= 4 {
                c.bounce(c.me, Zone::Hand)?;
                let hand = c.theirs().hand;
                let card = c.select_n(c.opp(), &hand, 1)?[0];
                c.destroy(card)?;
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
        // 収奪のトリニティ
        card("2-2-020").on_self(Drive, |c| {
            let combo = c.green_combo(2);
            let pickable = c.can_pick(Opponents);
            if combo && pickable {
                let target = c.pick(Opponents)?;
                c.base_bp(target, -2000.0)?;
            }
            if combo {
                c.base_bp(c.me, 2000.0)?;
            }
            let stolen = c.theirs().cp.min(12);
            if stolen >= 1 {
                c.cp(c.opp(), -stolen);
                c.cp(c.own(), stolen);
            }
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
        // 聖導師マリア
        card("2-2-027")
            .on_self(Drive, |c| {
                if c.can_pick_if(Anyone, |g, u| g.info(u).cost <= 2) {
                    let target = c.pick_if(Anyone, |g, u| g.info(u).cost <= 2)?;
                    c.bounce(target, Zone::Hand)?;
                }
                Ok(())
            })
            .on_self(Break, |c| {
                if c.mine().purple >= 3 && c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.bounce(target, Zone::Hand)?;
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
        // 妖精王オベロン
        card("2-2-031")
            .usable(|g, me| {
                let own = g.owner(me);
                !g.player(own).trigger.is_empty()
                    && g.selectable(own, OwnsAny, |g, u| g.info(u).cost >= 3)
            })
            .on_self(Boot, |c| {
                let trigger = c.mine().trigger;
                if let Some(card) = c.random_one(&trigger) {
                    c.destroy(card)?;
                }
                let target = c.pick_if(OwnsAny, |g, u| g.info(u).cost >= 3)?;
                c.speed_move(target);
                Ok(())
            })
            .on_self(Drive, |c| {
                let field = c.theirs().field;
                if c.mine().purple < 3 || field.is_empty() {
                    return Ok(());
                }
                let broken = c.enemies(|g, u| g.bp(u) <= 3000.0).len();
                for unit in field {
                    c.base_bp(unit, -3000.0)?;
                }
                c.purple(c.own(), -3);
                c.life(c.opp(), -(broken.min(2) as i32));
                Ok(())
            }),
        // みんななかよし！
        card("2-2-034").react(
            Drive,
            |c| {
                let colors = c
                    .units()
                    .into_iter()
                    .fold(0u8, |bits, u| bits | 1 << c.info(u).color);
                c.by_me() && colors.count_ones() == 5
            },
            |c| {
                for player in [0, 1] {
                    c.draw_for(player, 7);
                    c.cp(player, -12);
                }
                Ok(())
            },
        ),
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
        // 進化の奇跡
        card("2-2-053").react(
            Attack,
            |c| c.my_target().is_some() && !c.allies(|g, u| g.card(u).bp < g.bp(u)).is_empty(),
            |c| {
                for unit in c.allies(|g, u| g.card(u).bp < g.bp(u)) {
                    c.grant(unit, kw(貫通).turn_end())?;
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
        // 魔弾
        card("2-2-058").react(
            Drive,
            |c| {
                let cheap = !c.enemies(|g, u| g.info(u).cost <= 7).is_empty();
                c.by_me() && c.room() > 0 && c.has_color(YELLOW) && cheap
            },
            |c| {
                if c.can_pick_if(OpponentsAny, |g, u| g.info(u).cost <= 7) {
                    let target = c.pick_if(OpponentsAny, |g, u| g.info(u).cost <= 7)?;
                    c.copy(target)?;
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
        // 魔導の心得
        card("2-2-060").react(
            Drive,
            |c| c.by_me(),
            |c| {
                if c.choose(c.own(), true, true)? == 2 {
                    let cards = c.my_deck(|i| i.kind == Kind::Intercept);
                    if let Some(card) = c.random_one(&cards) {
                        c.relocate(card, Zone::Trigger)?;
                    }
                } else {
                    c.purple(c.own(), 1);
                }
                Ok(())
            },
        ),
        // 電獣戦士ロビン
        card("2-2-102")
            .on_self(Drive, |c| {
                let Player { deck, trigger, .. } = *c.mine();
                if trigger.len() < MAX_TRIGGER {
                    if let Some(card) = c.random_one(&deck) {
                        c.relocate(card, Zone::Trigger)?;
                    }
                }
                Ok(())
            })
            .usable(|g, _| g.state.players.iter().all(|p| !p.trigger.is_empty()))
            .on_self(Boot, |c| {
                for player in [c.own(), c.opp()] {
                    let trigger = c.player(player).trigger;
                    if let Some(card) = c.random_one(&trigger) {
                        c.destroy(card)?;
                    }
                }
                Ok(())
            }),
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
        // 巨盗タウロス
        card("2-2-108").on_self(Drive, |c| {
            let Player { hand, deck, .. } = *c.mine();
            if hand.len() <= 6 {
                let cards = c.random(&deck, 3);
                if !cards.is_empty() {
                    let selected = c.select(&cards)?;
                    c.relocate(selected, Zone::Hand)?;
                    for card in cards {
                        if card != selected {
                            c.delete(card)?;
                        }
                    }
                }
            }
            Ok(())
        }),
        // パティ・シエル
        card("2-2-109")
            .on_self(Drive, |c| {
                let me = c.me;
                if c.can_pick_if(OwnsAny, |_, u| u != me) {
                    let target = c.pick_if(OwnsAny, |_, u| u != me)?;
                    c.bounce(target, Zone::Hand)?;
                    let discount = Delta::new(Mod::Cost, -1.0).permanent();
                    c.g.state.push_delta(target, discount);
                }
                Ok(())
            })
            .usable(|g, me| g.selectable(g.owner(me), All, |_, _| true))
            .on_self(Boot, |c| {
                let target = c.pick(All)?;
                c.clock(target, -1)
            }),
        // 宇宙の歌姫アイリーン
        card("2-2-110").on_self(Drive, |c| {
            let hand = c.mine().hand;
            if c.choose(c.own(), true, !hand.is_empty() && hand.len() < MAX_HAND)? == 1 {
                c.life(c.own(), 1);
            } else {
                let card = c.select(&hand)?;
                c.g.make_copy(c.own(), card, Zone::Hand);
            }
            Ok(())
        }),
        // 黒翼のルイス
        card("2-2-111").on(Drive, |c| {
            if let Some(target) = c.their_target() {
                let present = c.state.on_field(target);
                let intercepts = c.my_trash(|i| i.kind == Kind::Intercept);
                c.destroy(c.me)?;
                if present {
                    c.give(target, 沈黙)?;
                }
                if let Some(card) = c.random_one(&intercepts) {
                    c.relocate(card, Zone::Hand)?;
                }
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
        // 蒼の姫
        card("2-2-113").on(Break, |c| {
            if let Some(broken) = c.my_target().filter(|&u| c.is(u, 魔導士)) {
                if !c.broken_by_effect() {
                    c.relocate(broken, Zone::Hand)?;
                } else if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.g.death_counter(target, 1);
                }
            }
            Ok(())
        }),
        // 玲剣・グラム
        card("2-2-114")
            .on_self(Drive, gram)
            .on(TurnStart, |c| c.when_ready(gram))
            .on(TurnEnd, |c| c.rebirth()),
        // 海底王デスクラーケン
        card("2-2-115")
            .on_self(Drive, |c| {
                let (high, low) = (
                    c.enemies(|g, u| g.lv(u) >= 2),
                    c.enemies(|g, u| g.lv(u) == 1),
                );
                let blue = c.my_trash(|i| i.color == BLUE).len();
                for unit in high {
                    c.destroy(unit)?;
                }
                for unit in low {
                    c.clock(unit, 1)?;
                }
                if blue >= 10 {
                    c.speed_move(c.me);
                }
                Ok(())
            })
            .on(Battle, |c| match c.target() {
                Some(target) if c.source() == Some(c.me) => c.destroy(target),
                _ => Ok(()),
            })
            .on(PlayerAttack, |c| {
                if c.source() == Some(c.me) {
                    for unit in c.theirs().field {
                        c.give(unit, 沈黙)?;
                        c.g.death_counter(unit, 1);
                    }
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
        // グレンデル
        card("2-2-121").on(Drive, |c| {
            if let Some(target) = c.their_target().filter(|_| c.state.on_field(c.me)) {
                c.destroy(c.me)?;
                c.grant(target, kw(進化禁止).turn_end())?;
                c.fetch(|i| i.kind == Kind::Intercept)?;
                c.purple(c.own(), 1);
            }
            Ok(())
        }),
        // ダンゴマシン
        card("2-2-122")
            .on_self(Drive, |c| {
                c.purple(c.own(), 1);
                Ok(())
            })
            .on(Drive, |c| {
                if c.my_target().is_some_and(|u| u != c.me && c.is(u, 昆虫)) {
                    c.purple(c.own(), 1);
                }
                Ok(())
            })
            .on_self(Break, |c| {
                c.fetch(|i| i.is(昆虫))?;
                Ok(())
            }),
        // クワガイスト
        card("2-2-123")
            .on_self(Drive, |c| {
                let insects = c.my_trash(|i| i.kind == Kind::Unit && i.cost <= 7 && i.is(昆虫));
                if c.mine().field.len() <= 3 && c.mine().purple >= 2 && !insects.is_empty() {
                    for unit in c.random(&insects, 2) {
                        c.summon(unit)?;
                    }
                    c.purple(c.own(), -2);
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                let insects = c.allies(|g, u| g.is(u, 昆虫));
                if c.my_turn() && insects.len() >= 3 {
                    for unit in insects {
                        c.base_bp(unit, 1000.0)?;
                    }
                }
                Ok(())
            }),
        // ナイトシーカー
        card("2-2-124")
            .in_trash(TurnStart, |c| {
                if !c.by_me() && c.mine().purple >= 5 && c.room() > 0 {
                    c.summon(c.me)?;
                }
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                let hand = c.mine().hand;
                if c.choose(c.own(), !hand.is_empty(), true)? == 1 {
                    let card = c.select(&hand)?;
                    c.delete(card)?;
                    let triggers = c.my_trash(|i| i.kind == Kind::Trigger);
                    for card in c.random(&triggers, 2) {
                        c.relocate(card, Zone::Hand)?;
                    }
                } else {
                    c.fetch(|i| i.kind == Kind::Trigger)?;
                }
                Ok(())
            }),
        // 闇黒教授モリアーティ
        card("2-2-125")
            .on_self(Drive, |c| {
                if c.mine().purple >= 3 {
                    for unit in c.enemies(|g, u| g.lv(u) >= 2) {
                        c.destroy(unit)?;
                    }
                }
                Ok(())
            })
            .on(Drive, |c| {
                if let Some(target) = c.their_target().filter(|&u| c.lv(u) == 1) {
                    c.clock(target, 1)?;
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
        // 路線変更
        card("2-2-133").react(
            Drive,
            |c| {
                let fits = |u| c.info(u).cost <= 4 && !strangers(c, u).is_empty();
                c.by_me() && c.room() > 0 && c.target().is_some_and(fits)
            },
            |c| {
                if let Some(target) = c.target() {
                    let units = strangers(c, target);
                    if !units.is_empty() {
                        c.bounce(target, Zone::Deck)?;
                        if let Some(unit) = c.random_one(&units) {
                            c.summon(unit)?;
                        }
                    }
                }
                Ok(())
            },
        ),
        // 氷獄の麗人
        card("2-2-143").react(
            Break,
            |c| c.my_target().is_some(),
            |c| {
                let room = c.room() > 0;
                if c.choose(c.own(), true, room)? == 2 {
                    let units = c.my_trash(|i| i.kind == Kind::Unit && i.cost <= 2);
                    if let Some(unit) = c.random_one(&units) {
                        c.summon(unit)?;
                    }
                } else {
                    c.fetch(|i| i.kind == Kind::Intercept)?;
                }
                Ok(())
            },
        ),
    ]
}
