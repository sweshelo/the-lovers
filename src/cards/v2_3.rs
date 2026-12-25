use super::prelude::*;

fn destroy_all_triggers(c: &mut Ctx) -> Flow {
    let second = c.player(1).trigger;
    for card in c.player(0).trigger.into_iter().chain(second) {
        c.destroy(card)?;
    }
    Ok(())
}

fn weaken_one(c: &mut Ctx) -> Flow {
    let field = c.theirs().field;
    if let Some(unit) = c.random_one(&field) {
        c.base_bp(unit, -2000.0)?;
    }
    Ok(())
}

fn is_star(info: &crate::db::Info) -> bool {
    super::v2_2::is_star(info)
}

fn beast_in_deck(g: &Game, me: u8) -> bool {
    let deck = &g.player(g.owner(me)).deck;
    deck.iter().any(|&u| g.info(u).unit() && g.is(u, 四聖獣))
}
fn bury_beast(c: &mut Ctx) -> Flow {
    let deck = c.mine().deck;
    let beasts = c.only(&deck, |g, u| g.info(u).unit() && g.is(u, 四聖獣));
    if !beasts.is_empty() {
        let card = c.select(&beasts)?;
        c.destroy(card)?;
    }
    Ok(())
}

pub fn cards() -> Vec<Def> {
    vec![
        // グランツティーガー
        card("2-3-001").on_self(Drive, |c| {
            let filter = |g: &Game, u| g.is(u, 機械) && g.info(u).cost >= 2;
            if c.can_pick_if(OwnsAny, filter) {
                let target = c.pick_if(OwnsAny, filter)?;
                c.speed_move(target);
            }
            Ok(())
        }),
        // 黄金魍魎ゴ・ルード
        card("2-3-007")
            .on_self(Drive, |c| {
                let deck = c.mine().deck;
                let targets = c.only(&deck, |g, u| {
                    g.info(u).kind == Kind::Unit && g.info(u).cost <= 3
                });
                match c.random_one(&targets) {
                    Some(card) => c.delete(card),
                    None => Ok(()),
                }
            })
            .on_self(Break, |c| {
                let deleted = c.mine().delete;
                let targets = c.only(&deleted, |g, u| {
                    g.info(u).kind == Kind::Unit && g.info(u).cost <= 3
                });
                if c.mine().field.len() < MAX_FIELD {
                    if let Some(unit) = c.random_one(&targets) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            }),
        // マキガイさん
        card("2-3-011").on_self(Drive, |c| {
            c.fetch(|i| i.body() && i.color == BLUE)?;
            Ok(())
        }),
        // 霊銃のエクソシスト
        card("2-3-013").on_self(Drive, |c| {
            let hand = c.theirs().hand;
            let targets = c.only(&hand, |g, u| g.info(u).unit() && g.lv(u) >= 2);
            match c.random_one(&targets) {
                Some(card) => c.destroy(card),
                None => Ok(()),
            }
        }),
        // 神槍戦騎オーディン
        card("2-3-015")
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| {
                        c.dynamic_cost(u, Formula::TrashColor(BLUE), from);
                        Ok(())
                    },
                )
            })
            .on_self(Drive, |c| {
                let bp = c.bp(c.me);
                for unit in c.enemies(|g, u| g.bp(u) >= bp) {
                    c.destroy(unit)?;
                }
                Ok(())
            })
            .usable(|g, me| {
                let owner = g.player(g.owner(me));
                owner.trash.len() >= 3 && owner.hand.len() < MAX_HAND
            })
            .on_self(Boot, |c| {
                c.make_random(機械, 3);
                let trash = c.mine().trash;
                for card in c.random(&trash, 3) {
                    c.delete(card)?;
                }
                Ok(())
            }),
        // グランドワーム
        card("2-3-017").on_self(Drive, |c| {
            let deck = c.mine().deck;
            let targets = c.only(&deck, |g, u| {
                let i = g.info(u);
                i.kind == Kind::Unit && i.is(昆虫) && i.cost <= 1
            });
            if c.mine().field.len() < MAX_FIELD {
                if let Some(unit) = c.random_one(&targets) {
                    c.summon(unit)?;
                }
            }
            Ok(())
        }),
        // 獣王女アタランテ
        card("2-3-020")
            .on_self(Drive, weaken_one)
            .on(Drive, |c| match c.my_target() {
                Some(target) if target != c.me && c.is(target, 獣) => weaken_one(c),
                _ => Ok(()),
            })
            .on(TurnEnd, |c| {
                if c.by_me() {
                    let deck = c.mine().deck;
                    let targets = c.only(&deck, |g, u| {
                        let i = g.info(u);
                        i.kind == Kind::Unit && i.is(獣) && i.cost <= 3
                    });
                    if let Some(unit) = c.random_one(&targets) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 獣) && c.count(c.own(), 獣) >= 4,
                    |c, u, from| c.grant(u, kw(秩序の盾).from(from)),
                )
            }),
        // 災禍の悪女・妲己
        card("2-3-026")
            .usable(|g, me| g.selectable(g.owner(me), Owns, |_, _| true))
            .on_self(Boot, |c| {
                let target = c.pick(Owns)?;
                c.destroy(target)?;
                c.purple(c.own(), 2);
                Ok(())
            })
            .on_self(Break, |c| {
                if c.mine().purple_seen {
                    let purple = c.mine().purple;
                    for unit in c.theirs().field {
                        c.damage(unit, purple as f32 * 1000.0)?;
                    }
                }
                Ok(())
            })
            .on_self(Drive, |c| {
                if c.mine().purple < 4 {
                    return Ok(());
                }
                let field = c.theirs().field;
                if c.choose(c.own(), !field.is_empty(), true)? == 1 {
                    for unit in c.random(&field, 2) {
                        let own = c.own();
                        c.g.make_copy(own, unit, Zone::Hand);
                        c.delete(unit)?;
                    }
                } else {
                    for unit in c.mine().field {
                        c.base_bp(unit, 5000.0)?;
                        c.give(unit, 不屈)?;
                    }
                }
                c.purple(c.own(), -4);
                Ok(())
            }),
        // ノンストップジャーニー
        card("2-3-027").react(
            Drive,
            |c| c.by_me(),
            |c| {
                c.fetch(|i| i.body() && i.cost <= 1)?;
                Ok(())
            },
        ),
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
        // トライフォース
        card("2-3-032")
            .react(
                TurnEnd,
                |c| {
                    c.by_me()
                        && ["織女星ベガ", "牽牛星アルタイル", "天川星デネブ"]
                            .iter()
                            .all(|t| c.has_unit(t))
                },
                |c| {
                    let field = c.theirs().field;
                    if let Some(unit) = c.random_one(&field) {
                        c.delete(unit)?;
                    }
                    for unit in c.allies(|g, u| is_star(g.info(u))) {
                        c.give(unit, 加護)?;
                    }
                    Ok(())
                },
            )
            .react(
                Drive,
                |c| {
                    c.by_me()
                        && c.target().is_some_and(|u| is_star(c.info(u)))
                        && c.mine().hand.iter().any(|&u| is_star(c.info(u)))
                },
                |c| {
                    for card in c.mine().hand {
                        if is_star(c.info(card)) {
                            c.cost(card, -1);
                        }
                    }
                    Ok(())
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
        // 龍玉
        card("2-3-035").react(
            Drive,
            |c| c.by_me() && c.target().is_some_and(|u| c.is(u, ドラゴン)),
            |c| match c.target() {
                Some(target) => c.clock(target, if c.lv(c.me) >= 3 { 2 } else { 1 }),
                None => Ok(()),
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
        // カブト姫
        card("2-3-101")
            .on_self(Drive, |c| {
                let space = c.mine().field.len() < MAX_FIELD;
                c.give(c.me, 攻撃禁止)?;
                if space {
                    c.copy(c.me)?;
                }
                Ok(())
            })
            .on_self(Break, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(Opponents)?;
                    c.damage(target, 1000.0)?;
                }
                Ok(())
            }),
        // 暴魔アエーシュマ
        card("2-3-104")
            .on_self(Drive, |c| {
                if c.virus_injectable(c.own()) && c.virus_injectable(c.opp()) {
                    c.inject(c.own(), "＜ウィルス・炎＞")?;
                    c.inject(c.opp(), "＜ウィルス・炎＞")?;
                }
                Ok(())
            })
            .on(Damage, |c| {
                if !c.my_turn() && c.my_target().is_some() && c.by_effect() {
                    for unit in c.theirs().field {
                        c.damage(unit, 2000.0)?;
                    }
                }
                Ok(())
            }),
        // 海将エリス
        card("2-3-110")
            .on_self(Drive, |c| {
                let deleted = c.mine().delete;
                let both: Vec<u8> = c.mine().trash.into_iter().chain(deleted).collect();
                let triggers = c.only(&both, |g, u| g.info(u).kind == Kind::Trigger);
                for card in c.random(&triggers, 2) {
                    c.relocate(card, Zone::Hand)?;
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.bounce(target, Zone::Deck)?;
                }
                Ok(())
            }),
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
        // 神令のマスティマ
        card("2-3-118")
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| {
                        c.dynamic_cost(u, Formula::Silenced, from);
                        Ok(())
                    },
                )
            })
            .on_self(Drive, |c| {
                let theirs = c.enemies(|g, u| g.has(u, 沈黙));
                for unit in c.allies(|g, u| g.has(u, 沈黙)).into_iter().chain(theirs) {
                    c.destroy(unit)?;
                }
                Ok(())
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
        // 闇に巣食いし絶望
        card("2-3-134")
            .on_self(Drive, |c| {
                let purple = c.mine().purple;
                let theirs = *c.theirs();
                let targets: Cards = theirs
                    .field
                    .into_iter()
                    .chain(theirs.hand)
                    .chain(theirs.trigger)
                    .collect();
                if !targets.is_empty() && purple > 0 {
                    for card in c.random(&targets, purple as usize) {
                        c.delete(card)?;
                    }
                    c.purple(c.own(), -purple);
                }
                Ok(())
            })
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, _| c.mine().purple <= 3,
                    |c, u, from| {
                        c.field_cost(u, -1, from);
                        Ok(())
                    },
                )
            })
            .on(ModifyPurple, |c| {
                if c.on_me() && c.s.value > 0.0 {
                    for unit in c.others() {
                        c.damage(unit, 1000.0)?;
                    }
                }
                Ok(())
            }),
        // シュネーヴィッツェン
        card("2-3-135")
            .on(TurnEnd, |c| {
                if c.my_turn() && c.mine().purple == 0 {
                    c.purple(c.own(), 1);
                }
                Ok(())
            })
            .on_self(Drive, |c| {
                let purple = c.mine().purple;
                if purple == 0 {
                    return Ok(());
                }
                let targets = c.enemies(|g, u| g.info(u).cost <= purple);
                if c.choose(c.own(), true, !targets.is_empty())? == 2 {
                    for unit in targets {
                        c.destroy(unit)?;
                    }
                    c.purple(c.own(), -purple);
                }
                Ok(())
            }),
        // 蘇活の詠唱
        card("2-3-159").react(
            Drive,
            |c| {
                let intercept = |u: &&u8| c.info(**u).kind == Kind::Intercept;
                c.my_target().is_some() && c.mine().trash.iter().filter(intercept).count() >= 5
            },
            |c| {
                for card in c.mine().trash {
                    c.relocate(card, Zone::Deck)?;
                }
                if let Some(card) = c.fetch_card(|i| i.kind == Kind::Intercept)? {
                    c.raise(card, 2);
                }
                Ok(())
            },
        ),
        // ブラック朱雀
        card("2-3-202")
            .on_self(Drive, |c| {
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.can_pick(OpponentsAny) {
                    let beasts = c.count(c.own(), 四聖獣);
                    let target = c.pick(OpponentsAny)?;
                    c.damage(target, beasts as f32 * 2000.0)?;
                }
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.give(target, 狂戦士)?;
                }
                Ok(())
            })
            .usable(beast_in_deck)
            .on_self(Boot, bury_beast),
        // 英霊ペンテシレイア
        card("2-3-204")
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| {
                        c.dynamic_cost(u, Formula::Triggers, from);
                        Ok(())
                    },
                )
            })
            .on_self(Drive, |c| {
                destroy_all_triggers(c)?;
                c.give(c.me, 消滅効果耐性)
            })
            .on(TurnStart, |c| {
                if c.by_me() {
                    destroy_all_triggers(c)?;
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                if !c.by_me() && c.theirs().trigger.is_empty() && c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.destroy(target)?;
                }
                Ok(())
            }),
        // ブラック白虎
        card("2-3-207")
            .on_self(Drive, |c| {
                c.fetch(|i| i.is(四聖獣))?;
                Ok(())
            })
            .on_self(Break, |c| {
                c.fetch(|i| i.kind == Kind::Trigger)?;
                Ok(())
            })
            .usable(beast_in_deck)
            .on_self(Boot, bury_beast),
        // ブラック青龍
        card("2-3-214")
            .on_self(Drive, |c| {
                let mut top = c.mine().deck;
                top.truncate(3);
                if !top.is_empty() {
                    let selected = c.select(&top)?;
                    for card in top {
                        let to = if card == selected {
                            Zone::Hand
                        } else {
                            Zone::Trash
                        };
                        c.relocate(card, to)?;
                    }
                }
                Ok(())
            })
            .on(Drive, |c| match c.my_target() {
                Some(target) if target != c.me && c.is(target, 四聖獣) => c.clock(c.me, 1),
                _ => Ok(()),
            })
            .on_self(ClockUp, |c| {
                let field = c.theirs().field;
                if let Some(target) = c.random_one(&field) {
                    c.give(target, 沈黙)?;
                    c.g.death_counter(target, 1);
                }
                Ok(())
            })
            .usable(beast_in_deck)
            .on_self(Boot, bury_beast),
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
        // ブラック玄武
        card("2-3-219")
            .on_self(Drive, |c| {
                c.give(c.me, 固着)?;
                let own = c.own();
                if let Some(card) = c.g.draw(own) {
                    c.cost(card, -2);
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 四聖獣),
                    |c, u, from| c.grant(u, kw(秩序の盾).from(from)),
                )
            })
            .on(Win, |c| {
                let beast = c.my_target().is_some_and(|u| c.is(u, 四聖獣));
                if beast && c.mine().field.len() < MAX_FIELD {
                    let deck = c.mine().deck;
                    let targets = c.only(&deck, |g, u| {
                        let i = g.info(u);
                        i.unit() && i.is(四聖獣) && i.cost <= 4
                    });
                    if let Some(unit) = c.random_one(&targets) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            })
            .usable(beast_in_deck)
            .on_self(Boot, bury_beast),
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
        // ブラック黄龍
        card("2-3-227")
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| {
                        c.dynamic_cost(u, Formula::TrashSpecies(四聖獣), from);
                        Ok(())
                    },
                )
            })
            .on_self(Drive, |c| {
                let trash = c.mine().trash;
                let beasts = c.only(&trash, |g, u| g.info(u).unit() && g.is(u, 四聖獣));
                let blank = MAX_FIELD - c.mine().field.len();
                for unit in c.random(&beasts, blank.min(4)) {
                    c.summon(unit)?;
                }
                c.make("1-3-215");
                Ok(())
            })
            .on(TurnStart, |c| {
                let gods = [
                    "ブラック青龍",
                    "ブラック朱雀",
                    "ブラック白虎",
                    "ブラック玄武",
                ];
                if c.my_turn() && gods.iter().all(|t| c.has_unit(t)) {
                    let targets = c.enemy_cards();
                    for card in c.random(&targets, 4) {
                        c.delete(card)?;
                    }
                }
                Ok(())
            }),
        // Chariot
        card("2-3-228")
            .usable(|g, me| {
                let field = &g.player(g.owner(me)).field;
                field.iter().any(|&u| u != me && g.is(u, 不死))
            })
            .on_self(Drive, |c| {
                if c.mine().purple >= 3 {
                    c.give(c.me, 貫通)?;
                }
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(Attack, |c| {
                let units = c.enemies(|g, u| g.active(u));
                if !units.is_empty() {
                    let index = (c.chance() * units.len() as f64) as usize;
                    c.damage(units[index], 8000.0)?;
                }
                Ok(())
            })
            .on_self(Boot, |c| {
                let me = c.me;
                for unit in c.allies(|g, u| u != me && g.is(u, 不死)) {
                    c.destroy(unit)?;
                }
                c.base_bp(me, -2000.0)?;
                c.activate(me, true);
                Ok(())
            }),
        // 魔界総統ガープ
        card("2-3-230")
            .on_self(Drive, |c| {
                let trash = c.mine().trash;
                let targets = c.only(&trash, |g, u| g.info(u).kind == Kind::Intercept);
                if !targets.is_empty() && c.mine().trigger.len() < MAX_TRIGGER {
                    let card = c.select(&targets)?;
                    c.relocate(card, Zone::Trigger)?;
                    c.raise(card, 2);
                }
                Ok(())
            })
            .on(Intercept, |c| {
                let mine = c.target_card().is_some_and(|u| c.is_mine(u));
                if mine && c.s.value >= 3.0 && c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.destroy(target)?;
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                if c.chance() < 0.3 {
                    c.draw_for(c.turn_player(), 3);
                    c.life(c.turn_player(), -1);
                }
                Ok(())
            }),
        // 私を怒らせるな
        card("2-3-240").react(
            Drive,
            |c| c.my_target().is_some() && c.mine().purple >= 3,
            |c| {
                let units = c.mine().field;
                if units.is_empty() {
                    return Ok(());
                }
                for unit in units {
                    c.bounce(unit, Zone::Hand)?;
                }
                let enemies = c.theirs().field;
                for unit in c.random(&enemies, units.len()) {
                    c.bounce(unit, Zone::Hand)?;
                }
                c.purple(c.own(), -3);
                Ok(())
            },
        ),
    ]
}
