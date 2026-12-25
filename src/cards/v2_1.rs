use super::prelude::*;

pub fn cards() -> Vec<Def> {
    vec![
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
