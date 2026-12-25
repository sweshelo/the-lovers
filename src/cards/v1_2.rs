use super::prelude::*;

/// レベル 3 になった味方がいれば、敵を 1 体選んでダメージを与える
fn over_flare(c: &mut Ctx, raised: u8) -> Flow {
    if c.lv(raised) == 3 && c.can_pick(Opponents) {
        let target = c.pick(Opponents)?;
        c.damage(target, 4000.0)?;
    }
    Ok(())
}

/// 敵が 1 体なら 10000、2 体以上ならランダムな 2 体に 5000 ダメージ
pub fn bubub(c: &mut Ctx) -> Flow {
    let field = c.theirs().field;
    if let [only] = field[..] {
        c.damage(only, 10000.0)?;
    } else {
        for unit in c.random(&field, 2) {
            c.damage(unit, 5000.0)?;
        }
    }
    Ok(())
}

pub fn cards() -> Vec<Def> {
    vec![
        // 炎の魔導師ヒトミ
        card("1-2-003")
            .on(Attack, |c| match c.my_target() {
                Some(target) => c.clock(target, 1),
                None => Ok(()),
            })
            .on(ClockUp, |c| match c.my_target() {
                Some(target) if target != c.me => over_flare(c, target),
                _ => Ok(()),
            })
            .on_self(ClockUp, |c| {
                for unit in c.enemies(|g, u| g.lv(u) == 3) {
                    c.damage(unit, 5000.0)?;
                }
                over_flare(c, c.me)
            }),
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
        // 蠅魔王ベルゼブブ
        card("1-2-010").on_self(Drive, bubub).on_self(Attack, |c| {
            let insect = c.can_pick_if(OwnsAny, |g, u| g.is(u, 昆虫));
            let enemy = c.can_pick(OpponentsAny);
            let demons = c.count(c.own(), 悪魔);
            c.turn_bp(c.me, demons as f32 * 2000.0)?;
            if insect {
                let sacrifice = c.pick_if(OwnsAny, |g, u| g.is(u, 昆虫))?;
                if enemy {
                    let target = c.pick(OpponentsAny)?;
                    c.damage(target, 5000.0)?;
                }
                c.destroy(sacrifice)?;
            }
            Ok(())
        }),
        // アフロディーテ
        card("1-2-020").field(|c| {
            c.mount(
                0,
                To::Owns,
                |c, u| c.lv(u) == 1,
                |c, u, from| c.grant(u, kw(加護).from(from)),
            )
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
        // ヴォジャノーイ
        card("1-2-038")
            .on(
                TurnStart,
                |c| if c.by_me() { c.clock(c.me, 1) } else { Ok(()) },
            )
            .on_self(Overclock, |c| {
                if c.can_pick(Opponents) {
                    for unit in c.pick_n(Opponents, 2)? {
                        c.clock(unit, 1)?;
                    }
                }
                c.destroy(c.me)
            }),
        // モロク
        card("1-2-046").on_self(Drive, |c| {
            if c.mine().life >= 4 {
                c.destroy(c.me)?;
            }
            Ok(())
        }),
        // デーメーテール
        card("1-2-049").field(|c| {
            let shield = |c: &mut Ctx, u, from| c.grant(u, kw(秩序の盾).from(from));
            c.mount(0, To::Me, |c, u| c.lv(u) == 1, shield)?;
            c.mount(
                1,
                To::Owns,
                |c, u| c.lv(u) >= 2,
                |c, u, from| c.field_bp(u, 2000.0, from),
            )?;
            c.mount(
                2,
                To::Owns,
                |c, u| c.lv(u) >= 3,
                |c, u, from| c.grant(u, kw(不屈).from(from)),
            )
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
        // 大いなる世界
        card("1-2-098").react(
            Drive,
            |_| true,
            |c| {
                c.cp(c.own(), -12);
                c.cp(c.opp(), -12);
                Ok(())
            },
        ),
        // メリュジーヌ
        card("1-2-104")
            .on(TurnEnd, |c| {
                if c.my_turn() {
                    let trigger = c.theirs().trigger;
                    if let Some(card) = c.random_one(&trigger) {
                        c.destroy(card)?;
                    }
                }
                Ok(())
            })
            .on(Lost, |c| {
                let mine = c.source_card().is_some_and(|u| c.is_mine(u));
                if mine && c.target_card().is_some_and(|u| !c.is_mine(u)) {
                    c.activate(c.me, true);
                }
                Ok(())
            }),
        // スペリオルドラゴン
        card("1-2-111").on(Attack, |c| {
            if c.can_pick(OpponentsAny) {
                if c.lv(c.me) < 3 {
                    let target = c.pick(OpponentsAny)?;
                    c.activate(target, false);
                } else {
                    for unit in c.pick_n(OpponentsAny, 2)? {
                        c.delete(unit)?;
                    }
                    c.clock(c.me, -2)?;
                }
            }
            Ok(())
        }),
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
        // シザードール
        card("1-2-116").on_self(Drive, |c| {
            for player in [c.own(), c.opp()] {
                let hand = c.player(player).hand;
                if let Some(card) = c.random_one(&hand) {
                    c.destroy(card)?;
                }
            }
            for player in [c.own(), c.opp()] {
                let trigger = c.player(player).trigger;
                if let Some(card) = c.random_one(&trigger) {
                    c.destroy(card)?;
                }
            }
            Ok(())
        }),
        // 封札の死壊石
        card("1-2-147").react(
            Drive,
            |c| {
                let enemy = c.target().filter(|&u| !c.is_mine(u));
                enemy.is_some_and(|u| c.lv(u) <= 2 || c.state.on_field(u))
            },
            |c| {
                let Some(target) = c.target() else {
                    return Ok(());
                };
                if c.lv(target) == 3 {
                    return c.destroy(target);
                }
                if c.state.on_field(target) && !c.is_mine(target) {
                    c.clock(target, 1)?;
                }
                let trash = c.mine().trash;
                let units = c.only(&trash, |g, u| g.info(u).unit());
                match c.random_one(&units) {
                    Some(card) => c.relocate(card, Zone::Hand),
                    None => Ok(()),
                }
            },
        ),
    ]
}
