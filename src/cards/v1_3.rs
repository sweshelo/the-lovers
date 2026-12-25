use super::prelude::*;

fn find_cost4(c: &mut Ctx) -> Flow {
    let deck = c.mine().deck;
    let targets = c.only(&deck, |g, u| g.info(u).unit() && g.info(u).cost == 4);
    match c.random_one(&targets) {
        Some(card) => c.relocate(card, Zone::Hand),
        None => Ok(()),
    }
}

fn sincerity(c: &mut Ctx) -> Flow {
    if let Some(attacker) = c.my_target().filter(|&u| c.is(u, 侍)) {
        c.turn_bp(attacker, 1000.0)?;
    }
    Ok(())
}

fn holy_night(c: &mut Ctx, damage: f32) -> Flow {
    if c.theirs().trigger.is_empty() && c.can_pick(Opponents) {
        let target = c.pick(Opponents)?;
        c.damage(target, damage)?;
    }
    Ok(())
}

fn divine(i: &Info) -> bool {
    i.kind == Kind::Unit && i.cost <= 2 && i.color == YELLOW
}

/// 捨札にある自分のコスト 4 以下と相手のコスト 2 以下のユニット
fn mirror(c: &Ctx) -> [Cards; 2] {
    let units = |from: &Cards, cost| {
        c.only(from, |g, u| {
            g.info(u).kind == Kind::Unit && g.info(u).cost <= cost
        })
    };
    [units(&c.mine().trash, 4), units(&c.theirs().trash, 2)]
}

pub fn cards() -> Vec<Def> {
    vec![
        // 聖夜のメリィ
        card("1-3-006")
            .on_self(Drive, |c| holy_night(c, 3000.0))
            .on_self(Attack, |c| holy_night(c, 4000.0)),
        // 朱雀
        card("1-3-007")
            .on_self(Drive, |c| {
                if c.has_unit("ブラック朱雀") {
                    c.speed_move(c.me);
                }
                find_cost4(c)
            })
            .on_self(Attack, |c| {
                let beasts = c.count(c.own(), 四聖獣);
                c.turn_bp(c.me, beasts as f32 * 2000.0)?;
                Ok(())
            }),
        // 原初神ガイア
        card("1-3-009")
            .on_self(Drive, |c| {
                for unit in c.others() {
                    c.damage(unit, 7000.0)?;
                }
                Ok(())
            })
            .on(TurnStart, |c| {
                if c.my_turn() {
                    for unit in c.units() {
                        c.damage(unit, 3000.0)?;
                    }
                }
                Ok(())
            })
            .on_self(Break, |c| {
                for unit in c.units() {
                    c.damage(unit, 5000.0)?;
                }
                Ok(())
            }),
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
        // トリックメイジ
        card("1-3-014").on_self(Drive, |c| {
            if c.enemies(|g, u| !g.active(u)).is_empty() {
                Ok(())
            } else {
                c.salvage(|i| i.kind == Kind::Trigger)
            }
        }),
        // 白虎
        card("1-3-016")
            .on_self(Drive, |c| {
                let black = c.has_unit("ブラック白虎");
                find_cost4(c)?;
                if black {
                    c.fetch(|i| i.is(四聖獣))?;
                }
                Ok(())
            })
            .on_self(Block, |c| {
                let beasts = c.count(c.own(), 四聖獣);
                c.turn_bp(c.me, beasts as f32 * 2000.0)?;
                Ok(())
            }),
        // 現世のイザナギ
        card("1-3-018")
            .on(TurnStart, |c| {
                if !c.my_turn() {
                    for unit in c.enemies(|g, u| g.info(u).cost >= 3) {
                        c.activate(unit, false);
                    }
                } else if c.can_pick_if(OpponentsAny, |g, u| !g.active(u)) {
                    let target = c.pick_if(OpponentsAny, |g, u| !g.active(u))?;
                    c.delete(target)?;
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                for unit in c.theirs().field {
                    c.activate(unit, false);
                }
                Ok(())
            }),
        // マミーちゃん
        card("1-3-022")
            .on_self(Drive, |c| {
                let trash = c.mine().trash;
                if c.theirs().hand.len() <= 2 {
                    if let Some(card) = c.random_one(&trash) {
                        c.bounce(card, Zone::Hand)?;
                    }
                }
                Ok(())
            })
            .on_self(Break, |c| {
                if c.theirs().hand.len() <= 2 {
                    c.life(c.opp(), -1);
                }
                Ok(())
            }),
        // バンシー
        card("1-3-023")
            .on_self(Drive, |c| {
                c.fetch(|i| i.is(不死))?;
                Ok(())
            })
            .usable(|g, me| g.selectable(g.owner(me), OpponentsAny, |_, _| true))
            .on_self(Boot, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.destroy(c.me)?;
                    c.clock(target, 1)?;
                }
                Ok(())
            }),
        // キャプテン・キッド
        card("1-3-026")
            .on_self(Drive, |c| {
                if c.theirs().field.len() >= 3 {
                    c.speed_move(c.me);
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.can_pick_if(OpponentsAny, |g, u| g.bp(u) >= 7000.0) {
                    let target = c.pick_if(OpponentsAny, |g, u| g.bp(u) >= 7000.0)?;
                    c.destroy(target)?;
                }
                Ok(())
            }),
        // 大魔導士リーナ
        card("1-3-027")
            .on_self(Drive, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.destroy(target)?;
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                let undead = |g: &Game, u| g.is(u, 不死);
                let grown = |g: &Game, u| g.lv(u) >= 2;
                if c.can_pick_if(OwnsAny, undead) && c.can_pick_if(OpponentsAny, grown) {
                    let sacrifice = c.pick_if(OwnsAny, undead)?;
                    let target = c.pick_if(OpponentsAny, grown)?;
                    c.destroy(sacrifice)?;
                    c.destroy(target)?;
                }
                Ok(())
            })
            .on_self(Overclock, |c| c.revive(1)),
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
        // アリジゴック
        card("1-3-032").on_self(Battle, |c| {
            let rival = if c.target() == Some(c.me) {
                c.source()
            } else {
                c.target()
            };
            if let Some(rival) = rival.filter(|&u| c.state.on_field(u)) {
                c.base_bp(rival, -3000.0)?;
                c.destroy(c.me)?;
            }
            Ok(())
        }),
        // 軍神アテナ
        card("1-3-036")
            .on_self(Drive, |c| c.give(c.me, 秩序の盾))
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |_, _| true,
                    |c, u, from| c.field_bp(u, 2000.0, from),
                )?;
                c.mount(
                    1,
                    To::Owns,
                    |c, u| c.is(u, 英雄),
                    |c, u, from| c.grant(u, kw(不屈).from(from)),
                )
            })
            .on_self(Overclock, |c| {
                for unit in c.mine().field {
                    c.give(unit, 貫通)?;
                }
                Ok(())
            }),
        // 戦場の誓い
        card("1-3-041")
            .react(
                Drive,
                |c| c.my_target().is_some(),
                |c| {
                    c.fetch(|i| i.is(戦士))?;
                    Ok(())
                },
            )
            .react(
                Win,
                |c| c.my_target().is_some_and(|u| c.is(u, 戦士)),
                |c| c.fetch_two_colors(戦士),
            ),
        // 魔導士の館
        card("1-3-042")
            .react(
                Drive,
                |c| c.my_target().is_some(),
                |c| {
                    c.fetch(|i| i.is(魔導士))?;
                    Ok(())
                },
            )
            .react(
                Break,
                |c| c.my_target().is_some_and(|u| c.is(u, 魔導士)),
                |c| c.fetch_two_colors(魔導士),
            ),
        // 虹色のキャンバス
        card("1-3-043").react(
            Drive,
            |c| c.my_target().is_some_and(|u| c.state.on_field(u)),
            |c| {
                let Some(target) = c.target() else {
                    return Ok(());
                };
                let color = c.info(target).color;
                match color {
                    RED => c.give(target, 不屈)?,
                    YELLOW => c.give(target, 貫通)?,
                    BLUE => c.speed_move(target),
                    GREEN => c.give(target, 無我の境地)?,
                    PURPLE => c.grant(target, pass(3))?,
                    _ => {}
                }
                c.base_bp(target, 1000.0)?;
                if color == PURPLE {
                    c.purple(c.own(), 1);
                }
                Ok(())
            },
        ),
        // トリガー・コネクト
        card("1-3-046").react(
            Trigger,
            |c| {
                let trashed = |u| c.is_mine(u) && c.card(u).zone == Zone::Trash;
                c.target_card().is_some_and(trashed)
            },
            |c| match c.target_card() {
                Some(card) => c.relocate(card, Zone::Hand),
                None => Ok(()),
            },
        ),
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
        // 神札再生
        card("1-3-057").react(
            TurnStart,
            |c| c.by_me() && !c.mine().delete.is_empty(),
            |c| {
                let deleted = c.mine().delete;
                let card = c.select(&deleted)?;
                c.relocate(card, Zone::Hand)
            },
        ),
        // 神光の召喚術
        card("1-3-060").react(
            Attack,
            |c| !c.by_me() && c.room() > 0 && !c.my_trash(divine).is_empty(),
            |c| c.raise_dead(divine),
        ),
        // アムネシア
        card("1-3-061").react(
            Drive,
            |c| {
                c.target_card()
                    .is_some_and(|u| !c.is_mine(u) && c.state.on_field(u))
            },
            |c| {
                let Some(target) = c.target() else {
                    return Ok(());
                };
                if c.lv(c.me) == 1 {
                    c.grant(target, kw(沈黙).turn_end())?;
                } else {
                    c.give(target, 沈黙)?;
                }
                if c.lv(c.me) == 3 {
                    c.salvage(Info::unit)?;
                }
                Ok(())
            },
        ),
        // 久遠の秘術
        card("1-3-063").react(
            Drive,
            |c| c.by_me() && !c.mine().hand.is_empty(),
            |c| {
                let hand = c.mine().hand;
                let card = c.select(&hand)?;
                c.delete(card)?;
                for _ in 0..2 {
                    c.fetch(|i| i.kind == Kind::Intercept && i.color == BLUE)?;
                }
                Ok(())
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
        // バーンカウンター
        card("1-3-069").react(
            Damage,
            |c| c.source_card().is_some_and(|u| !c.is_mine(u)) && c.my_target().is_some(),
            |c| {
                for unit in c.mine().field {
                    c.turn_bp(unit, 10000.0)?;
                }
                c.draw(1);
                Ok(())
            },
        ),
        // 新緑の召喚術
        card("1-3-070").react(
            Attack,
            |c| {
                let small = |i: &Info| i.kind == Kind::Unit && i.cost <= 2 && i.color == GREEN;
                !c.by_me() && !c.my_trash(small).is_empty() && c.room() > 0
            },
            |c| c.raise_dead(|i| i.kind == Kind::Unit && i.cost <= 2 && i.color == GREEN),
        ),
        // 赤誠の沖田
        card("1-3-104")
            .on_self(Drive, |c| {
                let me = c.me;
                let trigger = c.theirs().trigger;
                if !c.allies(|g, u| u != me && g.is(u, 侍)).is_empty() {
                    if let Some(card) = c.random_one(&trigger) {
                        c.destroy(card)?;
                    }
                }
                Ok(())
            })
            .on_self(Attack, sincerity)
            .on(Attack, |c| {
                if c.target() == Some(c.me) {
                    Ok(())
                } else {
                    sincerity(c)
                }
            }),
        // フルーレティ
        card("1-3-105").on(PlayerAttack, |c| {
            let demons = c.my_trash(|i| i.kind == Kind::Unit && i.is(悪魔) && i.cost <= 5);
            if c.my_source().is_some() && c.room() > 0 {
                if let Some(unit) = c.random_one(&demons) {
                    c.summon(unit)?;
                }
            }
            Ok(())
        }),
        // グレイスウルフィン
        card("1-3-107")
            .on_self(Drive, |c| c.give(c.me, 加護))
            .on(Drive, |c| {
                let trash = c.theirs().trash;
                if c.their_target().is_some() {
                    for card in c.random(&trash, 3) {
                        c.delete(card)?;
                    }
                }
                Ok(())
            }),
        // タケミカヅチ
        card("1-3-110")
            .on_self(Drive, |c| {
                let me = c.me;
                if c.count(c.own(), 機械) >= 2 {
                    for unit in c.allies(|_, u| u != me) {
                        c.base_bp(unit, 2000.0)?;
                    }
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.count(c.own(), 機械) >= 3 && c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.bounce(target, Zone::Hand)?;
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                let machines = c.count(c.own(), 機械);
                if !c.my_turn() && machines > 0 && c.can_pick_if(OpponentsAny, |g, u| !g.active(u))
                {
                    let target = c.pick_if(OpponentsAny, |g, u| !g.active(u))?;
                    c.damage(target, machines as f32 * 2000.0)?;
                }
                Ok(())
            }),
        // リザードナイト
        card("1-3-116")
            .on(PlayerAttack, |c| {
                if c.on_me() && c.can_pick_if(Anyone, |g, u| g.lv(u) < 3) {
                    let target = c.pick_if(Anyone, |g, u| g.lv(u) < 3)?;
                    c.clock(target, 1)?;
                }
                Ok(())
            })
            .on(TurnStart, |c| {
                if !c.my_turn() {
                    for unit in c.allies(|g, u| g.is(u, 戦士)) {
                        c.base_bp(unit, 1000.0)?;
                    }
                }
                Ok(())
            })
            .on(Attack, |c| {
                let warrior = c.my_target().is_some_and(|u| c.is(u, 戦士));
                if warrior && c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.grant(target, kw(強制防御).turn_end())?;
                }
                Ok(())
            }),
        // 玄武
        card("1-3-119")
            .on_self(Drive, |c| {
                let deck = c.mine().deck;
                let found = deck
                    .iter()
                    .any(|&u| c.info(u).unit() && c.info(u).cost == 4);
                let blank = c.mine().hand.len() + (found as usize) < MAX_HAND;
                let black = c.has_unit("ブラック玄武");
                find_cost4(c)?;
                if black && blank {
                    let own = c.own();
                    if let Some(card) = c.g.draw(own) {
                        c.cost(card, -2);
                    }
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 四聖獣),
                    |c, u, from| c.grant(u, kw(不屈).from(from)),
                )
            }),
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
        // アンフェア・タックス
        card("1-3-121").react(
            TurnStart,
            |c| !c.my_turn() && c.theirs().hand.len() == 7,
            |c| c.discard_theirs(2),
        ),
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
        // ラッシュビートル
        card("1-3-201")
            .on_self(Drive, |c| {
                if c.can_pick(OwnsAny) {
                    let target = c.pick(OwnsAny)?;
                    c.give(target, 消滅効果耐性)?;
                }
                Ok(())
            })
            .on(TurnStart, |c| {
                if c.my_turn() && c.can_pick(OwnsAny) {
                    let target = c.pick(OwnsAny)?;
                    c.turn_bp(target, 1000.0)?;
                }
                Ok(())
            }),
        // アサルトガール
        card("1-3-202")
            .on_self(Drive, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.damage(target, 1000.0)?;
                }
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.can_pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2) {
                    let target = c.pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2)?;
                    c.grant(target, kw(防御禁止).turn_end())?;
                }
                Ok(())
            }),
        // 勇士ダルタニャン
        card("1-3-203")
            .on_self(Attack, |c| {
                c.turn_bp(c.me, 2000.0)?;
                Ok(())
            })
            .on_self(PlayerAttack, |c| c.clock(c.me, 1))
            .on_self(Overclock, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.give(target, 防御禁止)?;
                }
                Ok(())
            }),
        // 春忍の桃花
        card("1-3-204").on(Drive, |c| match c.my_target() {
            Some(target) if c.by_me() && target != c.me && c.is(target, 忍者) => {
                c.speed_move(target);
                c.destroy(c.me)
            }
            _ => Ok(()),
        }),
        // 狂神アレス
        card("1-3-208")
            .on_self(Attack, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.damage(target, 5000.0)?;
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                c.life(c.opp(), -1);
                Ok(())
            })
            .on_self(Drive, |c| {
                let field = c.theirs().field;
                for unit in c.random(&field, 2) {
                    c.give(unit, 防御禁止)?;
                }
                Ok(())
            }),
        // 片翼のエルフィード
        card("1-3-212")
            .on_self(Drive, |c| {
                let triggers = c.my_hand(|i| i.kind == Kind::Trigger);
                if let Some(card) = c.random_one(&triggers) {
                    c.destroy(card)?;
                    c.speed_move(c.me);
                }
                Ok(())
            })
            .on_self(Battle, |_| Err(Stop::Parried))
            .on_self(PlayerAttack, |c| {
                let me = c.me;
                if c.can_pick_if(OwnsAny, |_, u| u != me) {
                    let target = c.pick_if(OwnsAny, |_, u| u != me)?;
                    let hand = c.theirs().hand;
                    if !hand.is_empty() {
                        let card = c.select_n(c.opp(), &hand, 1)?[0];
                        c.destroy(card)?;
                    }
                    c.destroy(target)?;
                    c.draw(1);
                }
                Ok(())
            }),
        // 黄龍
        card("1-3-215")
            .on_self(Drive, |c| {
                let field = c.theirs().field;
                let beasts = c.count(c.own(), 四聖獣);
                for unit in c.random(&field, beasts) {
                    c.delete(unit)?;
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 四聖獣),
                    |c, u, from| c.grant(u, kw(加護).from(from)),
                )?;
                c.mount(
                    1,
                    To::Owns,
                    |c, u| c.is(u, 四聖獣),
                    |c, u, from| c.grant(u, kw(貫通).from(from)),
                )
            })
            .on(TurnStart, |c| {
                let gods = ["青龍", "朱雀", "白虎", "玄武"];
                if c.my_turn() && gods.iter().all(|t| c.has_unit(t)) {
                    c.life(c.opp(), -4);
                }
                Ok(())
            }),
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
        // 彼岸の玲花
        card("1-3-219").on(Break, |c| {
            if c.my_target().is_some_and(|u| c.is(u, 不死)) && c.can_pick(Opponents) {
                let target = c.pick(Opponents)?;
                c.give(target, 沈黙)?;
            }
            Ok(())
        }),
        // 磯風参式
        card("1-3-221")
            .on(Break, |c| {
                if c.my_target().is_some_and(|u| u != c.me && c.is(u, 侍)) {
                    c.fetch(|i| i.is(侍))?;
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| c.dynamic_bp(u, Formula::Allies(侍, 1000), from),
                )
            }),
        // 青龍
        card("1-3-222")
            .on_self(Drive, |c| {
                let black = c.has_unit("ブラック青龍");
                let found = c.my_deck(|i| i.unit() && i.cost == 4).len().min(1);
                let Player { hand, deck, .. } = *c.mine();
                find_cost4(c)?;
                if black && deck.len() - found >= 3 && hand.len() + found < MAX_HAND {
                    let mut top = c.mine().deck;
                    top.truncate(3);
                    let selected = c.select(&top)?;
                    for card in top {
                        if card == selected {
                            c.relocate(card, Zone::Hand)?;
                        } else {
                            c.destroy(card)?;
                        }
                    }
                }
                Ok(())
            })
            .on_self(Break, find_cost4),
        // アルシエル
        card("1-3-223")
            .on_self(Drive, |c| {
                let me = c.me;
                let undead = |g: &Game, u| u != me && g.is(u, 不死);
                if c.allies(undead).len() >= 2 {
                    for unit in c.pick_many(c.own(), OwnsAny, 2, undead)? {
                        c.delete(unit)?;
                    }
                    c.give(me, 不滅)?;
                }
                Ok(())
            })
            .on_self(Break, |c| {
                let units = c.my_trash(Info::unit);
                for card in c.random(&units, 2) {
                    c.relocate(card, Zone::Hand)?;
                }
                Ok(())
            })
            .on_self(Overclock, |c| c.give(c.me, 沈黙)),
        // 幽世のイザナミ
        card("1-3-224")
            .on_self(Drive, |c| {
                let targets = c.enemies(|g, u| g.lv(u) >= 3);
                for unit in targets {
                    c.destroy(unit)?;
                }
                c.life(c.opp(), -(targets.len().min(2) as i32));
                Ok(())
            })
            .on(Intercept, |c| {
                if c.target_card().is_some_and(|u| !c.is_mine(u)) {
                    c.salvage(Info::unit)?;
                }
                Ok(())
            }),
        // ブッシュファイター
        card("1-3-225")
            .on_self(Attack, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.grant(target, kw(強制防御).turn_end())?;
                }
                Ok(())
            })
            .on(TurnStart, |c| {
                if c.my_turn() {
                    c.base_bp(c.me, 1000.0)?;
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
        // ゴリデス
        card("1-3-227").on_self(Drive, |c| c.give(c.me, 貫通)),
        // ニードルアリゲーター
        card("1-3-231").on_self(Drive, |c| {
            c.cp(c.own(), 3);
            c.give(c.me, 固着)
        }),
        // ユグドラシル
        card("1-3-232")
            .on_self(Drive, |c| c.give(c.me, 固着))
            .on(TurnStart, |c| {
                if c.my_turn() {
                    c.base_bp(c.me, 2000.0)?;
                }
                Ok(())
            })
            .on_self(Win, |c| {
                c.cp(c.own(), 1);
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Opponents,
                    |c, u| c.info(u).cost <= 2,
                    |c, u, from| c.grant(u, kw(攻撃禁止).from(from)),
                )
            }),
        // 狂犬の採掘
        card("1-3-234").react(
            Drive,
            |c| c.by_me(),
            |c| {
                let deck = c.mine().deck;
                let targets = c.only(&deck, |g, u| {
                    g.info(u).kind == Kind::Intercept && g.info(u).cost >= 4
                });
                for card in c.random(&targets, 2) {
                    c.relocate(card, Zone::Hand)?;
                }
                Ok(())
            },
        ),
        // 雪解けの芽生え
        card("1-3-235").react(
            TurnEnd,
            |c| c.by_me() && c.mine().field.is_empty(),
            |c| {
                c.draw(2);
                c.cp(c.own(), 1);
                Ok(())
            },
        ),
        // 死神のランプ
        card("1-3-237")
            .react(
                ModifyCp,
                |c| {
                    let cause = match c.s.source {
                        Ref::Card(card) => Some(c.owner(card)),
                        Ref::Player(player) => Some(player),
                        Ref::None => None,
                    };
                    let opp = c.opp();
                    c.s.target == Ref::Player(opp) && cause == Some(opp) && c.s.value > 0.0
                },
                |c| {
                    c.cp(c.opp(), -4);
                    Ok(())
                },
            )
            .react(
                TurnStart,
                |c| c.by_me(),
                |c| {
                    c.draw(1);
                    Ok(())
                },
            ),
        // 強欲の代償
        card("1-3-239").react(
            Drive,
            |c| c.by_me(),
            |c| {
                let own = c.own();
                c.draw(2);
                c.g.modify_gauge(own, -100.0);
                c.life(own, -2);
                Ok(())
            },
        ),
        // 生命の矢
        card("1-3-246").react(
            Attack,
            |c| {
                !c.by_me()
                    && c.target_card()
                        .is_some_and(|u| !c.is_mine(u) && c.state.on_field(u))
            },
            |c| {
                if let Some(target) = c.target_card() {
                    c.destroy(target)?;
                }
                match c.lv(c.me) {
                    1 => c.life(c.opp(), 1),
                    3 => c.life(c.own(), 1),
                    _ => {}
                }
                Ok(())
            },
        ),
        // 冥護の領域
        card("1-3-258").react(
            TurnStart,
            |c| !c.mine().field.is_empty() && !c.my_turn(),
            |c| {
                for unit in c.mine().field {
                    c.grant(unit, kw(破壊効果耐性).turn_end())?;
                }
                Ok(())
            },
        ),
        // 甘露なる苦汁
        card("1-3-262").react(
            Handes,
            |c| {
                let mine = c.source_card().is_some_and(|u| c.is_mine(u));
                mine && c.target_card().is_some_and(|u| !c.is_mine(u))
            },
            |c| {
                c.cp(c.own(), 1);
                Ok(())
            },
        ),
        // 鏡合わせの祈り
        card("1-3-263").react(
            Drive,
            |c| {
                let [mine, theirs] = mirror(c);
                let space = c.state.players.iter().all(|p| p.field.len() < MAX_FIELD);
                c.by_me() && space && !mine.is_empty() && !theirs.is_empty()
            },
            |c| {
                for units in mirror(c) {
                    if let Some(unit) = c.random_one(&units) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            },
        ),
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
