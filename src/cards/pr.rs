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
        // 滅亡の未来都市
        card("PR-017")
            .react(
                Drive,
                |c| c.my_target().is_some(),
                |c| {
                    c.fetch(|i| i.is(機械))?;
                    Ok(())
                },
            )
            .react(
                TurnStart,
                |c| c.my_turn() && c.count(c.own(), 機械) >= 3,
                |c| {
                    let units = c.units();
                    for unit in c.only(&units, |g, u| !g.is(u, 機械)) {
                        c.base_bp(unit, -4000.0)?;
                    }
                    Ok(())
                },
            ),
        // フェニックス・ニケ
        card("PR-021").on_self(Break, |c| {
            for unit in c.theirs().field {
                c.damage(unit, 1000.0)?;
            }
            c.bounce(c.me, Zone::Hand)
        }),
        // 巨竜の島
        card("PR-025")
            .react(
                Drive,
                |c| c.my_target().is_some(),
                |c| {
                    c.fetch(|i| i.is(ドラゴン))?;
                    Ok(())
                },
            )
            .react(
                Battle,
                |c| c.my_fighter().is_some_and(|u| c.is(u, ドラゴン)),
                |c| {
                    if let Some(unit) = c.my_fighter() {
                        c.turn_bp(unit, 5000.0)?;
                    }
                    Ok(())
                },
            ),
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
        // 海底の楽園
        card("PR-034").react(
            Drive,
            |c| c.my_target().is_some_and(|u| c.is(u, 海洋)),
            |c| {
                c.draw(2);
                Ok(())
            },
        ),
        // 盗賊のアジト
        card("PR-040")
            .react(
                Drive,
                |c| c.my_target().is_some(),
                |c| {
                    c.fetch(|i| i.is(盗賊))?;
                    Ok(())
                },
            )
            .react(
                PlayerAttack,
                |c| c.my_source().is_some_and(|u| c.is(u, 盗賊)),
                |c| {
                    let hand = c.theirs().hand;
                    if let Some(card) = c.random_one(&hand) {
                        c.destroy(card)?;
                    }
                    c.fetch(|_| true)?;
                    Ok(())
                },
            ),
        // 闇神・ツクヨミ
        card("PR-055")
            .on_self(Drive, |c| {
                for unit in c.theirs().field {
                    c.give(unit, 沈黙)?;
                }
                Ok(())
            })
            .on_self(Break, |c| {
                c.fetch(|i| i.kind == Kind::Intercept)?;
                Ok(())
            }),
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
        // 神剣フラガラッハ
        card("PR-067").react(
            Attack,
            |c| c.by_me(),
            |c| {
                let lv = c.lv(c.me);
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.damage(target, 10000.0)?;
                }
                c.life(c.opp(), if lv == 3 { -2 } else { -1 });
                let trigger = c.theirs().trigger;
                for card in c.random(&trigger, lv as usize - 1) {
                    c.destroy(card)?;
                }
                Ok(())
            },
        ),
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
        // ヒュドラ
        card("PR-075").on_self(Drive, |c| {
            let triggers = c.mine().trigger.len() as f32;
            let field = c.theirs().field;
            if triggers > 0.0 && !field.is_empty() {
                for unit in field {
                    c.damage(unit, triggers * 1000.0)?;
                }
                c.base_bp(c.me, triggers * 1500.0)?;
            }
            c.give(c.me, 固着)
        }),
        // エリートシーフ
        card("PR-076").on_self(Drive, |c| {
            let hand = c.theirs().hand;
            if let Some(card) = c.random_one(&hand) {
                c.destroy(card)?;
            }
            c.draw(1);
            Ok(())
        }),
        // 烈・獅子王
        card("PR-083")
            .on_self(Drive, |c| {
                c.give(c.me, 無我の境地)?;
                c.give(c.me, 不屈)?;
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.can_pick_if(OpponentsAny, |g, u| g.bp(u) < g.card(u).bp) {
                    let target = c.pick_if(OpponentsAny, |g, u| g.bp(u) < g.card(u).bp)?;
                    c.destroy(target)?;
                    c.life(c.opp(), -1);
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Opponents,
                    |_, _| true,
                    |c, u, from| c.field_bp(u, -2000.0, from),
                )
            }),
        // 龍将・政宗
        card("PR-085")
            .on_self(Drive, |c| {
                if c.theirs().field.len() >= 3 {
                    c.speed_move(c.me);
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, _| c.count(c.own(), 機械) >= 3,
                    |c, u, from| c.grant(u, pass(0).from(from)),
                )
            })
            .on_self(Break, |c| {
                let trash = c.mine().trash;
                let targets = c.only(&trash, |g, u| {
                    let i = g.info(u);
                    i.kind == Kind::Unit && i.is(機械) && i.cost <= 2
                });
                if c.mine().field.len() < MAX_FIELD {
                    if let Some(unit) = c.random_one(&targets) {
                        c.summon(unit)?;
                    }
                }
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
        // メカだっくん
        card("PR-135").field(|c| {
            c.mount(
                0,
                To::Owns,
                |c, u| c.is(u, 機械),
                |c, u, from| c.dynamic_bp(u, Formula::Allies(機械, 1000), from),
            )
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
        // 求愛のダンス
        card("PR-159")
            .react(
                Drive,
                |c| c.by_me() && c.target().is_some_and(|u| c.info(u).color == BLUE),
                |c| {
                    c.fetch(|i| i.kind == Kind::Trigger)?;
                    Ok(())
                },
            )
            .react(
                PlayerAttack,
                |c| {
                    c.my_source().is_some_and(|u| c.info(u).color == BLUE)
                        && !c.mine().trash.is_empty()
                },
                |c| c.revive(1),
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
        // ルクス・マキナ
        card("PR-170")
            .on_self(Drive, |c| {
                c.purple(c.own(), 1);
                Ok(())
            })
            .on(ModifyPurple, |c| {
                if c.on_me() && c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.damage(target, 2000.0)?;
                }
                Ok(())
            }),
        // メカニカルドール
        card("PR-178")
            .on(TurnEnd, |c| {
                if c.my_turn() && c.mine().field.len() < MAX_FIELD {
                    let unit = c.g.create(c.own(), "PR-135");
                    c.summon(unit)?;
                }
                Ok(())
            })
            .on_self(Break, |c| {
                if !c.my_turn() && c.broken_by_effect() {
                    c.relocate(c.me, Zone::Hand)?;
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                c.life(c.opp(), -1);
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
        // 死んでくれる？
        card("PR-198").react(
            Drive,
            |c| match c.target() {
                Some(target) if c.mine().purple >= 3 => {
                    if c.is_mine(target) {
                        c.can_pick(Opponents)
                    } else {
                        c.state.on_field(target)
                    }
                }
                _ => false,
            },
            |c| {
                let Some(driven) = c.target() else {
                    return Ok(());
                };
                if c.is_mine(driven) {
                    let target = c.pick(Opponents)?;
                    c.g.death_counter(target, 1);
                    c.draw(1);
                } else {
                    c.destroy(driven)?;
                    c.purple(c.own(), -3);
                }
                Ok(())
            },
        ),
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
        // 豪傑王ギルガメッシュ
        card("PR-209")
            .on_self(Drive, |c| c.clock(c.me, 1))
            .on_self(Overclock, |c| {
                let me = c.me;
                let theirs = c.theirs().field;
                let others: Cards = c.allies(|_, u| u != me).into_iter().chain(theirs).collect();
                if !others.is_empty() {
                    for unit in others {
                        c.damage(unit, 7000.0)?;
                    }
                    c.life(c.own(), -1);
                }
                Ok(())
            }),
        // 華麗なる一族
        card("PR-210").react(
            Attack,
            |c| c.by_me() && c.mine().deck.len() >= 5 && c.target().is_some_and(|u| c.is(u, 悪魔)),
            |c| {
                let mut top = c.mine().deck;
                top.truncate(5);
                let selected = c.select(&top)?;
                for card in top {
                    let to = if card == selected {
                        Zone::Trigger
                    } else {
                        Zone::Trash
                    };
                    c.relocate(card, to)?;
                }
                if let Some(target) = c.target() {
                    c.turn_bp(target, 2000.0)?;
                }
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
        // ぶくぶブブ襲来
        card("PR-217").react(
            Drive,
            |c| {
                c.my_target()
                    .is_some_and(|u| c.info(u).title == "蠅魔王ベルゼブブ")
            },
            |c| {
                super::v1_2::bubub(c)?;
                c.make("1-2-010");
                Ok(())
            },
        ),
        // ロストドラゴン
        card("PR-220")
            .on_self(Drive, |c| {
                let me = c.me;
                let own = c.allies(|_, u| u != me);
                let field = c.theirs().field;
                let enemies = c.random(&field, own.len());
                for unit in own.into_iter().chain(enemies) {
                    c.destroy(unit)?;
                }
                match enemies.len() {
                    0 => {}
                    1 | 2 => c.life(c.own(), -1),
                    _ => c.life(c.own(), -2),
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                let purple = c.mine().purple;
                if purple > 0 {
                    let theirs = c.theirs().field;
                    for unit in c.mine().field.into_iter().chain(theirs) {
                        let change = purple as f32 * 1000.0 - c.card(unit).bp;
                        c.base_bp(unit, change)?;
                    }
                }
                Ok(())
            })
            .on_self(Break, |c| {
                (0..2).for_each(|_| c.make("2-0-027"));
                Ok(())
            }),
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
        // 四神の理
        card("PR-233")
            .react(
                Drive,
                |c| c.my_target().is_some(),
                |c| {
                    c.fetch(|i| i.is(四聖獣))?;
                    Ok(())
                },
            )
            .react(
                TurnEnd,
                |c| !c.by_me() && c.has_unit("ブラック黄龍"),
                |c| {
                    let trash = c.mine().trash;
                    let units = c.only(&trash, |g, u| g.info(u).unit() && g.info(u).cost <= 7);
                    if !units.is_empty() {
                        let unit = c.select(&units)?;
                        c.summon(unit)?;
                    }
                    Ok(())
                },
            ),
        // 神慌意乱
        card("PR-234").react(
            Damage,
            |c| {
                c.source_card().is_some_and(|u| c.is_mine(u))
                    && c.target().is_some_and(|u| !c.is_mine(u))
                    && c.by_effect()
                    && (c.can_pick(Opponents) || c.mine().trigger.len() < MAX_TRIGGER)
            },
            |c| {
                let blank = c.mine().trigger.len() < MAX_TRIGGER;
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.damage(target, 2000.0)?;
                }
                if blank {
                    let deck = c.mine().deck;
                    let targets = c.only(&deck, |g, u| {
                        g.info(u).kind == Kind::Intercept && g.info(u).color == RED
                    });
                    if let Some(card) = c.random_one(&targets) {
                        c.relocate(card, Zone::Trigger)?;
                    }
                }
                Ok(())
            },
        ),
        // キングオブキングス
        card("PR-237").react(
            Drive,
            |c| !c.units().is_empty(),
            |c| {
                for _ in 0..5 {
                    let units = c.units();
                    if let Some(unit) = c.random_one(&units) {
                        c.damage(unit, 1000.0)?;
                    }
                }
                Ok(())
            },
        ),
        // 佳人の午後
        card("PR-242").react(
            TurnStart,
            |c| !c.my_turn(),
            |c| {
                let Player { hand, deck, .. } = *c.mine();
                for card in c.theirs().hand {
                    if c.info(card).unit() && c.info(card).cost >= 7 {
                        c.g.ban(card, Delta::new(Mod::Banned, 0.0).turn_end());
                    }
                }
                let targets = c.only(&deck, |g, u| g.info(u).kind == Kind::Intercept);
                if hand.len() < MAX_HAND && !targets.is_empty() {
                    let card = c.select(&targets)?;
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
