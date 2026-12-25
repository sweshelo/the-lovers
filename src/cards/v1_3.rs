use super::prelude::*;

fn find_cost4(c: &mut Ctx) -> Flow {
    let deck = c.mine().deck;
    let targets = c.only(&deck, |g, u| g.info(u).unit() && g.info(u).cost == 4);
    match c.random_one(&targets) {
        Some(card) => c.relocate(card, Zone::Hand),
        None => Ok(()),
    }
}

pub fn cards() -> Vec<Def> {
    vec![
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
        // アガスティアの葉
        card("1-3-066").react(
            Drive,
            |c| c.by_me() && c.mine().field.len() < c.theirs().field.len(),
            |c| {
                c.cp(c.own(), 2);
                Ok(())
            },
        ),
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
