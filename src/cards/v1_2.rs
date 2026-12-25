use super::prelude::*;

pub fn cards() -> Vec<Def> {
    vec![
        // 石川五右衛門
        card("1-2-006")
            .on_self(Drive, |c| {
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                for unit in c.units() {
                    c.clock(unit, 2)?;
                }
                Ok(())
            }),
        // 聖吹の精シルフ
        card("1-2-023")
            .on(Drive, |c| {
                let evolved = |u: u8| !c.is_mine(u) && c.info(u).kind == Kind::Advanced;
                if c.target().is_some_and(evolved) {
                    for unit in c.theirs().field {
                        c.activate(unit, false);
                    }
                }
                Ok(())
            })
            .on(PlayerAttack, |c| {
                let attacked = c.source().is_some_and(|u| !c.is_mine(u));
                if attacked && c.can_pick_if(OpponentsAny, |g, u| g.lv(u) >= 2) {
                    let target = c.pick_if(OpponentsAny, |g, u| g.lv(u) >= 2)?;
                    c.bounce(target, Zone::Hand)?;
                }
                Ok(())
            }),
        // 人身御供
        card("1-2-068").react(
            TurnStart,
            |c| !c.by_me() && !c.mine().field.is_empty() && c.can_pick(Opponents),
            |c| {
                let count = if c.lv(c.me) == 3 { 3 } else { 2 };
                let selected = c.pick_n(Opponents, count)?;
                for unit in c.mine().field.into_iter().chain(selected) {
                    c.delete(unit)?;
                }
                Ok(())
            },
        ),
        // 白夜刀のカンナ
        card("1-2-112")
            .on_self(PlayerAttack, |c| {
                if c.lv(c.me) >= 3 {
                    return Ok(());
                }
                c.clock(c.me, 1)
            })
            .on_self(Overclock, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.activate(target, false);
                    c.give(target, 呪縛)?;
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, u| c.lv(u) == 1,
                    |c, u, from| c.grant(u, unblockable().from(from)),
                )
            }),
    ]
}
