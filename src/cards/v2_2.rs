use super::prelude::*;

pub fn cards() -> Vec<Def> {
    vec![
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
    ]
}
