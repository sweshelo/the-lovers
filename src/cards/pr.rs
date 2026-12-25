use super::prelude::*;

fn crimson_shot(c: &mut Ctx) -> Flow {
    if c.can_pick(OpponentsAny) {
        let target = c.pick(OpponentsAny)?;
        c.damage(target, 3000.0)?;
    }
    Ok(())
}

/// 生徒会長マコの「魔校マニフェスト」によるダメージ
const MANIFESTO: u8 = 203;

fn replace_magick(c: &mut Ctx) -> Flow {
    let hand = c.mine().hand;
    if c.by_me() && !hand.is_empty() && c.target().is_some_and(|u| c.is(u, 魔導士)) {
        let card = c.select(&hand)?;
        c.destroy(card)?;
        c.draw(1);
        c.purple(c.own(), 1);
    }
    Ok(())
}

fn silver_wheel(c: &mut Ctx) -> Flow {
    let both = [Owns, Opponents].map(|who| (who, c.can_pick(who)));
    let mut targets = Cards::default();
    for (who, able) in both {
        if able {
            targets.push(c.pick(who)?);
        }
    }
    for unit in targets {
        c.delete(unit)?;
    }
    Ok(())
}

fn hundred_hands(c: &mut Ctx) -> Flow {
    for _ in 0..8 {
        let field = c.theirs().field;
        if let Some(unit) = c.random_one(&field) {
            c.damage(unit, 1000.0)?;
        }
    }
    Ok(())
}

/// BP が基本 BP を下回っているユニット
fn weakened(g: &Game, unit: u8) -> bool {
    g.card(unit).bp > g.bp(unit)
}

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
        // 阿修羅百式
        card("PR-005")
            .on_self(Drive, hundred_hands)
            .on(
                TurnEnd,
                |c| if c.by_me() { hundred_hands(c) } else { Ok(()) },
            ),
        // 冥界の門
        card("PR-009")
            .react(
                Drive,
                |c| c.my_target().is_some(),
                |c| {
                    c.fetch(|i| i.is(不死))?;
                    Ok(())
                },
            )
            .react(
                Break,
                |c| {
                    c.my_target().is_some_and(|u| c.is(u, 不死))
                        && !c.my_trash(Info::unit).is_empty()
                },
                |c| c.salvage(Info::unit),
            ),
        // 忘れられし地下書庫
        card("PR-011").react(
            TurnEnd,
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
        // 生徒会長マコ
        card("PR-013")
            .on_self(Drive, |c| {
                if c.can_pick_if(OpponentsAny, |g, u| g.info(u).color != RED) {
                    let target = c.pick_if(OpponentsAny, |g, u| g.info(u).color != RED)?;
                    c.marked_damage(target, 4000.0, MANIFESTO)?;
                }
                Ok(())
            })
            .on(Break, |c| {
                let mine = c.source_card() == Some(c.me);
                let marked = c.their_target().is_some_and(|u| c.marked(u, MANIFESTO));
                if mine && marked && c.mine().trigger.len() < MAX_TRIGGER {
                    let cards = c.my_deck(|i| i.kind == Kind::Intercept && i.color == RED);
                    if let Some(card) = c.random_one(&cards) {
                        c.relocate(card, Zone::Trigger)?;
                    }
                }
                Ok(())
            }),
        // ブラックバニー
        card("PR-016").on(ClockUp, |c| {
            if let Some(target) = c.my_target() {
                c.base_bp(target, 2000.0)?;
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
        // 密偵
        card("PR-018").react(
            Attack,
            |c| c.my_target().is_some_and(|u| c.is(u, 忍者)),
            |c| match c.target() {
                Some(attacker) => c.grant(attacker, pass(0).turn_end()),
                None => Ok(()),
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
        // 巫女の護り手
        card("PR-026").react(
            Break,
            |c| {
                let dancer = c.my_target().is_some_and(|u| c.is(u, 舞姫));
                !c.my_turn() && dancer && c.broken_by_effect()
            },
            |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.destroy(target)?;
                }
                Ok(())
            },
        ),
        // 魔導の書
        card("PR-027").react(
            Drive,
            |c| c.target().is_some_and(|u| c.is(u, 魔導士)) && !c.theirs().field.is_empty(),
            |c| {
                for unit in c.theirs().field {
                    c.damage(unit, c.count(c.own(), 魔導士) as f32 * 1000.0)?;
                }
                Ok(())
            },
        ),
        // 暴虐のネビロス
        card("PR-028")
            .on_self(Drive, |c| {
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(Attack, |c| {
                for unit in c.theirs().field {
                    c.damage(unit, 3000.0)?;
                }
                Ok(())
            }),
        // 闇ずきんちゃん
        card("PR-030")
            .on_self(Drive, |c| c.give(c.me, 沈黙))
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, _| c.mine().hand.len() <= 2,
                    |c, u, from| c.field_bp(u, 4000.0, from),
                )?;
                c.mount(
                    1,
                    To::Opponents,
                    |c, _| c.mine().hand.len() <= 1,
                    |c, u, from| c.field_bp(u, -1000.0, from),
                )?;
                c.mount(
                    2,
                    To::Me,
                    |c, _| c.mine().hand.is_empty(),
                    |c, u, from| c.grant(u, kw(不滅).from(from)),
                )
            }),
        // 風忍月影
        card("PR-031")
            .on_self(PlayerAttack, |c| {
                if c.lv(c.me) <= 2 {
                    c.clock(c.me, 1)?;
                    c.draw(1);
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.lv(u) >= 3,
                    |c, u, from| c.grant(u, kw(貫通).from(from)),
                )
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
        // ゴールドクラウン
        card("PR-042").on_self(Drive, |c| {
            for unit in c.enemies(|g, u| g.info(u).cost >= 3) {
                c.activate(unit, false);
            }
            Ok(())
        }),
        // アルカナジェネレーター
        card("PR-045").react(
            TurnStart,
            |c| !c.by_me(),
            |c| {
                let own = c.own();
                c.g.modify_gauge(own, 20.0);
                Ok(())
            },
        ),
        // 因果応報
        card("PR-052").react(
            TurnStart,
            |c| c.by_me() && c.mine().field.is_empty(),
            |c| {
                c.life(c.opp(), -2);
                Ok(())
            },
        ),
        // アリアンロッド
        card("PR-054")
            .on_self(Drive, silver_wheel)
            .on(Drive, |c| {
                if c.my_target().is_some_and(|u| u != c.me) {
                    silver_wheel(c)
                } else {
                    Ok(())
                }
            })
            .on_self(Event::Delete, |c| {
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.delete(target)?;
                }
                Ok(())
            }),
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
        // 三日天下
        card("PR-058").react(
            Drive,
            |c| c.by_me(),
            |c| {
                for unit in c.mine().field {
                    c.base_bp(unit, 3000.0)?;
                    c.give(unit, 呪縛)?;
                }
                Ok(())
            },
        ),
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
        // グラスホッパーBLACK
        card("PR-063")
            .on_self(Drive, |c| {
                c.give(c.me, 貫通)?;
                c.give(c.me, 消滅効果耐性)
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| c.dynamic_bp(u, Formula::EitherX1000(昆虫, 悪魔), from),
                )
            }),
        // ヘブンズリリー
        card("PR-064").on_self(Drive, |c| {
            if c.can_pick(Opponents) {
                let target = c.pick(Opponents)?;
                c.give(target, 呪縛)?;
            }
            Ok(())
        }),
        // 冥府剣士ライマル
        card("PR-065")
            .on_self(Drive, |c| {
                let units = c.only(&c.mine().delete, |g, u| g.info(u).kind == Kind::Unit);
                if let Some(unit) = c.random_one(&units) {
                    c.summon(unit)?;
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                let deleted = c.mine().delete;
                if c.by_me() {
                    for card in c.random(&deleted, 3) {
                        c.destroy(card)?;
                    }
                }
                Ok(())
            })
            .on_self(Break, |c| {
                let units = c.my_trash(|i| i.kind == Kind::Unit && i.cost <= 2);
                if !matches!(c.s.cause, Cause::Battle | Cause::System) {
                    if let Some(unit) = c.random_one(&units) {
                        c.summon(unit)?;
                    }
                }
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
        // おおきくなるよ！
        card("PR-078")
            .react(
                Drive,
                |c| {
                    c.my_target()
                        .is_some_and(|u| c.state.on_field(u) && c.info(u).color == RED)
                },
                |c| {
                    if let Some(target) = c.target() {
                        c.speed_move(target);
                    }
                    Ok(())
                },
            )
            .react(
                Battle,
                |c| c.my_source().is_some_and(|u| c.state.on_field(u)),
                |c| {
                    if let Some(attacker) = c.source() {
                        c.turn_bp(attacker, 2000.0)?;
                    }
                    Ok(())
                },
            ),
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
        // アリエル
        card("PR-084")
            .on(TurnEnd, |c| {
                if c.my_turn() {
                    Ok(())
                } else {
                    c.clock(c.me, 1)
                }
            })
            .on_self(ClockUp, |c| {
                let field = c.theirs().field;
                match c.random_one(&field) {
                    Some(unit) => c.bounce(unit, Zone::Deck),
                    None => Ok(()),
                }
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
        // 熱帯のフラミン
        card("PR-091").on(Drive, |c| {
            let costly = c.their_target().is_some_and(|u| c.info(u).cost >= 2);
            let damage = c.count(c.own(), 天使) as f32 * 1000.0;
            if costly && damage > 0.0 && c.can_pick(Opponents) {
                let target = c.pick(Opponents)?;
                c.damage(target, damage)?;
            }
            Ok(())
        }),
        // 義賊五右衛門
        card("PR-092")
            .on_self(Drive, |c| {
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(Attack, |c| {
                for unit in c.others() {
                    c.activate(unit, false);
                }
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                if c.lv(c.me) <= 2 {
                    c.clock(c.me, 1)?;
                    let cards = c.my_deck(|i| i.kind == Kind::Trigger);
                    if let Some(card) = c.random_one(&cards) {
                        c.relocate(card, Zone::Trigger)?;
                    }
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                for card in c.theirs().trigger {
                    c.relocate(card, Zone::Deck)?;
                }
                Ok(())
            }),
        // 微笑の占い師
        card("PR-102").react(
            Drive,
            |c| c.by_me() && c.mine().trigger.len() + c.theirs().trigger.len() >= 5,
            |c| {
                let trigger = c.theirs().trigger;
                for card in c.random(&trigger, 2) {
                    c.destroy(card)?;
                }
                Ok(())
            },
        ),
        // 傾国の美女・貂蝉
        card("PR-105").react(
            TurnEnd,
            |c| !c.by_me(),
            |c| {
                c.life(c.opp(), -1);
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
        // ホーリーサイクロン
        card("PR-113").react(
            Attack,
            |c| {
                let cost = if c.by_me() { 4 } else { 3 };
                !c.enemies(|g, u| g.info(u).cost >= cost).is_empty()
            },
            |c| {
                let cost = if c.by_me() { 4 } else { 3 };
                for unit in c.enemies(|g, u| g.info(u).cost >= cost) {
                    c.activate(unit, false);
                }
                Ok(())
            },
        ),
        // 憂国のヤマトタケル
        card("PR-116")
            .on_self(Drive, |c| {
                for card in c.mine().hand {
                    c.destroy(card)?;
                }
                c.give(c.me, 消滅効果耐性)?;
                c.speed_move(c.me);
                Ok(())
            })
            .hand(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| {
                        c.dynamic_cost(u, Formula::Hand, from);
                        Ok(())
                    },
                )
            })
            .on_self(PlayerAttack, |c| {
                if c.choose(c.own(), true, true)? == 1 {
                    c.life(c.own(), -1);
                    c.life(c.opp(), -1);
                } else {
                    let [a, b] = [0, 1].map(|p| c.player(p).hand);
                    for card in a.into_iter().chain(b) {
                        c.destroy(card)?;
                    }
                    c.draw_for(0, 3);
                    c.draw_for(1, 3);
                }
                Ok(())
            }),
        // 滅王アレキサンダー
        card("PR-127")
            .on_self(Drive, |c| {
                let theirs = c.theirs().field;
                for unit in c.mine().field.into_iter().chain(theirs) {
                    if unit != c.me {
                        c.give(unit, 沈黙)?;
                    }
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                let hand = c.mine().hand;
                if !hand.is_empty() {
                    let card = c.select(&hand)?;
                    c.destroy(card)?;
                }
                Ok(())
            }),
        // 鳳凰
        card("PR-132").on_self(Drive, |c| {
            for unit in c.enemies(|g, u| g.has(u, 秩序の盾)) {
                c.destroy(unit)?;
            }
            c.speed_move(c.me);
            Ok(())
        }),
        // 救世の天草
        card("PR-133").on_self(Overclock, |c| {
            for unit in c.mine().field {
                c.activate(unit, true);
            }
            Ok(())
        }),
        // 残響のアレグリア
        card("PR-134")
            .usable(|g, me| {
                let field = &g.player(g.owner(me)).field;
                field.iter().any(|&u| u != me && g.is(u, 道化師))
            })
            .on_self(Boot, |c| {
                let me = c.me;
                let clown = |g: &Game, u| u != me && g.is(u, 道化師);
                if !c.allies(clown).is_empty() {
                    c.destroy(me)?;
                    let target = c.pick_if(OwnsAny, clown)?;
                    c.activate(target, true);
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                let resting = !c.enemies(|g, u| !g.active(u)).is_empty();
                if c.my_turn() && resting && c.can_pick(Owns) {
                    let target = c.pick(Owns)?;
                    c.activate(target, true);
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
        // 魔王・信長
        card("PR-151")
            .on_self(Drive, |c| {
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.damage(target, 1000.0)?;
                }
                c.turn_bp(c.me, 2000.0)?;
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                if !c.has(c.me, 貫通) {
                    c.give(c.me, 貫通)?;
                    c.activate(c.me, true);
                }
                Ok(())
            }),
        // アラクネ
        card("PR-153").on_self(Drive, |c| {
            if c.can_pick_if(OpponentsAny, |g, u| g.bp(u) > g.card(u).bp) {
                let target = c.pick_if(OpponentsAny, |g, u| g.bp(u) > g.card(u).bp)?;
                c.destroy(target)?;
            }
            Ok(())
        }),
        // ギルティソーサラー
        card("PR-155")
            .on_self(Drive, replace_magick)
            .on(Drive, |c| {
                if c.target_card() == Some(c.me) {
                    Ok(())
                } else {
                    replace_magick(c)
                }
            }),
        // エレクトリックファング
        card("PR-158").react(
            Attack,
            |c| c.by_me() && !c.theirs().field.is_empty(),
            |c| {
                let field = c.theirs().field;
                for unit in field {
                    c.activate(unit, false);
                }
                c.life(c.own(), -(field.len() as i32));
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
        // 銀の神殿
        card("PR-164").react(
            TurnStart,
            |c| !c.by_me(),
            |c| {
                for player in [c.own(), c.opp()] {
                    for _ in 0..2 {
                        c.fetch_for(player, |i| {
                            matches!(i.kind, Kind::Intercept | Kind::Trigger)
                        })?;
                    }
                }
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
        // マジョルカ
        card("PR-167").on_self(Drive, |c| {
            let me = c.me;
            let able = c.can_pick_if(OwnsAny, |_, u| u != me);
            if c.choose(c.own(), true, able)? == 2 {
                let target = c.pick_if(OwnsAny, |_, u| u != me)?;
                c.give(target, 加護)?;
                c.destroy(me)?;
            }
            Ok(())
        }),
        // グラスホッパーTHREE
        card("PR-168").on_self(Break, |c| {
            if c.can_pick(Opponents) {
                let target = c.pick(Opponents)?;
                c.g.death_counter(target, 1);
            }
            Ok(())
        }),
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
        // キャロムショットレディ
        card("PR-176")
            .usable(|g, _| g.state.players.iter().all(|p| !p.field.is_empty()))
            .on_self(Boot, |c| {
                if c.can_pick(Owns) && c.can_pick(Opponents) {
                    for unit in [c.pick(Owns)?, c.pick(Opponents)?] {
                        c.damage(unit, 1000.0)?;
                    }
                }
                Ok(())
            })
            .on_self(Drive, |c| {
                let units = c.my_hand(Info::unit);
                match c.choose(c.own(), !units.is_empty(), c.can_pick(Owns))? {
                    1 => {
                        let card = c.select(&units)?;
                        c.clock(card, 1)
                    }
                    2 => {
                        let target = c.pick(Owns)?;
                        c.clock(target, 1)
                    }
                    _ => Ok(()),
                }
            }),
        // アリジゴック改
        card("PR-177")
            .on(TurnEnd, |c| {
                if c.room() > 0 && c.my_turn() {
                    c.copy(c.me)?;
                }
                Ok(())
            })
            .on_self(Drive, |c| c.give(c.me, 加護)),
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
        // レイディアントドラゴン
        card("PR-180")
            .on(Intercept, |c| {
                if c.by_me() {
                    c.base_bp(c.me, 2000.0)?;
                }
                Ok(())
            })
            .usable(|g, me| {
                let Player { hand, trash, .. } = g.player(g.owner(me));
                hand.len() < MAX_HAND && trash.iter().any(|&u| g.info(u).kind == Kind::Intercept)
            })
            .on_self(Boot, |c| {
                c.base_bp(c.me, -3000.0)?;
                c.salvage(|i| i.kind == Kind::Intercept)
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
        // 魔香のアネモネ
        card("PR-199").on_self(Drive, |c| {
            let me = c.me;
            let units = c.units();
            let targets = c.only(&units, |_, u| u != me);
            let lost = 2 * MAX_LIFE - c.mine().life - c.theirs().life;
            for _ in 0..lost {
                if let Some(unit) = c.random_one(&targets) {
                    c.damage(unit, 2000.0)?;
                }
            }
            Ok(())
        }),
        // 御使いのテレサ
        card("PR-200").on_self(Drive, |c| {
            for card in c.theirs().hand {
                c.clock(card, -2)?;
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
        // 黒女神パールヴァティー
        card("PR-203")
            .on_self(Drive, |c| c.inject(c.opp(), "＜ウィルス・蝕＞"))
            .on(TurnEnd, |c| {
                let cards = c.my_deck(|i| i.kind == Kind::Intercept);
                let ready = c.by_me() && c.mine().hand.len() < MAX_HAND && c.mine().purple >= 3;
                if ready {
                    if let Some(card) = c.random_one(&cards) {
                        c.relocate(card, Zone::Hand)?;
                        c.raise(card, 1);
                        c.purple(c.own(), -1);
                    }
                }
                Ok(())
            }),
        // 纏わりつく炎蛇
        card("PR-204").react(
            Attack,
            |c| c.by_me() && c.can_pick_if(OpponentsAny, weakened),
            |c| {
                let target = c.pick_if(OpponentsAny, weakened)?;
                c.destroy(target)
            },
        ),
        // モノクローム
        card("PR-205").react(
            Drive,
            |c| {
                let bounce = c.mine().cp >= 1 && c.can_pick(Opponents);
                c.my_target().is_some() && (bounce || c.can_pick(Owns))
            },
            |c| {
                let bounce = c.mine().cp >= 1 && c.can_pick(Opponents);
                match c.choose(c.own(), bounce, c.can_pick(Owns))? {
                    1 => {
                        let target = c.pick(Opponents)?;
                        c.cp(c.own(), -1);
                        c.bounce(target, Zone::Hand)
                    }
                    2 => {
                        let target = c.pick(Owns)?;
                        c.give(target, 沈黙効果耐性)
                    }
                    _ => Ok(()),
                }
            },
        ),
        // 憎しみの藁人形
        card("PR-206").react(
            Break,
            |c| c.can_pick_if(OpponentsAny, |g, u| c.lv(c.me) >= 2 || g.lv(u) >= 2),
            |c| {
                let level = c.lv(c.me);
                let target = c.pick_if(OpponentsAny, |g, u| level >= 2 || g.lv(u) >= 2)?;
                c.destroy(target)?;
                if level == 3 {
                    c.life(c.opp(), -1);
                }
                Ok(())
            },
        ),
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
        // オーバーチュア
        card("PR-208").react(
            Drive,
            |c| c.my_target().is_some(),
            |c| {
                let rise = if c.lv(c.me) == 3 { 2 } else { 1 };
                for card in c.my_hand(|i| matches!(i.kind, Kind::Trigger | Kind::Intercept)) {
                    c.raise(card, rise);
                }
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
        // 紅蓮少女ミコト
        card("PR-218")
            .on_self(Drive, |c| {
                let trigger = c.theirs().trigger;
                if let Some(card) = c.random_one(&trigger) {
                    c.destroy(card)?;
                    crimson_shot(c)?;
                }
                Ok(())
            })
            .on(Lost, |c| {
                let by_mine = c.source_card().is_some_and(|u| u != c.me && c.is_mine(u));
                if by_mine && c.target_card().is_some_and(|u| !c.is_mine(u)) {
                    crimson_shot(c)?;
                }
                Ok(())
            }),
        // 骸忍のキリカ
        card("PR-219")
            .in_trash(TurnEnd, |c| {
                let ready = c.my_trash(|i| i.is(忍者)).len() >= 7 && c.room() > 0;
                if !c.by_me() && ready {
                    c.summon(c.me)?;
                }
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.g.death_counter(target, 1);
                }
                c.delete(c.me)
            }),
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
        // 円卓の使者
        card("PR-226").react(
            TurnStart,
            |c| !c.allies(|g, u| g.has(u, 神託)).is_empty(),
            |c| {
                for unit in c.allies(|g, u| g.has(u, 神託)) {
                    c.turn_bp(unit, 3000.0)?;
                    for keyword in [加護, 破壊効果耐性, 沈黙効果耐性] {
                        c.grant(unit, kw(keyword).turn_end())?;
                    }
                }
                Ok(())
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
        // 海精の悪戯
        card("PR-232").react(
            Drive,
            |c| c.can_pick_if(Anyone, |g, u| g.lv(u) != 2),
            |c| {
                let low = c.can_pick_if(Anyone, |g, u| g.lv(u) == 1);
                let high = c.can_pick_if(Anyone, |g, u| g.lv(u) == 3);
                match c.choose(c.own(), low, high)? {
                    1 => {
                        let target = c.pick_if(Anyone, |g, u| g.lv(u) == 1)?;
                        c.clock(target, 1)
                    }
                    2 => {
                        let target = c.pick_if(Anyone, |g, u| g.lv(u) == 3)?;
                        c.clock(target, -1)
                    }
                    _ => Ok(()),
                }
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
        // イービルアイズ
        card("PR-235").react(
            Drive,
            |c| {
                c.my_target().is_some_and(|u| {
                    let info = c.info(u);
                    info.kind == Kind::Advanced && info.cost >= 4 && info.color == BLUE
                })
            },
            |c| {
                let able = c.can_pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2);
                if c.choose(c.own(), true, able)? == 2 {
                    let target = c.pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2)?;
                    return c.destroy(target);
                }
                let blue = c.my_deck(|i| i.color == BLUE);
                let room = MAX_TRIGGER - c.mine().trigger.len();
                for card in c.random(&blue, room.min(2)) {
                    c.relocate(card, Zone::Trigger)?;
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
        // 望まぬ争い
        card("PR-239").react(
            Battle,
            |c| {
                [c.source(), c.target()]
                    .iter()
                    .flatten()
                    .any(|&u| c.state.on_field(u))
            },
            |c| {
                for unit in [c.target(), c.source()].into_iter().flatten() {
                    c.g.death_counter(unit, 1);
                    c.give(unit, 不滅)?;
                }
                Ok(())
            },
        ),
        // 誰がために道化は嗤う
        card("PR-241").react(
            TurnStart,
            |c| c.my_turn() && !c.mine().hand.is_empty(),
            |c| {
                let hand = c.mine().hand;
                if !hand.is_empty() {
                    let card = c.select(&hand)?;
                    c.cost(card, -1);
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
        // 時の妖精フォロン
        card("PR-243").react(
            TurnStart,
            |c| !c.by_me(),
            |c| {
                for card in c.theirs().hand {
                    if c.info(card).unit() && c.info(card).cost <= 2 {
                        c.g.ban(card, Delta::new(Mod::Banned, 0.0).turn_end());
                    }
                }
                let own = c.own();
                c.g.modify_gauge(own, -20.0);
                c.cp(own, 2);
                c.fetch(|i| i.kind == Kind::Trigger)?;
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
