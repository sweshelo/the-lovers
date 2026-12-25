use super::prelude::*;

pub fn cards() -> Vec<Def> {
    vec![
        // ゴールド・ダルマン
        card("2-0-008")
            .on_self(Overclock, |c| {
                for unit in c.units() {
                    c.bounce(unit, Zone::Hand)?;
                }
                Ok(())
            })
            .on_self(Block, |c| {
                c.turn_bp(c.me, 4000.0)?;
                Ok(())
            }),
        // 白ずきんちゃん
        card("2-0-009")
            .on_self(Drive, |c| c.give(c.me, 神託))
            .on(PlayerAttack, |c| {
                if c.has(c.me, 神託) && c.s.target == Ref::Player(c.own()) {
                    c.life(c.own(), 1);
                    c.strip(c.me, 神託);
                }
                Ok(())
            }),
        // 天空神機ゼウス
        card("2-0-012")
            .on_self(Drive, |c| {
                let me = c.me;
                let own = c.mine().field.iter().filter(|&&u| u != me).count();
                if own + c.theirs().field.len() > 0 {
                    let turn = c.turn_player();
                    let units = c.player(turn).field.into_iter();
                    for unit in units.chain(c.player(1 - turn).field) {
                        if unit != me {
                            c.delete(unit)?;
                        }
                    }
                }
                if own >= 2 {
                    c.base_bp(me, 2000.0)?;
                    c.give(me, 加護)?;
                }
                c.give(me, 進化禁止)
            })
            .field(|c| {
                c.mount(
                    0,
                    To::OpponentsHand,
                    |c, u| c.info(u).unit() && c.info(u).cost >= 6,
                    |c, u, from| {
                        c.g.ban(u, Delta::new(Mod::Banned, 0.0).from(from));
                        Ok(())
                    },
                )
            }),
        // 邪眼天使サリエル
        card("2-0-018")
            .on_self(Drive, |c| c.revive(1))
            .on_self(Attack, |c| {
                if !c.theirs().field.is_empty() && c.mine().trigger.len() >= 2 {
                    let field = c.theirs().field;
                    for unit in c.random(&field, 2) {
                        c.destroy(unit)?;
                    }
                    let trigger = c.mine().trigger;
                    for card in c.random(&trigger, 2) {
                        c.destroy(card)?;
                    }
                }
                Ok(())
            }),
        // ドーバーデーモン
        card("2-0-019").on_self(Drive, |c| {
            c.draw(1);
            c.cp(c.own(), 1);
            Ok(())
        }),
        // プラウドドラゴン
        card("2-0-022").on_self(Drive, |c| {
            if c.green_combo(2) && c.can_pick(OpponentsAny) {
                let target = c.pick(OpponentsAny)?;
                c.base_bp(target, -5000.0)?;
            }
            Ok(())
        }),
        // 聖少女ブリギッド
        card("2-0-024")
            .on_self(Drive, |c| {
                let hand = c.mine().hand;
                if !hand.is_empty() {
                    let discard = c.select(&hand)?;
                    c.destroy(discard)?;
                }
                let deck = c.mine().deck;
                let units = c.only(&deck, |g, u| g.info(u).unit() && g.info(u).cost == 3);
                if let Some(card) = c.random_one(&units) {
                    c.relocate(card, Zone::Hand)?;
                }
                Ok(())
            })
            .on(Drive, |c| {
                let Some(ally) = c
                    .my_target()
                    .filter(|&u| u != c.me && c.info(u).cost >= 2 && c.state.on_field(u))
                else {
                    return Ok(());
                };
                if !c.state.on_field(c.me) || !c.can_pick(Opponents) {
                    return Ok(());
                }
                let enemy = c.pick(Opponents)?;
                let (a, b) = (c.bp(ally), c.bp(enemy));
                c.damage(enemy, a)?;
                c.damage(ally, b)?;
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, _| c.mine().field.len() <= 2,
                    |c, u, from| c.grant(u, kw(秩序の盾).from(from)),
                )
            }),
        // ニャザード
        card("2-0-025").on_self(Drive, |c| {
            c.fetch(|i| i.body() && i.color == PURPLE)?;
            Ok(())
        }),
        // 愛しき来訪者
        card("2-0-045").react(
            Drive,
            |c| c.by_me(),
            |c| {
                c.fetch(|i| i.body())?;
                Ok(())
            },
        ),
        // ターニングポイント
        card("2-0-047").react(
            Drive,
            |c| c.by_me(),
            |c| {
                c.fetch(|i| matches!(i.kind, Kind::Intercept | Kind::Trigger))?;
                Ok(())
            },
        ),
        // 救いの神風
        card("2-0-060").react(
            Drive,
            |c| {
                let green = |u: &&u8| c.info(**u).color == GREEN;
                c.my_target().is_some() && c.mine().trash.iter().filter(green).count() >= 10
            },
            |c| {
                c.cp(c.own(), 5);
                Ok(())
            },
        ),
        // シメツノトクリ
        card("2-0-111").on_self(Drive, |c| {
            let field = c.theirs().field;
            match c.random_one(&field) {
                Some(unit) => c.give(unit, 沈黙),
                None => Ok(()),
            }
        }),
        // 飛翔のジズ
        card("2-0-120")
            .on_self(Drive, |c| {
                if c.green_combo(2) {
                    for unit in c.mine().field {
                        c.base_bp(unit, 1000.0)?;
                    }
                    for unit in c.theirs().field {
                        c.base_bp(unit, -1000.0)?;
                    }
                }
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                c.bounce(c.me, Zone::Hand)?;
                c.cp(c.own(), 2);
                Ok(())
            }),
        // カパじい
        card("2-0-121").on_self(Overclock, |c| {
            for _ in 0..2 {
                c.fetch(|i| i.is(珍獣))?;
            }
            Ok(())
        }),
        // 玲瓏の鉱脈
        card("2-0-136")
            .react(
                Break,
                |c| c.my_target().is_some(),
                |c| {
                    c.cp(c.own(), 1);
                    Ok(())
                },
            )
            .react(
                PlayerAttack,
                |c| c.my_source().is_some(),
                |c| {
                    c.cp(c.own(), 2);
                    Ok(())
                },
            )
            .react(
                TurnEnd,
                |c| c.my_turn(),
                |c| {
                    c.cp(c.own(), 4);
                    Ok(())
                },
            ),
        // 英剣・デュランダル
        card("2-0-216")
            .on_self(Drive, |c| {
                c.cp(c.own(), 1);
                Ok(())
            })
            .on(TurnStart, |c| {
                if c.blades_ready() {
                    c.cp(c.own(), 1);
                }
                Ok(())
            })
            .on(
                TurnEnd,
                |c| if c.my_turn() { Ok(()) } else { c.reincarnate() },
            ),
        // 夜光のヴィヴィアン
        card("2-0-308").on_self(Drive, |c| {
            let field = c.theirs().field;
            let ready = c.only(&field, |g, u| g.active(u));
            let tired = c.only(&field, |g, u| !g.active(u));
            match c.choose(c.own(), !ready.is_empty(), !tired.is_empty())? {
                1 => {
                    if let Some(target) = c.random_one(&ready) {
                        c.activate(target, false);
                    }
                }
                2 => {
                    if let Some(target) = c.random_one(&tired) {
                        c.give(target, 呪縛)?;
                    }
                }
                _ => {}
            }
            Ok(())
        }),
        // ジンニーヤ
        card("2-0-310")
            .on_self(Drive, |c| {
                let spirits = c.count(c.own(), 精霊);
                let field = c.theirs().field;
                if spirits < 2 || field.is_empty() {
                    return Ok(());
                }
                if c.choose(c.own(), true, c.mine().cp >= 3)? == 1 {
                    for unit in c.random(&field, spirits) {
                        c.activate(unit, false);
                    }
                } else {
                    c.cp(c.own(), -3);
                    for unit in c.random(&field, 2) {
                        c.bounce(unit, Zone::Deck)?;
                    }
                }
                Ok(())
            })
            .on_self(Attack, djinn)
            .on(Attack, |c| match c.my_target() {
                Some(target) if target != c.me => djinn(c),
                _ => Ok(()),
            }),
        // 聖剣・エクスカリバー
        card("2-0-312")
            .on_self(Drive, excalibur)
            .on(TurnStart, |c| {
                if c.blades_ready() {
                    excalibur(c)
                } else {
                    Ok(())
                }
            })
            .on(
                TurnEnd,
                |c| if c.my_turn() { Ok(()) } else { c.reincarnate() },
            ),
        // 英霊王ギルガメッシュ
        card("2-0-317").on_self(Drive, |c| {
            let field = c.theirs().field;
            if field.is_empty() {
                return Ok(());
            }
            let grown = c.only(&field, |g, u| g.lv(u) >= 3);
            if c.choose(c.own(), !grown.is_empty(), true)? == 1 {
                for unit in grown {
                    c.destroy(unit)?;
                }
            } else {
                for unit in field {
                    c.give(unit, 沈黙)?;
                }
            }
            Ok(())
        }),
        // 星天女アンドロメダ
        card("2-0-324")
            .on_self(Drive, |c| {
                let deck = c.mine().deck;
                let units = c.only(&deck, |g, u| {
                    g.info(u).kind == Kind::Unit && g.info(u).cost <= 7
                });
                if !units.is_empty() && c.mine().field.len() < MAX_FIELD {
                    let target = c.select(&units)?;
                    c.give(c.me, 不屈)?;
                    c.summon(target)?;
                }
                Ok(())
            })
            .on(TurnStart, |c| {
                let deck = c.mine().deck;
                let units = c.only(&deck, |g, u| {
                    g.info(u).kind == Kind::Unit && g.info(u).cost <= 3
                });
                let target = c.random_one(&units);
                if let Some(target) = target {
                    if c.my_turn() && c.mine().field.len() < MAX_FIELD {
                        c.summon(target)?;
                    }
                }
                Ok(())
            }),
    ]
}

fn djinn(c: &mut Ctx) -> Flow {
    if c.target().is_some_and(|u| c.is(u, 精霊))
        && c.can_pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2)
    {
        let target = c.pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2)?;
        c.activate(target, false);
    }
    Ok(())
}

fn excalibur(c: &mut Ctx) -> Flow {
    let field = c.theirs().field;
    for unit in c.only(&field, |g, u| g.info(u).cost <= 3) {
        c.delete(unit)?;
    }
    Ok(())
}
