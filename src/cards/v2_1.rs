use super::prelude::*;

fn nephthys(c: &mut Ctx) -> Flow {
    c.fetch(|i| i.kind == Kind::Advanced)?;
    c.purple(c.own(), 1);
    Ok(())
}

pub fn cards() -> Vec<Def> {
    vec![
        // 太陽神ラー
        card("2-1-005").on_self(Drive, |c| {
            if c.can_pick(Opponents) {
                let target = c.pick(Opponents)?;
                let units = c.player(c.owner(target)).field.len();
                c.damage(target, units as f32 * 2000.0)?;
            }
            Ok(())
        }),
        // テンプルアーチャー
        card("2-1-008").on_self(Drive, |c| {
            let me = c.me;
            if c.can_pick_if(OwnsAny, |g, u| g.is(u, 戦士) && u != me) {
                let target = c.pick_if(OwnsAny, |g, u| g.is(u, 戦士) && u != me)?;
                c.activate(target, true);
            }
            Ok(())
        }),
        // レモンガール
        card("2-1-009")
            .field(|c| {
                c.mount(
                    0,
                    To::OwnsHand,
                    |c, u| {
                        let info = c.info(u);
                        info.color == YELLOW
                            && info.body()
                            && c.my_turn()
                            && !c.did(true, |i| i.body())
                    },
                    |c, u, from| {
                        c.field_cost(u, -1, from);
                        Ok(())
                    },
                )
            })
            .on_self(Drive, |c| {
                if c.can_pick(OpponentsAny) {
                    let count = if c.lv(c.me) >= 2 { 2 } else { 1 };
                    for target in c.pick_n(OpponentsAny, count)? {
                        c.activate(target, false);
                    }
                }
                Ok(())
            }),
        // 天上剣士イズナ
        card("2-1-010")
            .on_self(Drive, |c| {
                let trigger = c.theirs().trigger;
                if !trigger.is_empty() {
                    let card = c.select(&trigger)?;
                    c.relocate(card, Zone::Deck)?;
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 天使),
                    |c, u, from| c.grant(u, kw(破壊効果耐性).from(from)),
                )?;
                c.mount(
                    1,
                    To::Owns,
                    |c, u| c.is(u, 天使),
                    |c, u, from| c.grant(u, pass(3).from(from)),
                )
            })
            .on_self(PlayerAttack, |c| {
                if c.s.target == Ref::Player(c.opp()) {
                    c.life(c.own(), 1);
                }
                Ok(())
            }),
        // ドリルマナティ
        card("2-1-017").on_self(Drive, |c| {
            let each = if c.lv(c.me) >= 2 { 2000.0 } else { 1000.0 };
            let units = c.theirs().field.len();
            c.base_bp(c.me, units as f32 * each)?;
            Ok(())
        }),
        // 万物神アトゥム
        card("2-1-020")
            .on_self(Drive, |c| {
                c.give(c.me, 貫通)?;
                let field = c.theirs().field;
                for unit in c.random(&field, 2) {
                    c.grant(unit, kw(攻撃禁止).turn_end().owners_turn())?;
                    c.cp(c.own(), c.info(unit).cost.min(7));
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |_, _| true,
                    |c, u, from| c.dynamic_bp(u, Formula::FieldX500, from),
                )
            }),
        // 豊麗神イシス
        card("2-1-026")
            .on_self(Drive, |c| {
                let cheap = c.can_pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2);
                if c.mine().purple >= 3 && c.mine().field.len() < MAX_FIELD && cheap {
                    let target = c.pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2)?;
                    c.copy(target)?;
                    c.delete(target)?;
                }
                Ok(())
            })
            .on(Intercept, |c| {
                let hand = c.mine().hand;
                if c.by_me() && !hand.is_empty() {
                    let card = c.select(&hand)?;
                    c.destroy(card)?;
                    c.draw(1);
                    c.grant(c.me, kw(沈黙).turn_end())?;
                }
                Ok(())
            }),
        // ダウジング
        card("2-1-027").react(
            Drive,
            |c| c.by_me() && !c.mine().hand.is_empty(),
            |c| {
                let hand = c.mine().hand;
                if let Some(card) = c.random_one(&hand) {
                    c.destroy(card)?;
                }
                c.draw(2);
                Ok(())
            },
        ),
        // 最後の一葉
        card("2-1-051").react(
            Drive,
            |c| matches!(c.s.target, Ref::Card(u) if c.is_mine(u)),
            |c| {
                let count = if c.mine().deck.len() >= 2 { 1 } else { 2 };
                c.draw(count);
                Ok(())
            },
        ),
        // 人参畑のミミ
        card("2-1-107")
            .on_self(Drive, |c| {
                if c.choose(c.opp(), true, true)? == 1 {
                    let field = c.mine().field;
                    if let Some(target) = c.random_one(&field) {
                        c.give(target, 加護)?;
                        c.give(target, 破壊効果耐性)?;
                    }
                } else {
                    for _ in 0..2 {
                        c.fetch(|i| i.kind == Kind::Trigger)?;
                    }
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 天使),
                    |c, u, from| c.field_bp(u, 1000.0, from),
                )
            }),
        // フジツボの父
        card("2-1-111").on_self(Drive, |c| {
            let trash = c.mine().trash;
            let machines = c.only(&trash, |g, u| g.is(u, 機械));
            if c.choose(c.own(), !machines.is_empty(), true)? == 1 {
                for card in c.random(&machines, 2) {
                    c.relocate(card, Zone::Hand)?;
                }
            } else {
                let deck = c.mine().deck;
                for card in c.random(&deck, 3) {
                    c.destroy(card)?;
                }
                c.fetch(|i| i.kind == Kind::Intercept)?;
            }
            Ok(())
        }),
        // 魔導教師レイナ
        card("2-1-112").on_self(Drive, |c| {
            let targets = c.enemies(|g, u| g.bp(u) > g.card(u).bp);
            let hand = c.mine().hand;
            if !hand.is_empty() && !targets.is_empty() && c.choose(c.own(), true, true)? == 2 {
                for card in c.random(&hand, 2) {
                    c.destroy(card)?;
                }
                for unit in targets {
                    c.destroy(unit)?;
                }
            }
            Ok(())
        }),
        // 書神トト
        card("2-1-114")
            .on_self(Drive, thoth)
            .on_self(Break, thoth)
            .on(TurnEnd, |c| {
                if c.my_turn() {
                    let deleted = c.mine().delete;
                    if let Some(card) = c.random_one(&deleted) {
                        c.relocate(card, Zone::Trash)?;
                    }
                }
                Ok(())
            }),
        // 冥界神オシリス
        card("2-1-115")
            .on_self(Drive, |c| {
                let trash = c.mine().trash;
                let targets = c.only(&trash, |g, u| {
                    let i = g.info(u);
                    i.kind == Kind::Unit && i.color == BLUE && i.cost <= 7
                });
                if c.mine().field.len() < MAX_FIELD && !targets.is_empty() {
                    let target = c.select(&targets)?;
                    if c.summon(target)? {
                        c.clock(target, 2)?;
                    }
                }
                Ok(())
            })
            .on_self(Break, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.g.death_counter(target, 1);
                }
                Ok(())
            }),
        // 魔宮のアクエリアス
        card("2-1-117").on_self(Drive, |c| {
            if c.choose(c.own(), true, c.mine().cp >= 2)? == 2 {
                c.cp(c.own(), -2);
                c.draw(2);
            }
            Ok(())
        }),
        // 日輪刀のハヅキ
        card("2-1-119")
            .on_self(Drive, |c| {
                c.fetch(|i| i.is(戦士))?;
                let target = c.pick_if(OwnsAny, |g, u| g.is(u, 戦士))?;
                c.give(target, 秩序の盾)
            })
            .on(Drive, |c| {
                if let Some(target) = c.my_target().filter(|&u| u != c.me && c.is(u, 戦士)) {
                    c.base_bp(target, 1000.0)?;
                }
                Ok(())
            }),
        // 星輝神ヌト
        card("2-1-120")
            .field(|c| {
                // TS 版では 2 つの効果の識別名が同じなので、番号も同じにする
                c.mount(
                    0,
                    To::OwnsHand,
                    |c, u| c.is(u, 戦士),
                    |c, u, from| {
                        c.field_cost(u, -1, from);
                        Ok(())
                    },
                )?;
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 戦士),
                    |c, u, from| c.dynamic_bp(u, Formula::Allies(戦士, 500), from),
                )
            })
            .on(Drive, |c| {
                if let Some(target) = c.my_target() {
                    if c.is(target, 戦士) {
                        c.speed_move(target);
                    }
                }
                Ok(())
            })
            .on(PlayerAttack, |c| match c.my_source() {
                Some(source) => c.clock(source, 1),
                None => Ok(()),
            }),
        // ネフティス
        card("2-1-125")
            .on_self(Drive, |c| {
                c.purple(c.own(), 1);
                Ok(())
            })
            .on_self(Break, nephthys)
            .on_self(Event::Delete, nephthys),
        // 海賊王女シャーロッテ
        card("2-1-126")
            .on_self(Drive, |c| {
                let second = c.mine().purple >= 3;
                let (own, opp) = (c.own(), c.opp());
                if c.choose(own, true, second)? == 1 {
                    c.purple(own, 1);
                } else {
                    c.g.modify_gauge(own, 40.0);
                    c.g.modify_gauge(opp, -10.0);
                    c.purple(own, -3);
                }
                Ok(())
            })
            .on(PlayerAttack, |c| {
                if c.my_source().is_some() {
                    let own = c.own();
                    c.g.modify_gauge(own, 5.0);
                }
                Ok(())
            })
            .on(Joker, |c| {
                if c.target_card().is_some_and(|u| c.is_mine(u)) {
                    c.speed_move(c.me);
                    for unit in c.mine().field {
                        c.base_bp(unit, 2000.0)?;
                    }
                }
                Ok(())
            }),
        // パーフェクトテリトリー
        card("2-1-130").react(
            TurnStart,
            |c| c.can_pick(Owns) && !c.my_turn() && c.mine().field.len() <= 2,
            |c| {
                let target = c.pick(Owns)?;
                for keyword in [
                    破壊効果耐性,
                    消滅効果耐性,
                    不滅,
                    防御禁止,
                    固着,
                    加護,
                    沈黙効果耐性,
                ] {
                    c.grant(target, kw(keyword).turn_end())?;
                }
                Ok(())
            },
        ),
    ]
}

/// 【沈黙】を持つ敵ユニットを破壊する
fn thoth(c: &mut Ctx) -> Flow {
    if c.can_pick_if(OpponentsAny, |g, u| g.has(u, 沈黙)) {
        let target = c.pick_if(OpponentsAny, |g, u| g.has(u, 沈黙))?;
        c.destroy(target)?;
    }
    Ok(())
}
