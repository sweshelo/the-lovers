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

fn vajra(c: &mut Ctx) -> Flow {
    if c.can_pick_if(OpponentsAny, |g, u| g.info(u).cost <= 3) {
        let target = c.pick_if(OpponentsAny, |g, u| g.info(u).cost <= 3)?;
        c.activate(target, false);
    }
    Ok(())
}

fn make_discard(c: &mut Ctx) -> Flow {
    let hand = c.theirs().hand;
    let card = c.select_n(c.opp(), &hand, 1)?[0];
    c.destroy(card)
}

fn inspire(c: &mut Ctx, attacker: u8) -> Flow {
    if c.choose(c.own(), true, c.lv(attacker) < 3)? == 1 {
        c.turn_bp(attacker, 2000.0)?;
        Ok(())
    } else {
        c.clock(attacker, 1)
    }
}

fn encore(c: &Ctx, cost: i32) -> bool {
    c.my_target().is_some()
        && !c.my_turn()
        && c.room() > 0
        && !c
            .my_trash(|i| i.kind == Kind::Unit && i.cost <= cost)
            .is_empty()
}

fn lure(c: &mut Ctx) -> Flow {
    if c.can_pick(Opponents) {
        let target = c.pick(Opponents)?;
        c.grant(target, kw(防御禁止).turn_end())?;
    }
    Ok(())
}

/// コスト 2 以上のユニットの種族のうち、フィールドに 4 体以上いるもの
fn crowded(c: &Ctx, unit: u8) -> Option<Species> {
    let info = c.info(unit);
    let mut species = info
        .species_order
        .iter()
        .copied()
        .filter(|_| info.cost >= 2);
    species.find(|&s| c.count(c.own(), s) >= 4)
}

/// 鳳仙花の舞
fn balsam_dance(c: &mut Ctx) -> Flow {
    if c.can_pick(OpponentsAny) {
        let target = c.pick(OpponentsAny)?;
        c.damage(target, c.count(c.own(), 舞姫) as f32 * 1000.0)?;
    }
    Ok(())
}

fn trident(c: &mut Ctx) -> Flow {
    let trigger = c.theirs().trigger;
    match c.random_one(&trigger) {
        Some(card) => c.destroy(card),
        None => Ok(()),
    }
}

/// 選略・密偵勅命
fn secret_order(c: &mut Ctx) -> Flow {
    let Some(attacker) = c.target() else {
        return Ok(());
    };
    let hand = c.mine().hand;
    if c.choose(c.own(), !hand.is_empty(), true)? == 1 {
        let card = c.select(&hand)?;
        c.destroy(card)?;
        c.grant(attacker, pass(0).turn_end())
    } else {
        c.turn_bp(attacker, 2000.0)?;
        Ok(())
    }
}

pub fn cards() -> Vec<Def> {
    vec![
        // フレイムソルジャー
        card("1-4-002")
            .on_self(Drive, |c| {
                for unit in c.others() {
                    c.damage(unit, 1000.0)?;
                }
                Ok(())
            })
            .on_self(Attack, |c| inspire(c, c.me))
            .on(Attack, |c| match c.my_target() {
                Some(attacker) if attacker != c.me && c.is(attacker, 戦士) => {
                    inspire(c, attacker)
                }
                _ => Ok(()),
            }),
        // レッドシーサー
        card("1-4-004")
            .on_self(Drive, |c| {
                if c.count(c.own(), 神獣) >= 2 {
                    c.speed_move(c.me);
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    let bp = c.bp(c.me);
                    c.damage(c.me, bp)?;
                    c.damage(target, bp)?;
                }
                Ok(())
            }),
        // パズズ
        card("1-4-007")
            .on_self(Drive, |c| c.inject(c.opp(), "＜ウィルス・灼＞"))
            .on_self(Attack, |c| {
                for unit in c.theirs().field {
                    c.damage(unit, 2000.0)?;
                }
                Ok(())
            }),
        // 破壊少女シヴァ
        card("1-4-008")
            .on_self(Drive, |c| {
                let enemies = c.theirs().field.len();
                if enemies > 0 {
                    for unit in c.others() {
                        c.damage(unit, enemies as f32 * 1000.0)?;
                    }
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.damage(target, 10000.0)?;
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                let gods = c.count(c.own(), 神);
                c.turn_bp(c.me, gods as f32 * 2000.0)?;
                Ok(())
            })
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, _| c.has_color(RED),
                    |c, u, from| {
                        c.field_cost(u, -1, from);
                        Ok(())
                    },
                )
            }),
        // ダークプリースト
        card("1-4-011").on_self(Drive, reclaim_deleted),
        // パールヴァティー
        card("1-4-015")
            .on_self(Drive, |c| c.inject(c.opp(), "＜ウィルス・費＞"))
            .on(TurnStart, |c| {
                let field = c.theirs().field;
                if c.my_turn() {
                    if let Some(unit) = c.random_one(&field) {
                        c.give(unit, 呪縛)?;
                    }
                }
                Ok(())
            }),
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
        // 空色のコルフェ
        card("1-4-018")
            .on(Trigger, |c| {
                if c.s.source == Ref::Player(c.opp()) && c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.clock(target, 1)?;
                }
                Ok(())
            })
            .on_self(Break, |c| {
                for unit in c.enemies(|g, u| g.lv(u) >= 2) {
                    c.destroy(unit)?;
                }
                Ok(())
            }),
        // 宿怨のプロメテウス
        card("1-4-022").on_self(Drive, |c| c.inject(c.opp(), "＜ウィルス・黙＞")),
        // イシュタル
        card("1-4-023")
            .on_self(Drive, |c| c.inject(c.opp(), "＜ウィルス・成＞"))
            .on(TurnStart, |c| {
                if !c.my_turn() && c.can_pick_if(OpponentsAny, |g, u| g.lv(u) >= 3) {
                    let target = c.pick_if(OpponentsAny, |g, u| g.lv(u) >= 3)?;
                    c.destroy(target)?;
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
        // グリーンアント
        card("1-4-025").on_self(Break, |c| {
            let insects = c.my_deck(|i| i.unit() && i.is(昆虫));
            for card in c.random(&insects, 2) {
                c.relocate(card, Zone::Hand)?;
            }
            Ok(())
        }),
        // 圧殺のタウロス
        card("1-4-027").on_self(Drive, |c| {
            if c.has_color(RED) {
                c.give(c.me, 固着)?;
                c.give(c.me, 無我の境地)?;
            }
            if c.has_color(BLUE) {
                c.discard_theirs(1)?;
            }
            Ok(())
        }),
        // 純情ヴァルゴ
        card("1-4-028").on_self(Drive, |c| {
            let yellow = c.has_color(YELLOW);
            if c.has_color(RED) && c.can_pick(Opponents) {
                let target = c.pick(Opponents)?;
                c.give(target, 防御禁止)?;
            }
            if yellow {
                c.fetch(|i| i.kind == Kind::Trigger)?;
            }
            Ok(())
        }),
        // 怪盗ZERO
        card("1-4-030")
            .on_self(Drive, |c| {
                c.give(c.me, 固着)?;
                c.draw_for(c.opp(), 2);
                c.discard_theirs(2)
            })
            .on_self(Attack, |c| {
                let hand = c.mine().hand;
                if !hand.is_empty() {
                    let card = c.select(&hand)?;
                    c.destroy(card)?;
                    c.draw(2);
                }
                Ok(())
            })
            .on_self(Break, |c| {
                if c.mine().life <= 1 && c.s.cause == Cause::Effect {
                    c.life(c.own(), 1);
                    c.life(c.opp(), -1);
                }
                Ok(())
            }),
        // キュベレー
        card("1-4-031")
            .on_self(Drive, |c| c.inject(c.opp(), "＜ウィルス・攻＞"))
            .on(TurnStart, |c| {
                if c.my_turn() && c.can_pick(OwnsAny) {
                    let target = c.pick(OwnsAny)?;
                    c.give(target, 貫通)?;
                }
                Ok(())
            }),
        // 統制者ヴィシュヌ
        card("1-4-032")
            .on_self(Drive, |c| {
                c.give(c.me, 秩序の盾)?;
                c.give(c.me, 固着)?;
                for unit in c.theirs().field {
                    c.base_bp(unit, -2000.0)?;
                }
                Ok(())
            })
            .on(Attack, |c| {
                if let Some(target) = c.their_target() {
                    c.base_bp(target, -1000.0)?;
                }
                Ok(())
            })
            .on(Lost, |c| {
                let by_theirs = c.source_card().is_some_and(|u| !c.is_mine(u));
                let lost = c.target_card().is_some_and(|u| c.is_mine(u));
                if by_theirs && lost && c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.base_bp(target, -3000.0)?;
                }
                Ok(())
            }),
        // 巨人の集落
        card("1-4-034").react(
            Drive,
            |c| c.my_target().is_some(),
            |c| {
                if c.target().is_some_and(|u| c.is(u, 巨人)) {
                    for unit in c.allies(|g, u| g.is(u, 巨人)) {
                        c.base_bp(unit, 2000.0)?;
                    }
                } else {
                    c.fetch(|i| i.is(巨人))?;
                }
                Ok(())
            },
        ),
        // ピエロ達の宴
        card("1-4-039")
            .react(
                Drive,
                |c| c.my_target().is_some(),
                |c| {
                    c.fetch(|i| i.is(道化師))?;
                    Ok(())
                },
            )
            .react(
                PlayerAttack,
                |c| c.my_source().is_some_and(|u| c.is(u, 道化師)) && c.can_pick(Opponents),
                |c| {
                    let target = c.pick(Opponents)?;
                    c.bounce(target, Zone::Hand)
                },
            ),
        // 亡霊を喚ぶ街
        card("1-4-040").react(
            TurnStart,
            |c| c.by_me(),
            |c| {
                let hand = c.mine().hand;
                if !hand.is_empty() {
                    let card = c.select(&hand)?;
                    c.destroy(card)?;
                }
                c.draw(2);
                Ok(())
            },
        ),
        // フラワーアレンジメント
        card("1-4-041").react(
            Drive,
            |c| c.target_card().is_some_and(|u| c.is_mine(u)) && c.colors(false) >= 4,
            |c| {
                c.draw(2);
                Ok(())
            },
        ),
        // スピード違反
        card("1-4-045").react(
            PlayerAttack,
            |c| c.on_me() && !c.theirs().field.is_empty(),
            |c| {
                for unit in c.theirs().field {
                    c.grant(unit, kw(攻撃禁止).from((c.me, NO_CODE)).turn_end())?;
                }
                Ok(())
            },
        ),
        // 夢破れし者
        card("1-4-048").react(
            Drive,
            |c| c.their_target().is_some() && !c.theirs().field.is_empty(),
            |c| {
                for unit in c.theirs().field {
                    c.grant(unit, kw(進化禁止).from((c.me, NO_CODE)))?;
                }
                c.fetch(|i| i.kind == Kind::Intercept)?;
                Ok(())
            },
        ),
        // 殺意放出
        card("1-4-055").react(
            Drive,
            |c| c.by_me() && !c.enemies(|g, u| g.info(u).cost >= 4).is_empty(),
            |c| {
                for unit in c.enemies(|g, u| g.info(u).cost >= 4) {
                    c.grant(unit, kw(防御禁止).turn_end())?;
                }
                Ok(())
            },
        ),
        // ネクロポリス
        card("1-4-065").react(
            Break,
            |c| {
                let small = |i: &Info| i.kind == Kind::Unit && i.cost <= 3;
                c.my_target().is_some()
                    && c.broken_by_effect()
                    && c.mine().field.len() <= 3
                    && !c.my_trash(small).is_empty()
            },
            |c| {
                let targets = c.my_trash(|i| i.kind == Kind::Unit && i.cost <= 3);
                for unit in c.random(&targets, 2) {
                    c.summon(unit)?;
                }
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
        // ドン・ペローネ
        card("1-4-101").on_self(Overclock, |c| {
            let trigger = c.theirs().trigger;
            for card in c.random(&trigger, 2) {
                c.destroy(card)?;
            }
            Ok(())
        }),
        // 火精フレイミー
        card("1-4-103").on_self(Drive, |c| c.inject(c.opp(), "＜ウィルス・焔＞")),
        // 火炎将軍スルト
        card("1-4-105")
            .on_self(Drive, |c| {
                let trigger = c.theirs().trigger;
                if let Some(card) = c.random_one(&trigger) {
                    c.destroy(card)?;
                }
                c.give(c.me, 消滅効果耐性)
            })
            .on_self(Attack, |c| {
                let giants = c.count(c.own(), 巨人);
                if giants > 0 {
                    for unit in c.theirs().field {
                        c.damage(unit, giants as f32 * 1000.0)?;
                    }
                }
                Ok(())
            }),
        // オータムロイド
        card("1-4-106").on_self(Drive, |c| {
            c.fetch(|i| i.kind == Kind::Trigger)?;
            Ok(())
        }),
        // 風精ウィンディ
        card("1-4-108").on_self(Drive, |c| c.inject(c.opp(), "＜ウィルス・護＞")),
        // 雷神トール
        card("1-4-110")
            .on_self(Drive, |c| {
                c.give(c.me, 呪縛)?;
                c.speed_move(c.me);
                Ok(())
            })
            .on(Break, |c| {
                if c.my_target()
                    .is_some_and(|u| u != c.me && c.info(u).color == YELLOW)
                {
                    c.activate(c.me, true);
                    c.turn_bp(c.me, 2000.0)?;
                }
                Ok(())
            }),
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
        // It's showtime
        card("1-4-123")
            .react(
                Break,
                |c| encore(c, 1) && c.broken_by_effect(),
                |c| c.raise_dead(|i| i.kind == Kind::Unit && i.cost <= 1),
            )
            .react(
                Event::Delete,
                |c| encore(c, 3),
                |c| c.raise_dead(|i| i.kind == Kind::Unit && i.cost <= 3),
            )
            .react(
                Bounce,
                |c| {
                    let to = c.target().and_then(|u| c.card(u).leaving);
                    encore(c, 5) && to.is_some_and(|(zone, _)| zone == Zone::Hand)
                },
                |c| c.raise_dead(|i| i.kind == Kind::Unit && i.cost <= 5),
            ),
        // 忘却の遺跡
        card("1-4-125")
            .react(
                PlayerAttack,
                |c| {
                    let attacked = c.source().is_some_and(|u| !c.is_mine(u));
                    c.mine().life <= 1 && attacked && !c.theirs().hand.is_empty()
                },
                |c| {
                    for card in c.theirs().hand {
                        c.destroy(card)?;
                    }
                    Ok(())
                },
            )
            .react(
                TurnStart,
                |c| c.my_turn() && c.mine().life <= 1 && !c.theirs().trigger.is_empty(),
                |c| {
                    for card in c.theirs().trigger {
                        c.destroy(card)?;
                    }
                    Ok(())
                },
            ),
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
        // 丹花のリンリン
        card("1-4-203")
            .on_self(Drive, |c| {
                balsam_dance(c)?;
                c.fetch(|i| i.is(舞姫))?;
                Ok(())
            })
            .on(Drive, |c| {
                if c.my_target().is_some_and(|u| u != c.me && c.is(u, 舞姫)) {
                    balsam_dance(c)?;
                }
                Ok(())
            }),
        // 遮那王義経
        card("1-4-206")
            .on_self(Attack, |c| {
                let damage = c.my_trash(|i| i.is(侍)).len() as f32 * 1500.0;
                if c.can_pick(Opponents) && damage > 0.0 {
                    let target = c.pick(Opponents)?;
                    c.damage(target, damage)?;
                }
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                c.fetch(|i| i.is(舞姫))?;
                Ok(())
            }),
        // 魔軍総帥アスタロト
        card("1-4-208")
            .on_self(Drive, |c| {
                let target = c.pick(Anyone)?;
                c.turn_bp(target, 3000.0)?;
                c.give(c.me, 消滅効果耐性)?;
                c.fetch(|i| i.is(悪魔))?;
                Ok(())
            })
            .on(Drive, |c| {
                if c.my_target().is_some_and(|u| u != c.me) && c.can_pick(Anyone) {
                    let target = c.pick(Anyone)?;
                    c.turn_bp(target, 3000.0)?;
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Opponents,
                    |c, u| c.bp(u) >= 7000.0,
                    |c, u, from| c.grant(u, kw(防御禁止).from(from)),
                )
            }),
        // エンシェントドラゴン
        card("1-4-210").on_self(Drive, |c| {
            if c.virus_injectable(c.own()) {
                c.inject(c.own(), "＜ウィルス・費＞")?;
                c.give(c.me, 加護)?;
            }
            Ok(())
        }),
        // 欧忍のエリカ
        card("1-4-211").on_self(Drive, |c| {
            if c.room() > 0 && c.can_pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2) {
                let target = c.pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2)?;
                c.copy(target)?;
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
        // 宝石獣カーバンくん
        card("1-4-213")
            .on_self(Drive, |c| {
                for keyword in [固着, 加護, 破壊効果耐性, 消滅効果耐性] {
                    c.give(c.me, keyword)?;
                }
                Ok(())
            })
            .on(Block, |c| {
                if let Some(blocker) = c.my_target().filter(|&u| u != c.me) {
                    c.turn_bp(blocker, 2000.0)?;
                }
                Ok(())
            }),
        // 金剛・ヴァジュラ
        card("1-4-214")
            .on_self(Drive, vajra)
            .on(TurnStart, |c| c.when_ready(vajra))
            .on(TurnEnd, |c| c.rebirth()),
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
        // ブラックケルビム
        card("1-4-217").on_self(Drive, |c| {
            c.fetch(|i| i.is(盗賊))?;
            c.cp(c.opp(), -12);
            Ok(())
        }),
        // ONI総長
        card("1-4-218").on_self(Drive, |c| {
            if c.virus_injectable(c.own()) {
                c.inject(c.own(), "＜ウィルス・黙＞")?;
                c.salvage(|i| i.kind == Kind::Intercept)?;
            }
            Ok(())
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
        // 静御前
        card("1-4-221")
            .on_self(Drive, |c| {
                let hand = c.my_hand(|i| i.unit() && i.is(侍));
                let deck = c.my_deck(|i| i.unit() && i.is(侍));
                if let Some(discard) = c.random_one(&hand) {
                    if !deck.is_empty() {
                        let card = c.select(&deck)?;
                        c.relocate(card, Zone::Hand)?;
                        c.destroy(discard)?;
                    }
                }
                Ok(())
            })
            .field(|c| {
                for (code, keyword) in [(0, 不屈), (1, 秩序の盾)] {
                    c.mount(
                        code,
                        To::Owns,
                        |c, u| c.count(c.own(), 侍) <= 2 && c.is(u, 侍),
                        |c, u, from| c.grant(u, kw(keyword).from(from)),
                    )?;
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
        // 開闢王伏羲
        card("1-4-232")
            .on_self(Drive, |c| c.give(c.me, 固着))
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |_, _| true,
                    |c, u, from| c.field_bp(u, 1000.0, from),
                )
            })
            .on_self(Overclock, |c| c.give(c.me, 貫通))
            .on_self(PlayerAttack, |c| {
                c.cp(c.own(), 1);
                Ok(())
            }),
        // 群れの歪
        card("1-4-233").react(
            Drive,
            |c| c.my_target().is_some_and(|u| crowded(c, u).is_some()),
            |c| {
                let Some((target, species)) = c.target().and_then(|u| Some((u, crowded(c, u)?)))
                else {
                    return Ok(());
                };
                c.destroy(target)?;
                let cards = c.my_deck(|i| i.unit() && i.is(species));
                for card in c.random(&cards, 2) {
                    c.relocate(card, Zone::Hand)?;
                }
                Ok(())
            },
        ),
        // 遊覧飛行
        card("1-4-235").react(
            Drive,
            |c| c.by_me() && c.my_target().is_some_and(|u| c.state.on_field(u)),
            |c| match c.target() {
                Some(target) => {
                    c.activate(target, false);
                    c.grant(target, pass(0))
                }
                None => Ok(()),
            },
        ),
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
        // 星の願い
        card("1-4-239").react(
            TurnStart,
            |c| !c.by_me() && c.mine().life < c.theirs().life,
            |c| {
                for unit in c.units() {
                    c.grant(unit, kw(攻撃禁止).turn_end())?;
                }
                Ok(())
            },
        ),
        // どきどきテイスティング
        card("1-4-243").react(
            Battle,
            |c| {
                let alive = |unit: Option<u8>| unit.is_some_and(|u| c.state.on_field(u));
                alive(c.source()) && alive(c.target())
            },
            |c| {
                let Some(fighter) = c.my_source().or(c.target()) else {
                    return Ok(());
                };
                for card in c.mine().trash {
                    c.delete(card)?;
                }
                let deck = c.mine().deck;
                for card in c.random(&deck, 5) {
                    c.destroy(card)?;
                }
                let units = c.my_trash(Info::unit).len();
                c.turn_bp(fighter, units as f32 * 1000.0)?;
                Ok(())
            },
        ),
        // 神の見えざる手
        card("1-4-245")
            .react(
                TurnStart,
                |c| c.by_me() && c.theirs().life - c.mine().life >= 4,
                |c| {
                    c.life(c.opp(), -1);
                    Ok(())
                },
            )
            .react(
                TurnEnd,
                |c| c.by_me() && c.theirs().life - c.mine().life >= 6,
                |c| {
                    c.life(c.opp(), -2);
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
        // 両成敗
        card("1-4-256").react(
            Drive,
            |c| !c.mine().field.is_empty() && !c.theirs().field.is_empty(),
            |c| {
                for player in [0, 1] {
                    let strongest = c.strongest(&c.player(player).field);
                    if let Some(unit) = c.random_one(&strongest) {
                        c.delete(unit)?;
                    }
                }
                Ok(())
            },
        ),
        // 大天使の息吹
        card("1-4-258").react(
            TurnStart,
            |c| c.by_me() && c.room() > 0 && c.can_pick_if(OwnsAny, |g, u| g.info(u).cost <= 3),
            |c| {
                let target = c.pick_if(OwnsAny, |g, u| g.info(u).cost <= 3)?;
                c.copy(target)?;
                Ok(())
            },
        ),
        // 侵撃の魔手
        card("1-4-264")
            .react(
                TurnEnd,
                |c| !c.theirs().hand.is_empty() && !c.by_me(),
                make_discard,
            )
            .react(
                PlayerAttack,
                |c| !c.theirs().hand.is_empty() && c.my_source().is_some(),
                make_discard,
            ),
        // レディバグガール
        card("1-4-302")
            .on_self(Drive, |c| {
                if c.can_pick_if(OwnsAny, |g, u| g.is(u, 昆虫)) && c.can_pick(Opponents) {
                    let sacrifice = c.pick_if(OwnsAny, |g, u| g.is(u, 昆虫))?;
                    let target = c.pick(Opponents)?;
                    c.destroy(sacrifice)?;
                    c.damage(target, 5000.0)?;
                }
                Ok(())
            })
            .on(Break, |c| {
                let insect = c.my_target().is_some_and(|u| u != c.me && c.is(u, 昆虫));
                if insect && c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.give(target, 防御禁止)?;
                }
                Ok(())
            }),
        // 三叉・トリシューラ
        card("1-4-303")
            .on_self(Drive, trident)
            .on(TurnStart, |c| c.when_ready(trident))
            .on(TurnEnd, |c| c.rebirth()),
        // 謀略の女王ミリア
        card("1-4-304")
            .on_self(Attack, secret_order)
            .on(Attack, |c| {
                let ninja = c.target().is_some_and(|u| u != c.me && c.is(u, 忍者));
                if c.by_me() && ninja {
                    secret_order(c)
                } else {
                    Ok(())
                }
            })
            .on(Trigger, |c| {
                if c.can_pick(Opponents) && c.by_me() {
                    let target = c.pick(Opponents)?;
                    c.damage(target, 2000.0)?;
                }
                Ok(())
            }),
        // クラウンクイーン
        card("1-4-305")
            .on_self(Attack, |c| {
                lure(c)?;
                c.fetch(|i| i.is(道化師))?;
                Ok(())
            })
            .on(Attack, |c| {
                if c.my_target().is_some_and(|u| u != c.me && c.is(u, 道化師)) {
                    lure(c)?;
                }
                Ok(())
            }),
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
        // フロストジャイアント
        card("1-4-311").on_self(Break, |c| {
            let giants =
                c.my_trash(|i| i.unit() && i.kind != Kind::Advanced && i.cost <= 3 && i.is(巨人));
            if c.round() % 2 == 0 && c.mine().field.len() <= 4 {
                if let Some(unit) = c.random_one(&giants) {
                    c.summon(unit)?;
                }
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
        // 人柱のシズク
        card("1-4-314")
            .on_self(Drive, |c| c.delete(c.me))
            .on_self(Break, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.delete(target)?;
                }
                Ok(())
            }),
        // 闇天使ネフィリア
        card("1-4-315")
            .on_self(Drive, |c| {
                let hand = c.theirs().hand;
                if !hand.is_empty() {
                    for card in c.select_n(c.opp(), &hand, hand.len().min(2))? {
                        c.destroy(card)?;
                    }
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                let trigger = c.theirs().trigger;
                match c.random_one(&trigger) {
                    Some(card) => c.destroy(card),
                    None => Ok(()),
                }
            }),
        // オオヤマツミ
        card("1-4-317")
            .on_self(PlayerAttack, |c| {
                if c.mine().life < c.theirs().life {
                    c.life(c.opp(), -1);
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                c.cp(c.own(), 2);
                Ok(())
            }),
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
        // ヴィヴィアン
        card("1-4-319")
            .on_self(Drive, |c| {
                c.fetch(|i| i.is(英雄))?;
                Ok(())
            })
            .on(Drive, |c| match c.my_target() {
                Some(target)
                    if target != c.me && c.is(target, 英雄) && c.info(target).cost >= 2 =>
                {
                    c.grant(target, kw(撤退禁止).turn_end())?;
                    c.cp(c.own(), 1);
                    Ok(())
                }
                _ => Ok(()),
            }),
        // パンドラ
        card("1-4-320")
            .on_self(Drive, |c| c.give(c.me, 秩序の盾))
            .on(TurnStart, |c| {
                if c.my_turn() {
                    c.base_bp(c.me, -2000.0)?;
                } else {
                    for unit in c.theirs().field {
                        c.base_bp(unit, -1000.0)?;
                    }
                }
                Ok(())
            })
            .on_self(Break, |c| {
                c.cp(c.own(), 1);
                Ok(())
            }),
        // 幻想のメロディー
        card("1-4-323").react(
            TurnStart,
            |c| c.by_me() && c.mine().life < c.theirs().life,
            |c| {
                c.cp(c.own(), 1);
                c.draw(1);
                Ok(())
            },
        ),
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
        // 紅蓮の命
        card("1-4-327").react(
            Drive,
            |c| c.by_me(),
            |c| {
                let theirs = c.theirs().trigger;
                for card in c.mine().trigger.into_iter().chain(theirs) {
                    c.destroy(card)?;
                }
                c.life(c.own(), -1);
                Ok(())
            },
        ),
        // 魔女の口づけ
        card("1-4-330").react(
            PlayerAttack,
            |c| c.my_source().is_some() && c.mine().field.len() <= 3,
            |c| {
                let units = c.my_deck(|i| i.kind == Kind::Unit && i.cost <= 2);
                for unit in c.random(&units, 2) {
                    c.summon(unit)?;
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
