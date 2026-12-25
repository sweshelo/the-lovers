use super::prelude::*;

pub fn cards() -> Vec<Def> {
    vec![
        // シルフの騎士
        card("PR-002").on_self(Drive, |c| {
            let field = c.theirs().field;
            let colors: u32 = field.iter().fold(0, |bits, &u| bits | 1 << c.info(u).color);
            let has = |color: u8| colors & (1 << color) != 0;
            for (color, keyword) in [
                (RED, 秩序の盾),
                (YELLOW, 消滅効果耐性),
                (BLUE, 破壊効果耐性),
            ] {
                if has(color) {
                    c.give(c.me, keyword)?;
                }
            }
            if has(GREEN) {
                c.base_bp(c.me, 2000.0)?;
            }
            if has(PURPLE) {
                c.purple(c.opp(), -1);
            }
            Ok(())
        }),
        // 進化の系譜
        card("PR-032").react(
            Drive,
            |c| c.by_me(),
            |c| {
                let evolved = |&u: &u8| c.info(u).kind == Kind::Advanced;
                if let Some(target) = c.mine().deck.into_iter().find(evolved) {
                    c.relocate(target, Zone::Hand)?;
                    // TS 版と同じく、手札が満杯で移動できなくてもレベルは上がる
                    c.g.state.card_mut(target).lv += 1;
                }
                Ok(())
            },
        ),
        // ランスロット
        card("PR-056")
            .on_self(Drive, |c| c.give(c.me, 貫通))
            .on_self(PlayerAttack, |c| {
                c.draw(1);
                Ok(())
            }),
        // 次元トラベラーかぐや
        card("PR-062").on_self(Overclock, |c| {
            for unit in c.mine().field {
                c.delete(unit)?;
            }
            for card in c.mine().hand {
                c.destroy(card)?;
            }
            c.cp(c.own(), 7);
            c.draw(7);
            Ok(())
        }),
        // 加速装置
        card("PR-074").react(
            TurnStart,
            |c| c.by_me() && !c.mine().hand.is_empty(),
            |c| {
                let hand = c.mine().hand;
                let target = c.select(&hand)?;
                c.destroy(target)?;
                c.cp(c.own(), 1);
                Ok(())
            },
        ),
        // エリートシーフ
        card("PR-076").on_self(Drive, |c| {
            let hand = c.theirs().hand;
            if let Some(card) = c.random_one(&hand) {
                c.destroy(card)?;
            }
            c.draw(1);
            Ok(())
        }),
        // 雄大なる間欠泉
        card("PR-090").react(
            TurnStart,
            |c| c.by_me() && !c.mine().hand.is_empty(),
            |c| {
                for card in c.mine().hand {
                    c.destroy(card)?;
                }
                c.draw(MAX_HAND);
                Ok(())
            },
        ),
        // 神罰のネメシス
        card("PR-109")
            .on_self(Drive, |c| {
                let me = c.me;
                for unit in c.mine().field.into_iter().chain(c.theirs().field) {
                    if unit != me {
                        c.give(unit, 呪縛)?;
                        c.activate(unit, false);
                    }
                }
                c.give(me, 加護)?;
                c.give(me, 沈黙効果耐性)
            })
            .on_self(Overclock, |c| {
                let field = c.theirs().field;
                for unit in c.only(&field, |g, u| !g.active(u)) {
                    c.delete(unit)?;
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                let deck = c.mine().deck;
                if c.my_turn() && c.mine().hand.len() < MAX_HAND && deck.len() >= 5 {
                    let targets = c.random(&deck, 5);
                    let draw = c.select(&targets)?;
                    c.relocate(draw, Zone::Hand)?;
                    for card in targets {
                        if card != draw {
                            c.delete(card)?;
                        }
                    }
                }
                Ok(())
            }),
        // ＶＩＰ待遇
        card("PR-147").react(
            Drive,
            |c| c.my_target().is_some_and(|u| c.info(u).cost >= 6),
            |c| {
                c.draw(1);
                c.cp(c.own(), 1);
                Ok(())
            },
        ),
        // 金の神殿
        card("PR-165").react(
            Drive,
            |c| c.by_me(),
            |c| {
                if let Some(target) = c.target() {
                    let color = c.info(target).color;
                    let deck = c.mine().deck;
                    let units = c.only(&deck, |g, u| {
                        g.info(u).kind == Kind::Unit && g.info(u).color == color
                    });
                    if let Some(card) = c.random_one(&units) {
                        c.relocate(card, Zone::Hand)?;
                    }
                }
                Ok(())
            },
        ),
        // 狂愛のローザ
        card("PR-169")
            .on_self(Drive, |c| {
                for unit in c.theirs().field {
                    c.base_bp(unit, -c.card(unit).bp / 2.0)?;
                }
                c.give(c.me, 貫通)
            })
            .on_self(Attack, |c| {
                for unit in c.theirs().field {
                    c.base_bp(unit, -1000.0)?;
                }
                Ok(())
            }),
        // 翠燕のカナデ
        card("PR-179").on_self(Drive, |c| {
            let many = c.mine().trash.len() >= 10;
            if c.can_pick_if(OwnsAny, |g, u| g.is(u, 天使)) {
                let target = c.pick_if(OwnsAny, |g, u| g.is(u, 天使))?;
                c.give(target, 秩序の盾)?;
            }
            for player in 0..2 {
                for card in c.player(player).trash {
                    c.relocate(card, Zone::Deck)?;
                }
            }
            if many {
                c.draw(1);
            }
            Ok(())
        }),
        // 幻怪のレイシー
        card("PR-201")
            .on_self(Drive, |c| {
                if c.mine().field.len() < MAX_FIELD && c.can_pick(Owns) {
                    let target = c.pick(Owns)?;
                    c.copy(target)?;
                    c.destroy(target)?;
                }
                Ok(())
            })
            .in_trash(TurnStart, |c| {
                if c.by_me() && c.mine().field.is_empty() {
                    c.summon(c.me)?;
                }
                Ok(())
            }),
        // 財王キャプテン・キッド
        card("PR-202")
            .on_self(Drive, |c| {
                let hand = c.theirs().hand;
                if c.mine().hand.len() < MAX_HAND {
                    if let Some(card) = c.random_one(&hand) {
                        c.g.make_copy(c.own(), card, Zone::Hand);
                    }
                }
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                let hand = c.theirs().hand;
                let units = c.only(&hand, |g, u| g.info(u).kind == Kind::Unit);
                if let Some(unit) = c.random_one(&units) {
                    c.summon(unit)?;
                    c.give(unit, 沈黙)?;
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                if c.my_turn()
                    && c.mine().field.len() < MAX_FIELD
                    && c.can_pick_if(OpponentsAny, |g, u| g.has(u, 沈黙))
                {
                    let target = c.pick_if(OpponentsAny, |g, u| g.has(u, 沈黙))?;
                    c.copy(target)?;
                    c.destroy(target)?;
                }
                Ok(())
            }),
        // 五輪の神髄
        card("PR-207")
            .react(
                Battle,
                |c| c.my_source().is_some() && c.target().is_some(),
                |c| match c.source() {
                    Some(attacker) => c.grant(attacker, kw(貫通).turn_end()),
                    None => Ok(()),
                },
            )
            .react(
                PlayerAttack,
                |c| c.my_source().is_some(),
                |c| {
                    c.life(c.opp(), -1);
                    Ok(())
                },
            ),
        // ネオ・サンダーボルト
        card("PR-211").react(
            Drive,
            |c| c.my_target().is_some() && c.theirs().field.iter().any(|&u| !c.active(u)),
            |c| {
                let field = c.theirs().field;
                for unit in c.only(&field, |g, u| !g.active(u)) {
                    c.delete(unit)?;
                }
                Ok(())
            },
        ),
        // 終わらない戦い
        card("PR-213").react(
            Drive,
            |c| c.by_me() && c.can_pick(OwnsAny) && c.can_pick(OpponentsAny),
            |c| {
                let targets = [c.pick(Owns)?, c.pick(Opponents)?];
                for unit in targets {
                    c.give(unit, 強制防御)?;
                    c.give(unit, 狂戦士)?;
                }
                Ok(())
            },
        ),
        // 神への反逆
        card("PR-215")
            .react(
                TurnStart,
                |c| c.my_turn() && !c.theirs().trigger.is_empty(),
                |c| {
                    let trigger = c.theirs().trigger;
                    match c.random_one(&trigger) {
                        Some(card) => c.destroy(card),
                        None => Ok(()),
                    }
                },
            )
            .react(
                Drive,
                |c| c.target().is_some_and(|u| !c.is_mine(u) && c.is(u, 神)),
                |c| match c.target() {
                    Some(unit) => c.destroy(unit),
                    None => Ok(()),
                },
            ),
        // テトラクテュス
        card("PR-227").react(
            Drive,
            |c| c.my_target().is_some(),
            |c| {
                let deck = c.mine().deck;
                let units = c.only(&deck, |g, u| g.info(u).unit() && g.info(u).cost >= 7);
                for card in c.random(&units, 2) {
                    c.relocate(card, Zone::Hand)?;
                }
                Ok(())
            },
        ),
        // 時の神クロノス
        card("PR-244")
            .react(
                TurnEnd,
                |c| c.my_turn(),
                |c| {
                    c.g.modify_gauge(c.own(), 10.0);
                    Ok(())
                },
            )
            .react(
                Drive,
                |c| c.my_target().is_some() && c.round() >= 5 && c.mine().gauge >= 50.0,
                |c| {
                    c.g.modify_gauge(c.own(), -50.0);
                    c.draw(2);
                    Ok(())
                },
            )
            .react(
                TurnStart,
                |c| c.my_turn() && c.round() == 10 && c.mine().gauge >= 100.0,
                |c| {
                    c.life(c.opp(), -c.theirs().life);
                    Ok(())
                },
            ),
    ]
}
