use super::prelude::*;

pub fn cards() -> Vec<Def> {
    vec![
        // マキガイさん
        card("2-3-011").on_self(Drive, |c| {
            c.fetch(|i| i.body() && i.color == BLUE)?;
            Ok(())
        }),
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
    ]
}
