use super::prelude::*;

fn mjolnir(c: &mut Ctx) -> Flow {
    c.fetch(|i| i.kind == Kind::Trigger)?;
    Ok(())
}

fn longinus(c: &mut Ctx) -> Flow {
    if c.can_pick(Opponents) {
        let target = c.pick(Opponents)?;
        c.bounce(target, Zone::Hand)?;
    }
    Ok(())
}

fn arondight(c: &mut Ctx) -> Flow {
    for unit in c.mine().field {
        c.base_bp(unit, 2000.0)?;
    }
    Ok(())
}

fn muramasa(c: &mut Ctx) -> Flow {
    let field = c.theirs().field;
    let max = field.iter().map(|&u| c.bp(u)).fold(f32::MIN, f32::max);
    let targets = c.enemies(|g, u| g.bp(u) == max);
    match c.random_one(&targets) {
        Some(unit) => c.give(unit, 沈黙),
        None => Ok(()),
    }
}

pub fn cards() -> Vec<Def> {
    vec![
        // ダークプリースト
        card("1-4-011").on_self(Drive, reclaim_deleted),
        // 天帝インドラ
        card("1-4-016")
            .on_self(Drive, |c| {
                let units = c.units();
                for unit in c.only(&units, |g, u| g.info(u).cost <= 2) {
                    c.delete(unit)?;
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                let field = c.theirs().field;
                for unit in c.only(&field, |g, u| !g.active(u)) {
                    c.damage(unit, 5000.0)?;
                }
                Ok(())
            })
            .on_self(Break, |c| {
                if !c.my_turn() && c.broken_by_effect() && c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.activate(target, false);
                }
                Ok(())
            }),
        // 創造神機ブラフマー
        card("1-4-024")
            .on_self(Drive, |c| {
                let trash = c.mine().trash;
                let targets = c.only(&trash, |g, u| {
                    let i = g.info(u);
                    i.kind == Kind::Unit && i.color == BLUE && i.cost <= 2
                });
                for unit in c.random(&targets, 4) {
                    c.summon(unit)?;
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                let trash = c.theirs().trash;
                let targets = c.only(&trash, |g, u| {
                    g.info(u).kind == Kind::Unit && g.info(u).cost <= 1
                });
                let Some(summoned) = c.random_one(&targets) else {
                    return Ok(());
                };
                if c.can_pick(OpponentsAny) && c.theirs().field.len() < MAX_FIELD {
                    let broken = c.pick(OpponentsAny)?;
                    c.summon(summoned)?;
                    c.destroy(broken)?;
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                let trash = c.mine().trash;
                let targets = c.only(&trash, |g, u| {
                    let i = g.info(u);
                    i.kind == Kind::Unit && i.color == BLUE && i.cost == 3
                });
                if !c.my_turn() {
                    if let Some(unit) = c.random_one(&targets) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            }),
        // フラワーアレンジメント
        card("1-4-041").react(
            Drive,
            |c| c.target_card().is_some_and(|u| c.is_mine(u)) && c.colors(false) >= 4,
            |c| {
                c.draw(2);
                Ok(())
            },
        ),
        // 森の女神
        card("1-4-070")
            .react(
                Battle,
                |c| c.my_fighter().is_some_and(|u| c.state.on_field(u)),
                |c| {
                    if let Some(unit) = c.my_fighter() {
                        c.turn_bp(unit, 2000.0)?;
                    }
                    Ok(())
                },
            )
            .react(
                Win,
                |c| c.my_target().is_some(),
                |c| {
                    c.draw(1);
                    c.cp(c.own(), 1);
                    Ok(())
                },
            )
            .react(
                PlayerAttack,
                |c| {
                    c.s.target == Ref::Player(c.own())
                        && c.source().is_some_and(|u| c.state.on_field(u))
                },
                |c| {
                    if let Some(unit) = c.source() {
                        c.base_bp(unit, -3000.0)?;
                    }
                    Ok(())
                },
            ),
        // 陸戦型キャタピワラシ
        card("1-4-116").on_self(Drive, |c| {
            if c.can_pick(Opponents) {
                let target = c.pick(Opponents)?;
                c.base_bp(target, -2000.0)?;
            }
            Ok(())
        }),
        // 天空のアイテール
        card("1-4-120")
            .on_self(Drive, |c| c.give(c.me, 不屈))
            .on_self(Attack, |c| {
                c.base_bp(c.me, 1000.0)?;
                Ok(())
            })
            .on(Attack, |c| {
                if c.target() != Some(c.me) {
                    c.base_bp(c.me, 1000.0)?;
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 天使),
                    |c, u, from| c.grant(u, kw(貫通).from(from)),
                )
            }),
        // アイアンゴーレム
        card("1-4-201")
            .on_self(Drive, |c| c.give(c.me, 防御禁止))
            .on(TurnEnd, |c| {
                if c.my_turn() && c.lv(c.me) >= 2 && c.can_pick(Owns) {
                    let target = c.pick(Owns)?;
                    c.delete(target)?;
                }
                Ok(())
            }),
        // エンシェントドラゴン
        card("1-4-210").on_self(Drive, |c| {
            if c.virus_injectable(c.own()) {
                c.inject(c.own(), "＜ウィルス・費＞")?;
                c.give(c.me, 加護)?;
            }
            Ok(())
        }),
        // 雷鎚・ミョルニル
        card("1-4-212")
            .on_self(Drive, mjolnir)
            .on(TurnStart, |c| {
                if c.blades_ready() {
                    mjolnir(c)
                } else {
                    Ok(())
                }
            })
            .on(
                TurnEnd,
                |c| if c.my_turn() { Ok(()) } else { c.reincarnate() },
            ),
        // 聖槍・ロンギヌス
        card("1-4-215")
            .on_self(Drive, longinus)
            .on(TurnStart, |c| {
                if c.blades_ready() {
                    longinus(c)
                } else {
                    Ok(())
                }
            })
            .on(
                TurnEnd,
                |c| if c.my_turn() { Ok(()) } else { c.reincarnate() },
            ),
        // 光明神アポロン
        card("1-4-216")
            .on_self(Drive, |c| {
                let cheap = c.can_pick_if(OpponentsAny, |g, u| g.info(u).cost <= 3);
                if cheap && c.mine().field.len() < MAX_FIELD {
                    let target = c.pick_if(OpponentsAny, |g, u| g.info(u).cost <= 3)?;
                    c.copy(target)?;
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                if c.my_turn() {
                    let trash = c.mine().trash;
                    if let Some(target) = c.random_one(&trash) {
                        c.delete(target)?;
                    }
                }
                Ok(())
            })
            .on_self(Break, reclaim_deleted)
            .field(|c| {
                c.mount(
                    0,
                    To::OpponentsHand,
                    |c, u| c.info(u).unit() && c.info(u).cost >= 7,
                    |c, u, from| {
                        c.g.ban(u, Delta::new(Mod::Banned, 0.0).from(from));
                        Ok(())
                    },
                )
            }),
        // フープエンジェル
        card("1-4-220").on_self(Drive, |c| {
            let hand = c.theirs().hand;
            if !hand.is_empty() {
                let card = c.select_n(c.opp(), &hand, 1)?[0];
                c.destroy(card)?;
            }
            Ok(())
        }),
        // 始世姫ジョカ
        card("1-4-224").on_self(Drive, |c| {
            if c.mine().field.len() == 1 {
                return Ok(());
            }
            let me = c.me;
            let targets = if c.theirs().field.len() >= 4 {
                c.others()
            } else {
                let own = c.allies(|_, u| u != me).into_iter();
                own.chain(c.enemies(|g, u| g.lv(u) >= 2)).collect()
            };
            for unit in targets {
                c.destroy(unit)?;
            }
            Ok(())
        }),
        // ライオンハートガール
        card("1-4-225")
            .on_self(Drive, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.grant(target, kw(強制防御).turn_end())?;
                }
                Ok(())
            })
            .on(TurnStart, |c| {
                if c.by_me() && c.round() % 2 == 1 && c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.give(target, 強制防御)?;
                }
                Ok(())
            }),
        // アサルトエンジェル
        card("1-4-226").on_self(Drive, |c| {
            if c.mine().field.len() < MAX_FIELD {
                let deck = c.mine().deck;
                let angels = c.only(&deck, |g, u| {
                    let info = g.info(u);
                    info.kind == Kind::Unit && info.cost <= 2 && info.is(天使)
                });
                if let Some(target) = c.random_one(&angels) {
                    c.summon(target)?;
                }
            }
            Ok(())
        }),
        // 鏡盾・イージス
        card("1-4-228")
            .on_self(Drive, aegis)
            .on(
                TurnStart,
                |c| if c.blades_ready() { aegis(c) } else { Ok(()) },
            )
            .on(
                TurnEnd,
                |c| if c.my_turn() { Ok(()) } else { c.reincarnate() },
            ),
        // 叢雲・クサナギ
        card("1-4-229")
            .on_self(Drive, kusanagi)
            .on(TurnStart, |c| {
                if c.blades_ready() {
                    kusanagi(c)
                } else {
                    Ok(())
                }
            })
            .on(
                TurnEnd,
                |c| if c.my_turn() { Ok(()) } else { c.reincarnate() },
            ),
        // 勇王機神バトルカイザー
        card("1-4-230")
            .on_self(Drive, |c| {
                for keyword in [固着, 秩序の盾, セレクトハック] {
                    c.give(c.me, keyword)?;
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, _| c.mine().life <= 3,
                    |c, u, from| c.grant(u, kw(貫通).from(from)),
                )
            })
            .on_self(Overclock, |c| c.give(c.me, 不屈)),
        // 護剣・アロンダイト
        card("1-4-231")
            .on_self(Drive, arondight)
            .on(TurnStart, |c| {
                if c.blades_ready() {
                    arondight(c)
                } else {
                    Ok(())
                }
            })
            .on(
                TurnEnd,
                |c| if c.my_turn() { Ok(()) } else { c.reincarnate() },
            )
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 武身),
                    |c, u, from| c.grant(u, kw(不屈).from(from)),
                )?;
                c.mount(
                    1,
                    To::Owns,
                    |c, u| c.is(u, 武身),
                    |c, u, from| c.grant(u, kw(貫通).from(from)),
                )
            }),
        // 武具コレクター
        card("1-4-238")
            .react(
                Drive,
                |c| c.my_target().is_some(),
                |c| {
                    c.fetch(|i| i.is(武身))?;
                    Ok(())
                },
            )
            .react(
                TurnEnd,
                |c| c.by_me() && c.mine().trash.iter().any(|&u| c.is(u, 武身)),
                |c| {
                    let trash = c.mine().trash;
                    let targets = c.only(&trash, |g, u| g.is(u, 武身));
                    for card in c.random(&targets, 2) {
                        c.relocate(card, Zone::Deck)?;
                    }
                    c.draw(2);
                    Ok(())
                },
            ),
        // デストラクションスピア
        card("1-4-246").react(
            Drive,
            |c| {
                c.target()
                    .is_some_and(|u| !c.is_mine(u) && c.state.on_field(u))
                    && !c.mine().hand.is_empty()
            },
            |c| {
                let Some(target) = c.target() else {
                    return Ok(());
                };
                let hand = c.mine().hand;
                let sacrifice = c.select(&hand)?;
                c.destroy(target)?;
                c.destroy(sacrifice)?;
                c.life(c.own(), -1);
                Ok(())
            },
        ),
        // 銀翼のクリス
        card("1-4-310")
            .on_self(Drive, |c| {
                for card in c.theirs().trigger {
                    c.bounce(card, Zone::Hand)?;
                }
                Ok(())
            })
            .on_self(Break, |c| {
                if c.mine().field.len() < MAX_FIELD
                    && c.can_pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2)
                {
                    let target = c.pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2)?;
                    c.copy(target)?;
                }
                Ok(())
            }),
        // 妖刀・村正
        card("1-4-313")
            .on_self(Drive, muramasa)
            .on(TurnStart, |c| {
                if c.blades_ready() {
                    muramasa(c)
                } else {
                    Ok(())
                }
            })
            .on(
                TurnEnd,
                |c| if c.my_turn() { Ok(()) } else { c.reincarnate() },
            ),
        // 風雲龍
        card("1-4-318").on_self(Break, |c| {
            let deck = c.mine().deck;
            let targets = c.only(&deck, |g, u| {
                let i = g.info(u);
                i.kind == Kind::Unit && i.is(ドラゴン) && i.cost <= 3
            });
            if c.mine().field.len() < MAX_FIELD {
                if let Some(unit) = c.random_one(&targets) {
                    c.summon(unit)?;
                }
            }
            Ok(())
        }),
        // 文明崩壊
        card("1-4-326").react(
            TurnStart,
            |c| c.mine().trash.len() >= 15,
            |c| {
                for player in 0..2 {
                    let deck = c.player(player).deck;
                    let trash = c.player(player).trash;
                    for card in deck.into_iter().chain(trash) {
                        c.delete(card)?;
                    }
                    c.draw_for(player, 1);
                }
                Ok(())
            },
        ),
    ]
}

/// 消滅したカードを 1 枚選んで手札に加える
fn reclaim_deleted(c: &mut Ctx) -> Flow {
    let deleted = c.mine().delete;
    if deleted.is_empty() {
        return Ok(());
    }
    let card = c.select(&deleted)?;
    c.relocate(card, Zone::Hand)
}

fn aegis(c: &mut Ctx) -> Flow {
    if c.can_pick_if(OwnsAny, |g, u| g.is(u, 武身)) {
        let target = c.pick_if(OwnsAny, |g, u| g.is(u, 武身))?;
        c.give(target, 秩序の盾)?;
    }
    Ok(())
}

fn kusanagi(c: &mut Ctx) -> Flow {
    let deck = c.mine().deck;
    let targets = c.only(&deck, |g, u| g.is(u, 武身) && g.info(u).cost <= 2);
    if c.mine().field.len() < MAX_FIELD && !targets.is_empty() {
        let selected = c.select(&targets)?;
        c.summon(selected)?;
    }
    Ok(())
}
