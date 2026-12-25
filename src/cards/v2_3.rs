use super::prelude::*;

fn destroy_all_triggers(c: &mut Ctx) -> Flow {
    let second = c.player(1).trigger;
    for card in c.player(0).trigger.into_iter().chain(second) {
        c.destroy(card)?;
    }
    Ok(())
}

fn weaken_one(c: &mut Ctx) -> Flow {
    let field = c.theirs().field;
    if let Some(unit) = c.random_one(&field) {
        c.base_bp(unit, -2000.0)?;
    }
    Ok(())
}

fn is_star(info: &crate::db::Info) -> bool {
    super::v2_2::is_star(info)
}

fn beast_in_deck(g: &Game, me: u8) -> bool {
    let deck = &g.player(g.owner(me)).deck;
    deck.iter().any(|&u| g.info(u).unit() && g.is(u, 四聖獣))
}
fn bury_beast(c: &mut Ctx) -> Flow {
    let deck = c.mine().deck;
    let beasts = c.only(&deck, |g, u| g.info(u).unit() && g.is(u, 四聖獣));
    if !beasts.is_empty() {
        let card = c.select(&beasts)?;
        c.destroy(card)?;
    }
    Ok(())
}

/// 絶魔王アスモデウスの「ソロモンへの反逆」によるダメージ
const REBELLION: u8 = 200;
/// 炉皇女ヘスティアの「ハピネスクッキング」によるダメージ
const COOKING: [u8; 2] = [201, 202];

fn larvae(c: &Ctx, cost: i32) -> Cards {
    c.my_deck(|i| i.kind == Kind::Unit && i.is(昆虫) && i.cost == cost)
}

/// 墜天の刻印
const FALLEN: u8 = 204;

pub fn cards() -> Vec<Def> {
    vec![
        // グランツティーガー
        card("2-3-001").on_self(Drive, |c| {
            let filter = |g: &Game, u| g.is(u, 機械) && g.info(u).cost >= 2;
            if c.can_pick_if(OwnsAny, filter) {
                let target = c.pick_if(OwnsAny, filter)?;
                c.speed_move(target);
            }
            Ok(())
        }),
        // バッド・オー・ランタン
        card("2-3-002")
            .on_self(Drive, |c| {
                c.fetch(|i| i.is(道化師))?;
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                if c.can_pick_if(OpponentsAny, |g, u| g.has(u, 防御禁止)) {
                    let target = c.pick_if(OpponentsAny, |g, u| g.has(u, 防御禁止))?;
                    c.damage(target, 5000.0)?;
                }
                Ok(())
            }),
        // クリムゾンドルクス
        card("2-3-004")
            .usable(|g, me| g.selectable(g.owner(me), Owns, |_, _| true))
            .on_self(Boot, |c| {
                let target = c.pick(Owns)?;
                c.speed_move(target);
                c.grant(target, kw(防御禁止).turn_end())
            })
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| {
                        c.dynamic_cost(u, Formula::Allies(昆虫, -1), from);
                        Ok(())
                    },
                )
            })
            .on_self(Drive, |c| {
                if c.can_pick_if(OwnsAny, |g, u| g.is(u, 昆虫)) {
                    let sacrifice = c.pick_if(OwnsAny, |g, u| g.is(u, 昆虫))?;
                    let bp = c.bp(sacrifice);
                    c.destroy(sacrifice)?;
                    for unit in c.theirs().field {
                        c.damage(unit, bp)?;
                    }
                }
                Ok(())
            }),
        // 炉皇女ヘスティア
        card("2-3-005")
            .on_self(Drive, |c| {
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.marked_damage(target, 4000.0, COOKING[0])?;
                }
                Ok(())
            })
            .on(Break, |c| {
                let by_damage = c.source_card() == Some(c.me) && c.s.cause == Cause::Damage;
                let Some(broken) = c.target().filter(|_| by_damage) else {
                    return Ok(());
                };
                if c.card(broken).leaving.map(|l| l.0) != Some(Zone::Trash) {
                    return Ok(());
                }
                let hit = |code| {
                    let deltas = c.state.deltas(broken);
                    deltas.iter().any(|d| d.source == c.me && d.code == code)
                };
                let (first, second) = (hit(COOKING[0]), hit(COOKING[1]));
                let staying = |g: &Game, u| g.card(u).leaving.is_none();
                if first && c.can_pick_if(OpponentsAny, staying) {
                    let target = c.pick_if(OpponentsAny, staying)?;
                    c.marked_damage(target, 3000.0, COOKING[1])?;
                }
                if second {
                    for unit in c.theirs().field {
                        c.damage(unit, 2000.0)?;
                    }
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                if c.my_turn() && c.mine().hand.len() < MAX_HAND {
                    c.make_random(魔導士, 1);
                }
                Ok(())
            }),
        // 黄金魍魎ゴ・ルード
        card("2-3-007")
            .on_self(Drive, |c| {
                let deck = c.mine().deck;
                let targets = c.only(&deck, |g, u| {
                    g.info(u).kind == Kind::Unit && g.info(u).cost <= 3
                });
                match c.random_one(&targets) {
                    Some(card) => c.delete(card),
                    None => Ok(()),
                }
            })
            .on_self(Break, |c| {
                let deleted = c.mine().delete;
                let targets = c.only(&deleted, |g, u| {
                    g.info(u).kind == Kind::Unit && g.info(u).cost <= 3
                });
                if c.mine().field.len() < MAX_FIELD {
                    if let Some(unit) = c.random_one(&targets) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            }),
        // ジキル＆ハイド
        card("2-3-009")
            .on_self(Drive, |c| {
                let small = c.enemies(|g, u| g.info(u).cost <= 2);
                let silenced = c.allies(|g, u| g.has(u, 沈黙));
                match c.choose(c.own(), !small.is_empty(), !silenced.is_empty())? {
                    1 => {
                        for unit in c.random(&small, 2) {
                            c.bounce(unit, Zone::Hand)?;
                        }
                    }
                    2 => silenced.iter().for_each(|&u| c.strip(u, 沈黙)),
                    _ => {}
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                if c.by_me() {
                    let deck = c.mine().deck;
                    for card in c.random(&deck, 3) {
                        c.delete(card)?;
                    }
                }
                Ok(())
            }),
        // 天竜ヘブンズドラゴン
        card("2-3-010")
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| {
                        c.dynamic_cost(u, Formula::Deleted, from);
                        Ok(())
                    },
                )
            })
            .on_self(Drive, |c| {
                let (mine, theirs) = (*c.mine(), *c.theirs());
                for unit in mine.field.into_iter().chain(theirs.field) {
                    if !c.is(unit, ドラゴン) {
                        c.delete(unit)?;
                    }
                }
                for card in mine.trash.into_iter().chain(theirs.trash) {
                    if c.info(card).body() && !c.is(card, ドラゴン) {
                        c.delete(card)?;
                    }
                }
                c.give(c.me, 加護)?;
                c.give(c.me, 沈黙効果耐性)
            }),
        // マキガイさん
        card("2-3-011").on_self(Drive, |c| {
            c.fetch(|i| i.body() && i.color == BLUE)?;
            Ok(())
        }),
        // 霊銃のエクソシスト
        card("2-3-013").on_self(Drive, |c| {
            let hand = c.theirs().hand;
            let targets = c.only(&hand, |g, u| g.info(u).unit() && g.lv(u) >= 2);
            match c.random_one(&targets) {
                Some(card) => c.destroy(card),
                None => Ok(()),
            }
        }),
        // 人剣のイサミ
        card("2-3-014")
            .on_self(Drive, |c| {
                if c.count(c.own(), 侍) >= 3 {
                    let strongest = c.strongest(&c.theirs().field);
                    if let Some(unit) = c.random_one(&strongest) {
                        c.destroy(unit)?;
                    }
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                let samurai = c.my_deck(|i| i.unit() && i.is(侍));
                if c.my_turn() && !samurai.is_empty() {
                    let card = c.select(&samurai)?;
                    c.destroy(card)?;
                }
                Ok(())
            })
            .on_self(Break, |c| {
                if c.broken_by_effect() {
                    let samurai = c.my_trash(|i| i.kind == Kind::Unit && i.is(侍) && i.cost <= 4);
                    if let Some(unit) = c.random_one(&samurai) {
                        c.summon(unit)?;
                        c.delete(c.me)?;
                    }
                }
                Ok(())
            }),
        // 神槍戦騎オーディン
        card("2-3-015")
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| {
                        c.dynamic_cost(u, Formula::TrashColor(BLUE), from);
                        Ok(())
                    },
                )
            })
            .on_self(Drive, |c| {
                let bp = c.bp(c.me);
                for unit in c.enemies(|g, u| g.bp(u) >= bp) {
                    c.destroy(unit)?;
                }
                Ok(())
            })
            .usable(|g, me| {
                let owner = g.player(g.owner(me));
                owner.trash.len() >= 3 && owner.hand.len() < MAX_HAND
            })
            .on_self(Boot, |c| {
                c.make_random(機械, 3);
                let trash = c.mine().trash;
                for card in c.random(&trash, 3) {
                    c.delete(card)?;
                }
                Ok(())
            }),
        // 索冥
        card("2-3-016").on_self(Drive, |c| {
            let beasts = c.allies(|g, u| g.is(u, 神獣));
            let max = beasts
                .iter()
                .map(|&u| c.card(u).bp)
                .fold(f32::MIN, f32::max);
            let highest = c.only(&beasts, |g, u| g.card(u).bp == max);
            if let Some(target) = c.random_one(&highest) {
                c.give(target, 秩序の盾)?;
                c.give(c.me, 加護)?;
            }
            Ok(())
        }),
        // グランドワーム
        card("2-3-017").on_self(Drive, |c| {
            let deck = c.mine().deck;
            let targets = c.only(&deck, |g, u| {
                let i = g.info(u);
                i.kind == Kind::Unit && i.is(昆虫) && i.cost <= 1
            });
            if c.mine().field.len() < MAX_FIELD {
                if let Some(unit) = c.random_one(&targets) {
                    c.summon(unit)?;
                }
            }
            Ok(())
        }),
        // 楽園のイシュタル
        card("2-3-018")
            .usable(|g, _| g.units().len() >= 2)
            .on_self(Boot, |c| {
                if c.units().len() < 2 || !c.can_pick(Anyone) {
                    return Ok(());
                }
                let first = c.pick(Anyone)?;
                if c.can_pick_if(Anyone, |_, u| u != first) {
                    let second = c.pick_if(Anyone, |_, u| u != first)?;
                    let gap = c.bp(second) - c.bp(first);
                    c.base_bp(first, gap)?;
                    c.base_bp(second, -gap)?;
                }
                Ok(())
            }),
        // 牙将クロコダイル
        card("2-3-019")
            .on_self(Drive, |c| {
                let theirs = c.theirs().field;
                for unit in c.mine().field {
                    c.base_bp(unit, c.card(unit).bp)?;
                }
                for unit in theirs {
                    c.base_bp(unit, -c.card(unit).bp / 2.0)?;
                }
                c.give(c.me, 不屈)?;
                c.give(c.me, 貫通)
            })
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| {
                        c.dynamic_cost(u, Formula::Hand, from);
                        Ok(())
                    },
                )
            }),
        // 獣王女アタランテ
        card("2-3-020")
            .on_self(Drive, weaken_one)
            .on(Drive, |c| match c.my_target() {
                Some(target) if target != c.me && c.is(target, 獣) => weaken_one(c),
                _ => Ok(()),
            })
            .on(TurnEnd, |c| {
                if c.by_me() {
                    let deck = c.mine().deck;
                    let targets = c.only(&deck, |g, u| {
                        let i = g.info(u);
                        i.kind == Kind::Unit && i.is(獣) && i.cost <= 3
                    });
                    if let Some(unit) = c.random_one(&targets) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 獣) && c.count(c.own(), 獣) >= 4,
                    |c, u, from| c.grant(u, kw(秩序の盾).from(from)),
                )
            }),
        // 乱撃のテトラ
        card("2-3-021")
            .on_self(Drive, |c| {
                for _ in 0..c.mine().purple {
                    let field = c.theirs().field;
                    if let Some(target) = c.random_one(&field) {
                        c.damage(target, 1000.0)?;
                    }
                }
                Ok(())
            })
            .on(Intercept, |c| {
                if c.by_me() {
                    let trigger = c.theirs().trigger;
                    if let Some(card) = c.random_one(&trigger).filter(|_| c.s.value >= 2.0) {
                        c.destroy(card)?;
                    }
                }
                Ok(())
            }),
        // 破戒僧・壱
        card("2-3-022")
            .on_self(Drive, |c| {
                c.purple(c.own(), 1);
                c.give(c.me, 加護)
            })
            .on(TurnStart, |c| {
                if c.my_turn() {
                    c.purple(c.own(), 1);
                }
                Ok(())
            })
            .on_self(Battle, |c| match (c.source(), c.target()) {
                (Some(a), Some(b)) if c.bp(a) == c.bp(b) => c.delete(if a == c.me { b } else { a }),
                _ => Ok(()),
            }),
        // アトロポス
        card("2-3-024")
            .usable(|g, me| {
                let hand = &g.player(g.owner(me)).hand;
                hand.iter().any(|&u| g.info(u).kind == Kind::Intercept)
            })
            .on_self(Boot, |c| {
                let cards = c.my_hand(|i| i.kind == Kind::Intercept);
                let card = c.select(&cards)?;
                c.raise(card, 1);
                Ok(())
            })
            .on_self(Drive, |c| {
                c.fetch(|i| i.kind == Kind::Intercept)?;
                Ok(())
            })
            .on(Intercept, |c| {
                let mine = c.target_card().is_some_and(|u| c.is_mine(u));
                if mine && c.s.value >= 2.0 && c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.damage(target, 2000.0)?;
                }
                Ok(())
            }),
        // ラートリー
        card("2-3-025")
            .on_self(Drive, |c| {
                let purple = c.mine().purple;
                if c.choose(c.own(), true, purple >= 2)? == 1 {
                    c.purple(c.own(), 1);
                } else {
                    for unit in c.theirs().field {
                        c.damage(unit, purple as f32 * 1000.0)?;
                    }
                    c.purple(c.own(), -2);
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                if c.by_me() {
                    c.make("PR-027");
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 魔導士),
                    |c, u, from| c.field_bp(u, c.info(u).cost as f32 * 1000.0, from),
                )
            }),
        // 災禍の悪女・妲己
        card("2-3-026")
            .usable(|g, me| g.selectable(g.owner(me), Owns, |_, _| true))
            .on_self(Boot, |c| {
                let target = c.pick(Owns)?;
                c.destroy(target)?;
                c.purple(c.own(), 2);
                Ok(())
            })
            .on_self(Break, |c| {
                if c.mine().purple_seen {
                    let purple = c.mine().purple;
                    for unit in c.theirs().field {
                        c.damage(unit, purple as f32 * 1000.0)?;
                    }
                }
                Ok(())
            })
            .on_self(Drive, |c| {
                if c.mine().purple < 4 {
                    return Ok(());
                }
                let field = c.theirs().field;
                if c.choose(c.own(), !field.is_empty(), true)? == 1 {
                    for unit in c.random(&field, 2) {
                        let own = c.own();
                        c.g.make_copy(own, unit, Zone::Hand);
                        c.delete(unit)?;
                    }
                } else {
                    for unit in c.mine().field {
                        c.base_bp(unit, 5000.0)?;
                        c.give(unit, 不屈)?;
                    }
                }
                c.purple(c.own(), -4);
                Ok(())
            }),
        // ノンストップジャーニー
        card("2-3-027").react(
            Drive,
            |c| c.by_me(),
            |c| {
                c.fetch(|i| i.body() && i.cost <= 1)?;
                Ok(())
            },
        ),
        // ワンダーケーキ
        card("2-3-029").react(
            PlayerAttack,
            |c| c.my_source().is_some(),
            |c| {
                let value = if c.lv(c.me) >= 3 { 2 } else { 1 };
                match c.source() {
                    Some(unit) => c.clock(unit, value),
                    None => Ok(()),
                }
            },
        ),
        // トライフォース
        card("2-3-032")
            .react(
                TurnEnd,
                |c| {
                    c.by_me()
                        && ["織女星ベガ", "牽牛星アルタイル", "天川星デネブ"]
                            .iter()
                            .all(|t| c.has_unit(t))
                },
                |c| {
                    let field = c.theirs().field;
                    if let Some(unit) = c.random_one(&field) {
                        c.delete(unit)?;
                    }
                    for unit in c.allies(|g, u| is_star(g.info(u))) {
                        c.give(unit, 加護)?;
                    }
                    Ok(())
                },
            )
            .react(
                Drive,
                |c| {
                    c.by_me()
                        && c.target().is_some_and(|u| is_star(c.info(u)))
                        && c.mine().hand.iter().any(|&u| is_star(c.info(u)))
                },
                |c| {
                    for card in c.mine().hand {
                        if is_star(c.info(card)) {
                            c.cost(card, -1);
                        }
                    }
                    Ok(())
                },
            ),
        // 大翼の暴風
        card("2-3-034").react(
            Drive,
            |c| {
                c.by_me()
                    && c.target().is_some_and(|u| c.info(u).cost >= 6)
                    && !c.theirs().trigger.is_empty()
            },
            |c| {
                let trigger = c.theirs().trigger;
                for card in c.random(&trigger, 2) {
                    c.relocate(card, Zone::Deck)?;
                }
                Ok(())
            },
        ),
        // 龍玉
        card("2-3-035").react(
            Drive,
            |c| c.by_me() && c.target().is_some_and(|u| c.is(u, ドラゴン)),
            |c| match c.target() {
                Some(target) => c.clock(target, if c.lv(c.me) >= 3 { 2 } else { 1 }),
                None => Ok(()),
            },
        ),
        // エンジェルシンフォニー
        card("2-3-039").react(
            TurnStart,
            |c| !c.my_turn() && c.count(c.own(), 天使) > 0,
            |c| {
                let value = if c.lv(c.me) > 1 { 10000.0 } else { 5000.0 };
                for unit in c.mine().field {
                    if c.is(unit, 天使) {
                        c.turn_bp(unit, value)?;
                        c.grant(unit, kw(破壊効果耐性).turn_end())?;
                    }
                }
                Ok(())
            },
        ),
        // ギガントマキア
        card("2-3-040").react(
            TurnEnd,
            |c| c.my_turn() && c.count(c.own(), 巨人) > 0,
            |c| {
                let giants = c.allies(|g, u| g.is(u, 巨人));
                if let Some(target) = c.random_one(&giants) {
                    if let Some(copy) = c.copy(target)? {
                        c.base_bp(copy, 1000.0)?;
                    }
                }
                Ok(())
            },
        ),
        // シャドーウィドウ
        card("2-3-049").react(
            Drive,
            |c| c.can_pick(Opponents) && c.mine().purple >= 3 && c.by_me(),
            |c| {
                let target = c.pick(Opponents)?;
                match c.lv(c.me) {
                    1 => c.give(target, 呪縛),
                    2 => {
                        c.give(target, 呪縛)?;
                        c.activate(target, false);
                        Ok(())
                    }
                    _ => c.delete(target),
                }
            },
        ),
        // 魔導結界
        card("2-3-050").react(
            TurnStart,
            |c| !c.my_turn() && c.can_pick_if(OwnsAny, |g, u| g.is(u, 魔導士)),
            |c| {
                let full = c.lv(c.me) == 3;
                for unit in c.allies(|g, u| g.is(u, 魔導士)) {
                    c.turn_bp(unit, if full { 2000.0 } else { 1000.0 })?;
                    c.grant(unit, kw(加護).turn_end())?;
                }
                if full {
                    c.salvage(|i| i.kind == Kind::Intercept)?;
                }
                Ok(())
            },
        ),
        // カブト姫
        card("2-3-101")
            .on_self(Drive, |c| {
                let space = c.mine().field.len() < MAX_FIELD;
                c.give(c.me, 攻撃禁止)?;
                if space {
                    c.copy(c.me)?;
                }
                Ok(())
            })
            .on_self(Break, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(Opponents)?;
                    c.damage(target, 1000.0)?;
                }
                Ok(())
            }),
        // 棘忍のリゼ
        card("2-3-102")
            .on_self(Drive, |c| {
                c.speed_move(c.me);
                Ok(())
            })
            .on(Joker, |c| {
                if c.target_card().is_some_and(|u| c.is_mine(u)) {
                    c.activate(c.me, true);
                    c.grant(c.me, kw(貫通).turn_end())?;
                }
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                let cards = c.my_deck(|i| i.kind == Kind::Trigger);
                if c.mine().trigger.len() < MAX_TRIGGER {
                    if let Some(card) = c.random_one(&cards) {
                        c.relocate(card, Zone::Trigger)?;
                    }
                }
                Ok(())
            }),
        // 暴魔アエーシュマ
        card("2-3-104")
            .on_self(Drive, |c| {
                if c.virus_injectable(c.own()) && c.virus_injectable(c.opp()) {
                    c.inject(c.own(), "＜ウィルス・炎＞")?;
                    c.inject(c.opp(), "＜ウィルス・炎＞")?;
                }
                Ok(())
            })
            .on(Damage, |c| {
                if !c.my_turn() && c.my_target().is_some() && c.by_effect() {
                    for unit in c.theirs().field {
                        c.damage(unit, 2000.0)?;
                    }
                }
                Ok(())
            }),
        // シャドウ・アリス
        card("2-3-105")
            .on_self(Drive, |c| {
                for unit in c.theirs().field {
                    c.give(unit, オーバーヒート)?;
                    c.damage(unit, 500.0)?;
                }
                Ok(())
            })
            .on_self(Break, |c| c.bounce(c.me, Zone::Trigger)),
        // 絶魔王アスモデウス
        card("2-3-107")
            .on_self(Drive, |c| {
                let red = c.my_trash(|i| i.color == RED).len();
                let me = c.me;
                let theirs = c.theirs().field;
                if red > 0 {
                    for unit in c.allies(|_, u| u != me).into_iter().chain(theirs) {
                        c.marked_damage(unit, red as f32 * 500.0, REBELLION)?;
                    }
                }
                Ok(())
            })
            .on(Break, |c| {
                let mine = c.source_card() == Some(c.me);
                if mine
                    && c.has(c.me, 行動制限)
                    && c.my_target().is_some_and(|u| c.marked(u, REBELLION))
                {
                    c.speed_move(c.me);
                }
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                if c.my_trash(|i| i.color == RED).len() >= 10 {
                    c.activate(c.me, true);
                    let trash = c.mine().trash;
                    for card in c.random(&trash, 10) {
                        c.delete(card)?;
                    }
                }
                Ok(())
            }),
        // 電竜戦士ライリー
        card("2-3-109")
            .on_self(Drive, |c| c.give(c.me, 加護))
            .usable(|g, me| !g.player(g.owner(me)).hand.is_empty())
            .on_self(Boot, |c| {
                let hand = c.mine().hand;
                if !hand.is_empty() {
                    let card = c.select(&hand)?;
                    c.delete(card)?;
                    c.fetch(|i| i.kind == Kind::Trigger)?;
                }
                Ok(())
            }),
        // 海将エリス
        card("2-3-110")
            .on_self(Drive, |c| {
                let deleted = c.mine().delete;
                let both: Vec<u8> = c.mine().trash.into_iter().chain(deleted).collect();
                let triggers = c.only(&both, |g, u| g.info(u).kind == Kind::Trigger);
                for card in c.random(&triggers, 2) {
                    c.relocate(card, Zone::Hand)?;
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.bounce(target, Zone::Deck)?;
                }
                Ok(())
            }),
        // ハニエル
        card("2-3-112")
            .on_self(Drive, |c| {
                c.fetch(|i| i.kind == Kind::Advanced)?;
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, _| c.count(c.own(), 天使) >= 2,
                    |c, u, from| c.grant(u, kw(加護).from(from)),
                )
            }),
        // リトル・アリス
        card("2-3-113")
            .on_self(Drive, |c| {
                if !c.can_pick(OpponentsAny) {
                    return Ok(());
                }
                let selected = c.pick(OpponentsAny)?;
                let name = c.info(selected).name;
                c.delete(selected)?;
                let same = |g: &crate::game::Game, u| g.info(u).name == name;
                let hand = c.theirs().hand;
                for card in c.only(&hand, same) {
                    c.delete(card)?;
                }
                let trash = c.theirs().trash;
                for card in c.only(&trash, same) {
                    c.delete(card)?;
                }
                let deck = c.theirs().deck;
                for card in c.only(&deck, same) {
                    c.delete(card)?;
                }
                Ok(())
            })
            .on_self(Block, |c| {
                c.turn_bp(c.me, c.bp(c.me))?;
                Ok(())
            }),
        // 黒乙女ブリュンヒルデ
        card("2-3-114")
            .on_self(Drive, |c| {
                let life = c.mine().life;
                if c.can_pick_if(OpponentsAny, |g, u| !g.active(u)) {
                    let target = c.pick_if(OpponentsAny, |g, u| !g.active(u))?;
                    if life <= 8 {
                        c.copy(target)?;
                    }
                    if life <= 6 {
                        c.g.make_copy(c.own(), target, Zone::Hand);
                    }
                    if life <= 4 {
                        c.delete(target)?;
                    }
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| c.dynamic_bp(u, Formula::LostLifeX1000, from),
                )
            }),
        // デスゴリデス
        card("2-3-115")
            .on(Drive, |c| {
                if !c.by_me() && c.lv(c.me) < 3 {
                    c.clock(c.me, 1)?;
                }
                Ok(())
            })
            .on_self(ClockUp, |c| {
                let limit = c.bp(c.me);
                if c.can_pick_if(OpponentsAny, |g, u| g.bp(u) <= limit) {
                    let target = c.pick_if(OpponentsAny, |g, u| g.bp(u) <= limit)?;
                    c.destroy(target)?;
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                if c.room() > 0 {
                    c.call("1-3-227")
                } else {
                    Ok(())
                }
            }),
        // 空腹のハーピー
        card("2-3-117").on_self(Drive, |c| {
            if c.room() == 0 {
                return Ok(());
            }
            let deck = c.mine().deck;
            let cards = c.random(&deck, 5);
            let units = c.only(&cards, |g, u| {
                let i = g.info(u);
                i.unit() && i.cost <= 3 && (i.is(獣) || i.is(不死))
            });
            let mut selected = None;
            if !units.is_empty() {
                let unit = c.select(&units)?;
                c.summon(unit)?;
                selected = Some(unit);
            }
            for card in cards {
                if Some(card) != selected {
                    c.destroy(card)?;
                }
            }
            Ok(())
        }),
        // 神令のマスティマ
        card("2-3-118")
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| {
                        c.dynamic_cost(u, Formula::Silenced, from);
                        Ok(())
                    },
                )
            })
            .on_self(Drive, |c| {
                let theirs = c.enemies(|g, u| g.has(u, 沈黙));
                for unit in c.allies(|g, u| g.has(u, 沈黙)).into_iter().chain(theirs) {
                    c.destroy(unit)?;
                }
                Ok(())
            }),
        // 海竜シーサーペント
        card("2-3-119")
            .on_self(Drive, |c| {
                if c.room() > 0 {
                    let unit = c.g.create(c.own(), "1-2-038");
                    c.raise(unit, 1);
                    c.summon(unit)?;
                }
                if c.room() > 0 {
                    c.call("1-2-038")?;
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.room() > 0 {
                    c.call("1-2-038")
                } else {
                    Ok(())
                }
            }),
        // 火遠理
        card("2-3-120")
            .on(TurnStart, |c| {
                if c.my_turn() && c.lv(c.me) < 3 {
                    c.clock(c.me, 1)?;
                }
                Ok(())
            })
            .on_self(Drive, |c| {
                if c.can_pick(All) {
                    let change = if c.choose(c.own(), true, true)? == 1 {
                        1
                    } else {
                        -1
                    };
                    let target = c.pick(All)?;
                    c.clock(target, change)?;
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Opponents,
                    |c, _| c.lv(c.me) >= 3,
                    |c, u, from| c.field_bp(u, -1000.0, from),
                )
            }),
        // 暗黒神姫ニュクス
        card("2-3-121")
            .on_self(Drive, |c| {
                let units = c.my_trash(Info::unit);
                for card in c.random(&units, 3) {
                    c.relocate(card, Zone::Hand)?;
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                let units = c.my_hand(Info::unit);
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
            })
            .on_self(Break, |c| {
                c.bounce(c.me, Zone::Hand)?;
                let discount = Delta::new(Mod::Cost, -2.0).permanent();
                c.g.state.push_delta(c.me, discount);
                Ok(())
            }),
        // 愛天使アメリア
        card("2-3-124")
            .usable(|g, me| g.selectable(g.owner(me), OwnsAny, |g, u| g.is(u, 天使)))
            .on_self(Boot, |c| {
                let target = c.pick_if(OwnsAny, |g, u| g.is(u, 天使))?;
                c.give(target, 強制防御)?;
                c.base_bp(target, 2000.0)?;
                Ok(())
            })
            .on_self(Break, |c| {
                c.fetch(|i| i.is(天使))?;
                Ok(())
            }),
        // 美将ルキフグス
        card("2-3-125")
            .on_self(Drive, |c| {
                c.give(c.me, 秩序の盾)?;
                for card in c.mine().trigger {
                    c.raise(card, 1);
                }
                Ok(())
            })
            .on(Intercept, |c| {
                if c.by_me() && c.s.value >= 2.0 && c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.base_bp(target, -1000.0)?;
                }
                Ok(())
            })
            .on(Trigger, |c| {
                if c.by_me() && c.s.value >= 2.0 {
                    for unit in c.mine().field {
                        c.base_bp(unit, 1000.0)?;
                    }
                }
                Ok(())
            }),
        // シグルドリーヴァ
        card("2-3-127")
            .on_self(Drive, |c| {
                for unit in c.theirs().field {
                    c.base_bp(unit, -1000.0)?;
                }
                c.give(c.me, 秩序の盾)
            })
            .on(TurnEnd, |c| {
                if c.by_me() {
                    for unit in c.mine().field {
                        c.base_bp(unit, 1000.0)?;
                    }
                    c.cp(c.own(), 1);
                }
                Ok(())
            }),
        // 戦女神ジャンヌダルク
        card("2-3-128")
            .on_self(Drive, |c| {
                let grow = (MAX_LIFE - c.mine().life) as f32 * 1000.0;
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(Opponents)?;
                    c.base_bp(target, -c.card(c.me).bp - grow)?;
                }
                c.base_bp(c.me, grow)?;
                c.give(c.me, 不屈)
            })
            .on_self(Overclock, |c| {
                for unit in c.theirs().field {
                    c.base_bp(unit, -3000.0)?;
                    c.give(unit, 攻撃禁止)?;
                }
                Ok(())
            }),
        // 呪法のファラオ
        card("2-3-130")
            .on_self(Drive, |c| {
                c.g.death_counter(c.me, 3);
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::OpponentsTrigger,
                    |c, u| !c.my_turn() && c.info(u).kind == Kind::Intercept,
                    |c, u, from| {
                        c.g.ban(u, Delta::new(Mod::Banned, 0.0).from(from));
                        Ok(())
                    },
                )
            }),
        // 魔法天使レリエル
        card("2-3-133")
            .on_self(Drive, |c| c.give(c.me, 秩序の盾))
            .on(Intercept, |c| {
                if !c.target_card().is_some_and(|u| c.is_mine(u)) {
                    return Ok(());
                }
                if c.s.value == 2.0 {
                    c.base_bp(c.me, 1000.0)?;
                } else if c.s.value == 3.0
                    && c.can_pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2)
                {
                    let target = c.pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2)?;
                    c.delete(target)?;
                }
                Ok(())
            }),
        // 闇に巣食いし絶望
        card("2-3-134")
            .on_self(Drive, |c| {
                let purple = c.mine().purple;
                let theirs = *c.theirs();
                let targets: Cards = theirs
                    .field
                    .into_iter()
                    .chain(theirs.hand)
                    .chain(theirs.trigger)
                    .collect();
                if !targets.is_empty() && purple > 0 {
                    for card in c.random(&targets, purple as usize) {
                        c.delete(card)?;
                    }
                    c.purple(c.own(), -purple);
                }
                Ok(())
            })
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, _| c.mine().purple <= 3,
                    |c, u, from| {
                        c.field_cost(u, -1, from);
                        Ok(())
                    },
                )
            })
            .on(ModifyPurple, |c| {
                if c.on_me() && c.s.value > 0.0 {
                    for unit in c.others() {
                        c.damage(unit, 1000.0)?;
                    }
                }
                Ok(())
            }),
        // シュネーヴィッツェン
        card("2-3-135")
            .on(TurnEnd, |c| {
                if c.my_turn() && c.mine().purple == 0 {
                    c.purple(c.own(), 1);
                }
                Ok(())
            })
            .on_self(Drive, |c| {
                let purple = c.mine().purple;
                if purple == 0 {
                    return Ok(());
                }
                let targets = c.enemies(|g, u| g.info(u).cost <= purple);
                if c.choose(c.own(), true, !targets.is_empty())? == 2 {
                    for unit in targets {
                        c.destroy(unit)?;
                    }
                    c.purple(c.own(), -purple);
                }
                Ok(())
            }),
        // 奈落大帝タルタロス
        card("2-3-136")
            .on_self(Drive, |c| {
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.can_pick(Opponents) && c.mine().gauge >= 20.0 {
                    let own = c.own();
                    c.g.modify_gauge(own, -20.0);
                    let target = c.pick(Opponents)?;
                    c.relocate(target, Zone::Hand)?;
                }
                Ok(())
            })
            .on(TurnStart, |c| {
                if c.mine().purple >= 3 && !c.my_turn() {
                    c.activate(c.me, true);
                }
                Ok(())
            })
            .on_self(Break, |c| {
                if c.room() > 0 {
                    let own = c.own();
                    let unit = c.g.create(own, "2-3-136");
                    c.summon(unit)?;
                    c.activate(unit, false);
                }
                Ok(())
            }),
        // 戦場の業火
        card("2-3-139").react(
            Break,
            |c| {
                c.target_card()
                    .is_some_and(|u| c.is_mine(u) && c.state.on_field(u))
            },
            |c| {
                if c.lv(c.me) < 3 {
                    c.life(c.own(), -1);
                }
                c.life(c.opp(), -1);
                Ok(())
            },
        ),
        // ドラゴンスレイヤー
        card("2-3-143").react(
            Drive,
            |c| c.their_target().is_some(),
            |c| {
                if let Some(target) = c.target() {
                    if c.is(target, ドラゴン) {
                        c.destroy(target)?;
                    } else {
                        c.base_bp(target, -2000.0)?;
                    }
                }
                Ok(())
            },
        ),
        // 幻影サーカス団
        card("2-3-145").react(
            PlayerAttack,
            |c| c.s.target == Ref::Player(c.opp()) && c.count(c.own(), 道化師) > 0,
            |c| {
                let target = c.pick_if(OwnsAny, |g, u| g.is(u, 道化師))?;
                c.copy(target)?;
                Ok(())
            },
        ),
        // インキュベーション
        card("2-3-155").react(
            Drive,
            |c| {
                let Some(target) = c
                    .my_target()
                    .filter(|&u| c.is(u, 昆虫) && c.state.on_field(u))
                else {
                    return false;
                };
                c.room() > 0 && !larvae(c, c.info(target).cost).is_empty()
            },
            |c| {
                if let Some(target) = c.target() {
                    c.destroy(target)?;
                    let grown = larvae(c, c.info(target).cost + 1);
                    if let Some(unit) = c.random_one(&grown) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            },
        ),
        // 蘇活の詠唱
        card("2-3-159").react(
            Drive,
            |c| {
                let intercept = |u: &&u8| c.info(**u).kind == Kind::Intercept;
                c.my_target().is_some() && c.mine().trash.iter().filter(intercept).count() >= 5
            },
            |c| {
                for card in c.mine().trash {
                    c.relocate(card, Zone::Deck)?;
                }
                if let Some(card) = c.fetch_card(|i| i.kind == Kind::Intercept)? {
                    c.raise(card, 2);
                }
                Ok(())
            },
        ),
        // ブラック朱雀
        card("2-3-202")
            .on_self(Drive, |c| {
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.can_pick(OpponentsAny) {
                    let beasts = c.count(c.own(), 四聖獣);
                    let target = c.pick(OpponentsAny)?;
                    c.damage(target, beasts as f32 * 2000.0)?;
                }
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.give(target, 狂戦士)?;
                }
                Ok(())
            })
            .usable(beast_in_deck)
            .on_self(Boot, bury_beast),
        // 封血のメデューサ
        card("2-3-203")
            .on_self(Drive, |c| {
                let damage = c.count(c.own(), 天使) as f32 * 1500.0;
                if damage > 0.0 && c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.marked_damage(target, damage, FALLEN)?;
                }
                Ok(())
            })
            .on(Break, |c| {
                let fallen = c.their_target().is_some_and(|u| c.marked(u, FALLEN));
                let mine = c.source_card() == Some(c.me);
                if mine && fallen && c.can_pick_if(Anyone, |g, u| g.is(u, 天使)) {
                    let target = c.pick_if(Anyone, |g, u| g.is(u, 天使))?;
                    c.speed_move(target);
                }
                Ok(())
            }),
        // 英霊ペンテシレイア
        card("2-3-204")
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| {
                        c.dynamic_cost(u, Formula::Triggers, from);
                        Ok(())
                    },
                )
            })
            .on_self(Drive, |c| {
                destroy_all_triggers(c)?;
                c.give(c.me, 消滅効果耐性)
            })
            .on(TurnStart, |c| {
                if c.by_me() {
                    destroy_all_triggers(c)?;
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                if !c.by_me() && c.theirs().trigger.is_empty() && c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.destroy(target)?;
                }
                Ok(())
            }),
        // 桐生 一馬
        card("2-3-205")
            .on_self(Drive, |c| {
                for unit in c.enemies(|g, u| g.info(u).cost >= 3) {
                    c.give(unit, 狂戦士)?;
                }
                c.give(c.me, 強制防御)?;
                c.give(c.me, 無我の境地)
            })
            .on_self(Battle, |c| {
                c.turn_bp(c.me, 5000.0)?;
                c.grant(c.me, kw(オーバーヒート).turn_end())?;
                Err(Stop::Parried)
            })
            .on_self(Win, |c| {
                if c.lv(c.me) == 3 {
                    c.clock(c.me, -2)?;
                    c.life(c.opp(), -1);
                }
                Ok(())
            }),
        // 爆裂女神カーリー
        card("2-3-206")
            .usable(|g, me| {
                let own = g.owner(me);
                g.player(own).cp >= 1
                    && g.selectable(own, OpponentsAny, |g, u| g.card(u).bp > g.bp(u))
            })
            .on_self(Boot, |c| {
                let weak = |g: &Game, u| g.card(u).bp > g.bp(u);
                if c.mine().cp >= 1 && !c.enemies(weak).is_empty() {
                    let target = c.pick_if(OpponentsAny, weak)?;
                    c.cp(c.own(), -1);
                    c.destroy(target)?;
                }
                Ok(())
            })
            .on_self(Drive, |c| {
                if c.can_pick_if(OwnsAny, |g, u| g.info(u).color == RED) {
                    let target = c.pick_if(OwnsAny, |g, u| g.info(u).color == RED)?;
                    c.clock(target, 2)?;
                }
                Ok(())
            }),
        // ブラック白虎
        card("2-3-207")
            .on_self(Drive, |c| {
                c.fetch(|i| i.is(四聖獣))?;
                Ok(())
            })
            .on_self(Break, |c| {
                c.fetch(|i| i.kind == Kind::Trigger)?;
                Ok(())
            })
            .usable(beast_in_deck)
            .on_self(Boot, bury_beast),
        // テレプシコーラ
        card("2-3-210")
            .on_self(Drive, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    if c.active(target) {
                        c.activate(target, false);
                        c.damage(target, 1000.0)?;
                    } else {
                        c.damage(target, 5000.0)?;
                    }
                }
                c.give(c.me, 神託)
            })
            .on(TurnEnd, |c| {
                let ready = !c.by_me() && c.has(c.me, 神託);
                if ready && c.can_pick_if(OpponentsAny, |g, u| !g.active(u)) {
                    let target = c.pick_if(OpponentsAny, |g, u| !g.active(u))?;
                    c.delete(target)?;
                    c.strip(c.me, 神託);
                }
                Ok(())
            }),
        // 英霊パンドラ
        card("2-3-211")
            .on_self(Drive, |c| {
                c.speed_move(c.me);
                c.give(c.me, 破壊効果耐性)
            })
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| {
                        c.dynamic_cost(u, Formula::Resting, from);
                        Ok(())
                    },
                )
            })
            .on_self(Attack, |c| {
                for unit in c.enemies(|g, u| !g.active(u)) {
                    c.delete(unit)?;
                }
                Ok(())
            })
            .on(TurnStart, |c| {
                if !c.my_turn() && c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.activate(target, false);
                    c.damage(target, 5000.0)?;
                }
                Ok(())
            }),
        // 英雄聖王アーサー
        card("2-3-212")
            .on_self(Drive, |c| {
                let me = c.me;
                let total = c
                    .allies(|_, u| u != me)
                    .iter()
                    .map(|&u| c.bp(u))
                    .sum::<f32>();
                if total > 0.0 {
                    c.base_bp(me, total)?;
                }
                c.give(me, 加護)?;
                c.give(me, 王の治癒力)
            })
            .on(TurnStart, |c| {
                if !c.my_turn() {
                    for unit in c.mine().field {
                        c.give(unit, 神託)?;
                    }
                }
                Ok(())
            })
            .on(Drive, |c| {
                if let Some(target) = c.their_target().filter(|_| c.has(c.me, 神託)) {
                    c.activate(target, false);
                    c.strip(c.me, 神託);
                }
                Ok(())
            })
            .on_self(Break, |c| {
                c.make("2-0-312");
                Ok(())
            }),
        // ブラック青龍
        card("2-3-214")
            .on_self(Drive, |c| {
                let mut top = c.mine().deck;
                top.truncate(3);
                if !top.is_empty() {
                    let selected = c.select(&top)?;
                    for card in top {
                        let to = if card == selected {
                            Zone::Hand
                        } else {
                            Zone::Trash
                        };
                        c.relocate(card, to)?;
                    }
                }
                Ok(())
            })
            .on(Drive, |c| match c.my_target() {
                Some(target) if target != c.me && c.is(target, 四聖獣) => c.clock(c.me, 1),
                _ => Ok(()),
            })
            .on_self(ClockUp, |c| {
                let field = c.theirs().field;
                if let Some(target) = c.random_one(&field) {
                    c.give(target, 沈黙)?;
                    c.g.death_counter(target, 1);
                }
                Ok(())
            })
            .usable(beast_in_deck)
            .on_self(Boot, bury_beast),
        // 蝕魔王パズズ
        card("2-3-215")
            .usable(|g, me| g.virus_injectable(1 - g.owner(me)))
            .on_self(Boot, |c| c.inject(c.opp(), "＜ウィルス・黙＞"))
            .on_self(Break, |c| {
                if !c.can_pick_if(OpponentsAny, |g, u| g.is(u, ウィルス)) {
                    return Ok(());
                }
                let first = c.pick_if(OpponentsAny, |g, u| g.is(u, ウィルス))?;
                if c.can_pick_if(OpponentsAny, |_, u| u != first) {
                    let second = c.pick_if(OpponentsAny, |_, u| u != first)?;
                    c.destroy(first)?;
                    c.destroy(second)?;
                }
                Ok(())
            }),
        // Samson
        card("2-3-216")
            .on_self(Drive, |c| {
                let strongest = c.strongest(&c.theirs().field);
                if let Some(unit) = c.random_one(&strongest) {
                    c.destroy(unit)?;
                }
                c.g.death_counter(c.me, 3);
                Ok(())
            })
            .on(TurnEnd, |c| {
                let deltas = c.state.deltas(c.me);
                let counter = deltas
                    .iter()
                    .find(|d| d.effect == Mod::Death)
                    .map(|d| d.count as i32);
                if let Some(count) = counter.filter(|_| c.my_turn()) {
                    let units =
                        c.my_trash(|i| i.kind == Kind::Unit && i.color == BLUE && i.cost <= count);
                    if let Some(unit) = c.random_one(&units) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            })
            .on_self(Break, |c| {
                let strongest = c.strongest(&c.theirs().field);
                if let Some(unit) = c.random_one(&strongest) {
                    c.g.death_counter(unit, 1);
                }
                Ok(())
            }),
        // ソニック
        card("2-3-217")
            .on_self(Drive, |c| {
                c.speed_move(c.me);
                c.grant(c.me, kw(不滅).turn_end())?;
                c.grant(c.me, kw(加護).turn_end())?;
                c.g.attack(c.me)
            })
            .on_self(Win, |c| {
                c.activate(c.me, true);
                Ok(())
            })
            .on_self(Break, |c| c.bounce(c.me, Zone::Hand)),
        // 時女神アイオーン
        card("2-3-218")
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| {
                        c.dynamic_cost(u, Formula::Round, from);
                        Ok(())
                    },
                )
            })
            .field(|c| {
                c.mount(
                    1,
                    To::Me,
                    |_, _| true,
                    |c, u, from| c.dynamic_bp(u, Formula::RoundX1000, from),
                )
            })
            .on_self(Drive, |c| {
                let limit = c.round() as f32 * 1000.0;
                let field = c.theirs().field;
                for unit in c.only(&field, |g, u| g.bp(u) <= limit) {
                    c.destroy(unit)?;
                }
                Ok(())
            }),
        // ブラック玄武
        card("2-3-219")
            .on_self(Drive, |c| {
                c.give(c.me, 固着)?;
                let own = c.own();
                if let Some(card) = c.g.draw(own) {
                    c.cost(card, -2);
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 四聖獣),
                    |c, u, from| c.grant(u, kw(秩序の盾).from(from)),
                )
            })
            .on(Win, |c| {
                let beast = c.my_target().is_some_and(|u| c.is(u, 四聖獣));
                if beast && c.mine().field.len() < MAX_FIELD {
                    let deck = c.mine().deck;
                    let targets = c.only(&deck, |g, u| {
                        let i = g.info(u);
                        i.unit() && i.is(四聖獣) && i.cost <= 4
                    });
                    if let Some(unit) = c.random_one(&targets) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            })
            .usable(beast_in_deck)
            .on_self(Boot, bury_beast),
        // エメラルドドラゴン
        card("2-3-221")
            .on_self(Drive, |c| c.give(c.me, 秩序の盾))
            .on_self(Break, |c| {
                let green = c.my_hand(|i| i.color == GREEN);
                if let Some(card) = c.random_one(&green) {
                    c.cost(card, -1);
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::OpponentsHand,
                    |c, u| c.info(u).unit() && c.info(u).cost == 1,
                    |c, u, from| {
                        c.g.ban(u, Delta::new(Mod::Banned, 0.0).from(from));
                        Ok(())
                    },
                )
            }),
        // 巖流・小次郎
        card("2-3-222")
            .on_self(Drive, |c| {
                c.speed_move(c.me);
                c.give(c.me, 貫通)
            })
            .on_self(Attack, |c| {
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.give(target, 強制防御)?;
                    c.activate(target, true);
                }
                Ok(())
            })
            .on_self(Battle, |c| {
                if c.source() == Some(c.me) {
                    if let Some(rival) = c.target() {
                        c.base_bp(rival, -c.bp(c.me))?;
                    }
                }
                Ok(())
            }),
        // 英霊ケット・シー
        card("2-3-223")
            .on_self(Drive, |c| {
                let standing = c.enemies(|g, u| g.active(u));
                let rich = c.mine().cp >= 2 && !c.theirs().field.is_empty();
                match c.choose(c.own(), !standing.is_empty(), rich)? {
                    1 => {
                        if let Some(target) = c.random_one(&standing) {
                            c.give(target, 強制防御)?;
                        }
                    }
                    2 => {
                        c.cp(c.own(), -2);
                        for _ in 0..c.count(c.own(), 獣) {
                            let field = c.theirs().field;
                            if let Some(target) = c.random_one(&field) {
                                c.base_bp(target, -3000.0)?;
                            }
                        }
                    }
                    _ => {}
                }
                Ok(())
            })
            .usable(|g, me| g.selectable(g.owner(me), OwnsAny, |g, u| g.is(u, 獣)))
            .on_self(Boot, |c| {
                let target = c.pick_if(OwnsAny, |g, u| g.is(u, 獣))?;
                c.speed_move(target);
                c.base_bp(target, -2000.0)?;
                Ok(())
            })
            .on_self(ClockUp, |c| {
                c.activate(c.me, true);
                Ok(())
            }),
        // 聖剣士パーシヴァル
        card("2-3-224").on_self(Drive, |c| {
            if c.choose(c.own(), true, c.can_pick(Opponents))? == 1 {
                let hero = |&u: &u8| {
                    let i = c.info(u);
                    i.kind == Kind::Advanced && i.color == GREEN && i.cost <= 4 && i.is(英雄)
                };
                match c.mine().deck.into_iter().find(hero) {
                    Some(unit) => c.g.drive(c.own(), unit, Some(c.me)),
                    None => Ok(()),
                }
            } else {
                let target = c.pick(Opponents)?;
                c.base_bp(target, c.count(c.own(), 英雄) as f32 * -2000.0)?;
                Ok(())
            }
        }),
        // ブラック黄龍
        card("2-3-227")
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| {
                        c.dynamic_cost(u, Formula::TrashSpecies(四聖獣), from);
                        Ok(())
                    },
                )
            })
            .on_self(Drive, |c| {
                let trash = c.mine().trash;
                let beasts = c.only(&trash, |g, u| g.info(u).unit() && g.is(u, 四聖獣));
                let blank = MAX_FIELD - c.mine().field.len();
                for unit in c.random(&beasts, blank.min(4)) {
                    c.summon(unit)?;
                }
                c.make("1-3-215");
                Ok(())
            })
            .on(TurnStart, |c| {
                let gods = [
                    "ブラック青龍",
                    "ブラック朱雀",
                    "ブラック白虎",
                    "ブラック玄武",
                ];
                if c.my_turn() && gods.iter().all(|t| c.has_unit(t)) {
                    let targets = c.enemy_cards();
                    for card in c.random(&targets, 4) {
                        c.delete(card)?;
                    }
                }
                Ok(())
            }),
        // Chariot
        card("2-3-228")
            .usable(|g, me| {
                let field = &g.player(g.owner(me)).field;
                field.iter().any(|&u| u != me && g.is(u, 不死))
            })
            .on_self(Drive, |c| {
                if c.mine().purple >= 3 {
                    c.give(c.me, 貫通)?;
                }
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(Attack, |c| {
                let units = c.enemies(|g, u| g.active(u));
                if !units.is_empty() {
                    let index = (c.chance() * units.len() as f64) as usize;
                    c.damage(units[index], 8000.0)?;
                }
                Ok(())
            })
            .on_self(Boot, |c| {
                let me = c.me;
                for unit in c.allies(|g, u| u != me && g.is(u, 不死)) {
                    c.destroy(unit)?;
                }
                c.base_bp(me, -2000.0)?;
                c.activate(me, true);
                Ok(())
            }),
        // 英霊モーガン
        card("2-3-229")
            .on_self(Drive, |c| {
                let field = c.theirs().field;
                if c.mine().purple >= 2 && (1..=4).contains(&field.len()) {
                    if let Some(unit) = c.random_one(&field) {
                        c.bounce(unit, Zone::Deck)?;
                    }
                    let opp = c.opp();
                    let frog = c.g.create(opp, "カエル");
                    c.summon(frog)?;
                    c.purple(c.own(), -2);
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::OwnsHand,
                    |c, u| c.theirs().field.len() >= 4 && c.info(u).body() && c.is(u, 魔導士),
                    |c, u, from| {
                        c.field_cost(u, -1, from);
                        Ok(())
                    },
                )
            }),
        // 魔界総統ガープ
        card("2-3-230")
            .on_self(Drive, |c| {
                let trash = c.mine().trash;
                let targets = c.only(&trash, |g, u| g.info(u).kind == Kind::Intercept);
                if !targets.is_empty() && c.mine().trigger.len() < MAX_TRIGGER {
                    let card = c.select(&targets)?;
                    c.relocate(card, Zone::Trigger)?;
                    c.raise(card, 2);
                }
                Ok(())
            })
            .on(Intercept, |c| {
                let mine = c.target_card().is_some_and(|u| c.is_mine(u));
                if mine && c.s.value >= 3.0 && c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.destroy(target)?;
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                if c.chance() < 0.3 {
                    c.draw_for(c.turn_player(), 3);
                    c.life(c.turn_player(), -1);
                }
                Ok(())
            }),
        // トリニティ・アステリズム
        card("2-3-233").react(
            TurnStart,
            |c| {
                let stars = ["織女星ベガ", "牽牛星アルタイル", "天川星デネブ"];
                c.by_me() && c.mine().field.len() == 3 && stars.iter().all(|t| c.has_unit(t))
            },
            |c| {
                let Player {
                    field,
                    trigger,
                    hand,
                    ..
                } = *c.theirs();
                let cards: Cards = field.into_iter().chain(trigger).chain(hand).collect();
                for card in c.random(&cards, 3) {
                    c.delete(card)?;
                }
                c.life(c.opp(), -3);
                Ok(())
            },
        ),
        // 私を怒らせるな
        card("2-3-240").react(
            Drive,
            |c| c.my_target().is_some() && c.mine().purple >= 3,
            |c| {
                let units = c.mine().field;
                if units.is_empty() {
                    return Ok(());
                }
                for unit in units {
                    c.bounce(unit, Zone::Hand)?;
                }
                let enemies = c.theirs().field;
                for unit in c.random(&enemies, units.len()) {
                    c.bounce(unit, Zone::Hand)?;
                }
                c.purple(c.own(), -3);
                Ok(())
            },
        ),
    ]
}
