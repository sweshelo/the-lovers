use super::prelude::*;

pub fn cards() -> Vec<Def> {
    vec![
        // はにわ
        card("1-3-012").on_self(Drive, |c| {
            let selectable = c.can_pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2);
            c.fetch(|i| i.body() && i.is(機械))?;
            if selectable {
                let target = c.pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2)?;
                c.activate(target, false);
            }
            Ok(())
        }),
        // ムルル
        card("1-3-028")
            .on_self(Drive, |c| {
                c.fetch(|i| i.is(獣))?;
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, _| c.count(c.own(), 獣) >= 3,
                    |c, u, from| c.field_bp(u, 4000.0, from),
                )
            }),
        // セレクトショップ
        card("1-3-050").react(
            Drive,
            |c| c.by_me() && !c.theirs().trigger.is_empty(),
            |c| {
                let trigger = c.theirs().trigger;
                let target = c.select(&trigger)?;
                c.destroy(target)
            },
        ),
        // アガスティアの葉
        card("1-3-066").react(
            Drive,
            |c| c.by_me() && c.mine().field.len() < c.theirs().field.len(),
            |c| {
                c.cp(c.own(), 2);
                Ok(())
            },
        ),
        // ミューズ
        card("1-3-120")
            .on_self(Drive, |c| c.give(c.me, 秩序の盾))
            .on(Drive, |c| match c.target() {
                Some(target) if !c.is_mine(target) => c.grant(target, kw(攻撃禁止).turn_end()),
                _ => Ok(()),
            })
            .on_self(Break, |c| {
                let green = |u: &&u8| c.info(**u).color == GREEN;
                if c.mine().field.iter().filter(green).count() >= 2 {
                    c.fetch(|i| i.is(舞姫))?;
                }
                Ok(())
            }),
        // 選ばれし者
        card("1-3-123").react(
            TurnEnd,
            |c| c.by_me() && c.mine().deck.len() >= 5,
            |c| {
                let mut top = c.mine().deck;
                top.truncate(5);
                let selected = c.select(&top)?;
                for card in top {
                    let to = if card == selected {
                        Zone::Hand
                    } else {
                        Zone::Delete
                    };
                    c.relocate(card, to)?;
                }
                Ok(())
            },
        ),
        // ライブオンステージ
        card("1-3-126").react(
            TurnStart,
            |c| c.my_turn() && c.theirs().field.len() >= 3 && c.mine().field.len() <= 2,
            |c| {
                c.draw(1);
                c.cp(c.own(), 2);
                Ok(())
            },
        ),
        // 大天使ガブリエル
        card("1-3-216")
            .on_self(Drive, |c| {
                let first = c.can_pick(OpponentsAny);
                let second = c.mine().cp >= 1 && !c.theirs().field.is_empty();
                match c.choose(c.own(), first, second)? {
                    1 => {
                        for target in c.pick_n(OpponentsAny, 2)? {
                            c.bounce(target, Zone::Hand)?;
                        }
                    }
                    2 => {
                        c.cp(c.own(), -1);
                        let field = c.theirs().field;
                        for target in c.random(&field, 2) {
                            c.bounce(target, Zone::Deck)?;
                        }
                    }
                    _ => {}
                }
                c.give(c.me, 加護)
            })
            .on(PlayerAttack, |c| {
                if c.s.target == Ref::Player(c.own()) {
                    c.life(c.own(), 1);
                    c.delete(c.me)?;
                }
                Ok(())
            }),
        // フォースフラワー
        card("1-3-226")
            .on_self(Drive, |c| {
                c.draw(1);
                Ok(())
            })
            .on(TurnStart, |c| {
                if c.my_turn() {
                    c.cp(c.own(), 1);
                } else if c.mine().cp >= 1 && c.mine().field.len() < MAX_FIELD {
                    let unit = c.g.create(c.own(), "1-3-226");
                    c.summon(unit)?;
                }
                Ok(())
            }),
        // 武器破壊
        card("1-3-266").react(
            Battle,
            |_| true,
            |c| {
                let units = [c.source(), c.target()].into_iter().flatten();
                let enemy = units
                    .into_iter()
                    .find(|&u| !c.is_mine(u) && !matches!(c.card(u).zone, Zone::Nowhere));
                if let Some(unit) = enemy {
                    c.turn_bp(unit, -(c.bp(unit) / 2.0))?;
                }
                Ok(())
            },
        ),
    ]
}
