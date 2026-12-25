use super::prelude::*;

fn nephthys(c: &mut Ctx) -> Flow {
    c.fetch(|i| i.kind == Kind::Advanced)?;
    c.purple(c.own(), 1);
    Ok(())
}

fn call_kung_fu(c: &mut Ctx) -> Flow {
    c.call("クンフーマスター")
}

fn toughen(c: &mut Ctx, unit: u8) -> Flow {
    c.grant(unit, kw(破壊効果耐性).turn_end())?;
    c.base_bp(unit, 1000.0)?;
    Ok(())
}

/// 捨札にある、同じ種族でコストが同じか低いユニット
fn kindred(c: &Ctx, unit: u8) -> Cards {
    let Info { cost, species, .. } = *c.info(unit);
    c.my_trash(|i| i.kind == Kind::Unit && i.cost <= cost && i.species & species != 0)
}

fn tiger(c: &mut Ctx) -> Flow {
    let me = c.me;
    if !c.allies(|g, u| u != me && g.is(u, 侍)).is_empty() && c.can_pick(Opponents) {
        let target = c.pick(Opponents)?;
        c.damage(target, 6000.0)?;
    }
    Ok(())
}

/// 自分のターンにまだユニットを出していなければ、手札のその属性のユニットのコスト -1
fn first_unit_discount(c: &mut Ctx, color: u8) -> Flow {
    let first = c.my_turn() && !c.did(true, Info::body);
    c.mount(
        0,
        To::OwnsHand,
        |c, u| first && c.info(u).color == color && c.info(u).body(),
        |c, u, from| {
            c.field_cost(u, -1, from);
            Ok(())
        },
    )
}

pub fn cards() -> Vec<Def> {
    vec![
        // 猛虎・信玄
        card("2-1-003")
            .on_self(Drive, tiger)
            .on_self(Attack, tiger)
            .on_self(Break, tiger),
        // 太陽神ラー
        card("2-1-005").on_self(Drive, |c| {
            if c.can_pick(Opponents) {
                let target = c.pick(Opponents)?;
                let units = c.player(c.owner(target)).field.len();
                c.damage(target, units as f32 * 2000.0)?;
            }
            Ok(())
        }),
        // ヤタガラス
        card("2-1-006")
            .on_self(Drive, |c| c.give(c.me, 加護))
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 神獣),
                    |c, u, from| c.field_bp(u, 1000.0, from),
                )
            }),
        // 光速のカプリコーン
        card("2-1-007")
            .on_self(Drive, |c| {
                let hand = c.mine().hand;
                if !hand.is_empty() {
                    let card = c.select(&hand)?;
                    c.delete(card)?;
                    c.fetch(|i| i.kind == Kind::Trigger)?;
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                if c.can_pick(Owns) {
                    let target = c.pick(Owns)?;
                    c.base_bp(target, 2000.0)?;
                    c.give(target, 加護)?;
                }
                Ok(())
            }),
        // テンプルアーチャー
        card("2-1-008").on_self(Drive, |c| {
            let me = c.me;
            if c.can_pick_if(OwnsAny, |g, u| g.is(u, 戦士) && u != me) {
                let target = c.pick_if(OwnsAny, |g, u| g.is(u, 戦士) && u != me)?;
                c.activate(target, true);
            }
            Ok(())
        }),
        // レモンガール
        card("2-1-009")
            .field(|c| {
                c.mount(
                    0,
                    To::OwnsHand,
                    |c, u| {
                        let info = c.info(u);
                        info.color == YELLOW
                            && info.body()
                            && c.my_turn()
                            && !c.did(true, |i| i.body())
                    },
                    |c, u, from| {
                        c.field_cost(u, -1, from);
                        Ok(())
                    },
                )
            })
            .on_self(Drive, |c| {
                if c.can_pick(OpponentsAny) {
                    let count = if c.lv(c.me) >= 2 { 2 } else { 1 };
                    for target in c.pick_n(OpponentsAny, count)? {
                        c.activate(target, false);
                    }
                }
                Ok(())
            }),
        // 天上剣士イズナ
        card("2-1-010")
            .on_self(Drive, |c| {
                let trigger = c.theirs().trigger;
                if !trigger.is_empty() {
                    let card = c.select(&trigger)?;
                    c.relocate(card, Zone::Deck)?;
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 天使),
                    |c, u, from| c.grant(u, kw(破壊効果耐性).from(from)),
                )?;
                c.mount(
                    1,
                    To::Owns,
                    |c, u| c.is(u, 天使),
                    |c, u, from| c.grant(u, pass(3).from(from)),
                )
            })
            .on_self(PlayerAttack, |c| {
                if c.s.target == Ref::Player(c.opp()) {
                    c.life(c.own(), 1);
                }
                Ok(())
            }),
        // 雪娘セツカ
        card("2-1-013")
            .on_self(Drive, |c| {
                if !c.mine().deck.is_empty() {
                    let card = c.search()?;
                    c.destroy(card)?;
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                let trash = c.mine().trash;
                if !trash.is_empty() {
                    let card = c.select(&trash)?;
                    c.relocate(card, Zone::Hand)?;
                }
                Ok(())
            }),
        // ブルーベリーガール
        card("2-1-014")
            .field(|c| first_unit_discount(c, BLUE))
            .on_self(Drive, |c| {
                let level = if c.lv(c.me) >= 2 { 2 } else { 3 };
                if c.can_pick_if(OpponentsAny, |g, u| g.lv(u) >= level) {
                    let target = c.pick_if(OpponentsAny, |g, u| g.lv(u) >= level)?;
                    c.destroy(target)?;
                }
                Ok(())
            }),
        // 邪龍アポピス
        card("2-1-015")
            .on_self(Drive, |c| {
                let me = c.me;
                let units = c.allies(|_, u| u != me);
                let Player { trash, deck, .. } = *c.mine();
                if trash.is_empty() || c.mine().field.len() < 2 || deck.len() <= 10 {
                    return Ok(());
                }
                for &card in &deck[..deck.len() - 10] {
                    c.destroy(card)?;
                }
                for unit in units {
                    c.destroy(unit)?;
                }
                if !units.is_empty() && c.mine().hand.len() < MAX_HAND {
                    let trash = c.mine().trash;
                    for card in c.random(&trash, units.len()) {
                        if c.mine().hand.len() < MAX_HAND {
                            c.relocate(card, Zone::Hand)?;
                        }
                    }
                }
                Ok(())
            })
            .on(Break, |c| {
                if c.my_target().is_some() && c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.give(target, 沈黙)?;
                    c.g.death_counter(target, 1);
                }
                Ok(())
            }),
        // ドリルマナティ
        card("2-1-017").on_self(Drive, |c| {
            let each = if c.lv(c.me) >= 2 { 2000.0 } else { 1000.0 };
            let units = c.theirs().field.len();
            c.base_bp(c.me, units as f32 * each)?;
            Ok(())
        }),
        // メロンガール
        card("2-1-019")
            .field(|c| first_unit_discount(c, GREEN))
            .on_self(Drive, |c| {
                let hand = c.mine().hand;
                let first = c.lv(c.me) == 1;
                if first && !hand.is_empty() {
                    let card = c.select(&hand)?;
                    c.destroy(card)?;
                }
                if !first || !hand.is_empty() {
                    c.draw(1);
                }
                Ok(())
            }),
        // 万物神アトゥム
        card("2-1-020")
            .on_self(Drive, |c| {
                c.give(c.me, 貫通)?;
                let field = c.theirs().field;
                for unit in c.random(&field, 2) {
                    c.grant(unit, kw(攻撃禁止).turn_end().owners_turn())?;
                    c.cp(c.own(), c.info(unit).cost.min(7));
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |_, _| true,
                    |c, u, from| c.dynamic_bp(u, Formula::FieldX500, from),
                )
            }),
        // ダーク・ホーロー
        card("2-1-022")
            .on_self(Attack, |c| {
                c.fetch(|i| i.kind == Kind::Intercept)?;
                Ok(())
            })
            .on_self(Break, |c| {
                c.fetch(|i| i.is(魔導士))?;
                Ok(())
            }),
        // 隠秘のスコーピオ
        card("2-1-023")
            .on_self(Drive, |c| {
                if c.room() > 0 && c.can_pick_if(OwnsAny, |g, u| g.is(u, 忍者)) {
                    let target = c.pick_if(OwnsAny, |g, u| g.is(u, 忍者))?;
                    c.copy(target)?;
                }
                Ok(())
            })
            .on(Break, |c| {
                if c.my_target().is_some_and(|u| u != c.me && c.is(u, 忍者)) {
                    c.purple(c.own(), 1);
                }
                Ok(())
            }),
        // グレープガール
        card("2-1-025")
            .field(|c| first_unit_discount(c, PURPLE))
            .on_self(Drive, |c| {
                let amount = if c.lv(c.me) >= 2 { 2 } else { 1 };
                c.purple(c.own(), amount);
                Ok(())
            }),
        // 豊麗神イシス
        card("2-1-026")
            .on_self(Drive, |c| {
                let cheap = c.can_pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2);
                if c.mine().purple >= 3 && c.mine().field.len() < MAX_FIELD && cheap {
                    let target = c.pick_if(OpponentsAny, |g, u| g.info(u).cost <= 2)?;
                    c.copy(target)?;
                    c.delete(target)?;
                }
                Ok(())
            })
            .on(Intercept, |c| {
                let hand = c.mine().hand;
                if c.by_me() && !hand.is_empty() {
                    let card = c.select(&hand)?;
                    c.destroy(card)?;
                    c.draw(1);
                    c.grant(c.me, kw(沈黙).turn_end())?;
                }
                Ok(())
            }),
        // ダウジング
        card("2-1-027").react(
            Drive,
            |c| c.by_me() && !c.mine().hand.is_empty(),
            |c| {
                let hand = c.mine().hand;
                if let Some(card) = c.random_one(&hand) {
                    c.destroy(card)?;
                }
                c.draw(2);
                Ok(())
            },
        ),
        // 忍びの里
        card("2-1-030").react(
            Drive,
            |c| {
                let fits =
                    |u| !c.is(u, 忍者) || c.room() > 0 && c.is_mine(u) && c.state.on_field(u);
                c.by_me() && c.target().is_some_and(fits)
            },
            |c| {
                let Some(target) = c.target() else {
                    return Ok(());
                };
                if c.is(target, 忍者) {
                    c.copy(target)?;
                    c.bounce(target, Zone::Hand)
                } else {
                    c.fetch(|i| i.is(忍者))?;
                    Ok(())
                }
            },
        ),
        // レトロゲーム
        card("2-1-031").react(
            Attack,
            |c| {
                let small = |i: &Info| i.kind == Kind::Unit && i.cost <= 1;
                !c.by_me() && c.room() > 0 && !c.my_trash(small).is_empty()
            },
            |c| c.raise_dead(|i| i.kind == Kind::Unit && i.cost <= 1),
        ),
        // 再起への第一歩
        card("2-1-032").react(
            TurnStart,
            |c| c.by_me() && c.mine().field.is_empty(),
            |c| {
                c.draw(2);
                let extra = c.lv(c.me) as i32 - 1;
                if extra > 0 {
                    c.cp(c.own(), extra);
                }
                Ok(())
            },
        ),
        // アイヴィーバインド
        card("2-1-050").react(
            Drive,
            |c| c.their_target().is_some(),
            |c| {
                if let Some(target) = c.target() {
                    c.base_bp(target, c.info(target).cost as f32 * -1500.0)?;
                }
                Ok(())
            },
        ),
        // 最後の一葉
        card("2-1-051").react(
            Drive,
            |c| matches!(c.s.target, Ref::Card(u) if c.is_mine(u)),
            |c| {
                let count = if c.mine().deck.len() >= 2 { 1 } else { 2 };
                c.draw(count);
                Ok(())
            },
        ),
        // クンフーマスター
        card("2-1-054")
            .react(TurnEnd, |c| !c.by_me() && c.room() > 0, call_kung_fu)
            .react(Attack, |c| !c.by_me() && c.room() > 0, call_kung_fu),
        // オーバードーズ
        card("2-1-056").react(
            Battle,
            |c| c.my_fighter().is_some_and(|u| c.state.on_field(u)),
            |c| {
                if let Some(own) = c.my_fighter() {
                    let purple = c.mine().purple as f32;
                    c.turn_bp(own, purple * 4000.0)?;
                    c.base_bp(own, purple * -2000.0)?;
                }
                Ok(())
            },
        ),
        // 改造人機フランケンR
        card("2-1-060")
            .react(
                TurnEnd,
                |c| !c.by_me() && c.room() > 0,
                |c| c.call("改造人機フランケンR"),
            )
            .react(
                Attack,
                |c| !c.by_me() && c.room() > 0,
                |c| c.call("改造人機フランケンR"),
            ),
        // 戦線のヘカテー
        card("2-1-103").on(Drive, |c| {
            if c.their_target().is_some() && c.can_pick(Owns) && c.can_pick(Opponents) {
                let targets = [c.pick(Owns)?, c.pick(Opponents)?];
                for unit in targets {
                    c.damage(unit, 1000.0)?;
                }
            }
            Ok(())
        }),
        // ピヨビルダー
        card("2-1-106")
            .on_self(Drive, |c| {
                c.fetch(|i| i.is(巨人))?;
                toughen(c, c.me)
            })
            .on(Drive, |c| match c.my_target() {
                Some(target)
                    if target != c.me && c.state.on_field(target) && c.is(target, 巨人) =>
                {
                    toughen(c, target)
                }
                _ => Ok(()),
            }),
        // 人参畑のミミ
        card("2-1-107")
            .on_self(Drive, |c| {
                if c.choose(c.opp(), true, true)? == 1 {
                    let field = c.mine().field;
                    if let Some(target) = c.random_one(&field) {
                        c.give(target, 加護)?;
                        c.give(target, 破壊効果耐性)?;
                    }
                } else {
                    for _ in 0..2 {
                        c.fetch(|i| i.kind == Kind::Trigger)?;
                    }
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 天使),
                    |c, u, from| c.field_bp(u, 1000.0, from),
                )
            }),
        // ファラオ
        card("2-1-108")
            .field(|c| {
                c.mount(
                    0,
                    To::OpponentsTrigger,
                    |c, u| c.info(u).kind == Kind::Trigger,
                    |c, u, from| {
                        c.g.ban(u, Delta::new(Mod::Banned, 0.0).from(from));
                        Ok(())
                    },
                )
            })
            .on_self(Block, |c| {
                c.turn_bp(c.me, 2000.0)?;
                Ok(())
            }),
        // 銀弾のエクソシスト
        card("2-1-109")
            .on_self(Drive, |c| {
                let able = c.can_pick(Opponents) && !c.mine().hand.is_empty();
                if c.choose(c.own(), true, able)? == 2 {
                    let Player { hand, field, .. } = *c.mine();
                    if let Some(card) = c.random_one(&hand) {
                        c.delete(card)?;
                    }
                    if let Some(unit) = c.random_one(&field) {
                        c.bounce(unit, Zone::Hand)?;
                    }
                    let target = c.pick(Opponents)?;
                    c.delete(target)?;
                }
                Ok(())
            })
            .on(Trigger, |c| {
                let deleted = c.mine().delete;
                if !c.target_card().is_some_and(|u| c.is_mine(u)) {
                    if let Some(card) = c.random_one(&deleted) {
                        c.relocate(card, Zone::Hand)?;
                    }
                }
                Ok(())
            }),
        // 光翼神ホルス
        card("2-1-110")
            .on_self(Drive, |c| {
                c.grant(c.me, pass(3))?;
                c.speed_move(c.me);
                c.g.attack(c.me)
            })
            .on_self(Overclock, |c| {
                let strongest = c.strongest(&c.theirs().field);
                match c.random_one(&strongest) {
                    Some(unit) => c.delete(unit),
                    None => Ok(()),
                }
            }),
        // フジツボの父
        card("2-1-111").on_self(Drive, |c| {
            let trash = c.mine().trash;
            let machines = c.only(&trash, |g, u| g.is(u, 機械));
            if c.choose(c.own(), !machines.is_empty(), true)? == 1 {
                for card in c.random(&machines, 2) {
                    c.relocate(card, Zone::Hand)?;
                }
            } else {
                let deck = c.mine().deck;
                for card in c.random(&deck, 3) {
                    c.destroy(card)?;
                }
                c.fetch(|i| i.kind == Kind::Intercept)?;
            }
            Ok(())
        }),
        // 魔導教師レイナ
        card("2-1-112").on_self(Drive, |c| {
            let targets = c.enemies(|g, u| g.bp(u) > g.card(u).bp);
            let hand = c.mine().hand;
            if !hand.is_empty() && !targets.is_empty() && c.choose(c.own(), true, true)? == 2 {
                for card in c.random(&hand, 2) {
                    c.destroy(card)?;
                }
                for unit in targets {
                    c.destroy(unit)?;
                }
            }
            Ok(())
        }),
        // 傀儡士エド
        card("2-1-113")
            .on_self(Drive, |c| {
                let mages = c.my_trash(|i| i.kind == Kind::Unit && i.cost <= 3 && i.is(魔導士));
                let able = c.room() > 0 && !mages.is_empty();
                if c.choose(c.own(), able, true)? == 1 {
                    if let Some(unit) = c.random_one(&mages) {
                        c.summon(unit)?;
                    }
                    Ok(())
                } else {
                    c.clock(c.me, 2)
                }
            })
            .on(TurnEnd, |c| {
                let growing = c.allies(|g, u| g.lv(u) <= 2);
                match c.random_one(&growing) {
                    Some(target) if c.by_me() => c.clock(target, 2),
                    _ => Ok(()),
                }
            }),
        // 書神トト
        card("2-1-114")
            .on_self(Drive, thoth)
            .on_self(Break, thoth)
            .on(TurnEnd, |c| {
                if c.my_turn() {
                    let deleted = c.mine().delete;
                    if let Some(card) = c.random_one(&deleted) {
                        c.relocate(card, Zone::Trash)?;
                    }
                }
                Ok(())
            }),
        // 冥界神オシリス
        card("2-1-115")
            .on_self(Drive, |c| {
                let trash = c.mine().trash;
                let targets = c.only(&trash, |g, u| {
                    let i = g.info(u);
                    i.kind == Kind::Unit && i.color == BLUE && i.cost <= 7
                });
                if c.mine().field.len() < MAX_FIELD && !targets.is_empty() {
                    let target = c.select(&targets)?;
                    if c.summon(target)? {
                        c.clock(target, 2)?;
                    }
                }
                Ok(())
            })
            .on_self(Break, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.g.death_counter(target, 1);
                }
                Ok(())
            }),
        // 魔宮のアクエリアス
        card("2-1-117").on_self(Drive, |c| {
            if c.choose(c.own(), true, c.mine().cp >= 2)? == 2 {
                c.cp(c.own(), -2);
                c.draw(2);
            }
            Ok(())
        }),
        // 日輪刀のハヅキ
        card("2-1-119")
            .on_self(Drive, |c| {
                c.fetch(|i| i.is(戦士))?;
                let target = c.pick_if(OwnsAny, |g, u| g.is(u, 戦士))?;
                c.give(target, 秩序の盾)
            })
            .on(Drive, |c| {
                if let Some(target) = c.my_target().filter(|&u| u != c.me && c.is(u, 戦士)) {
                    c.base_bp(target, 1000.0)?;
                }
                Ok(())
            }),
        // 星輝神ヌト
        card("2-1-120")
            .field(|c| {
                // TS 版では 2 つの効果の識別名が同じなので、番号も同じにする
                c.mount(
                    0,
                    To::OwnsHand,
                    |c, u| c.is(u, 戦士),
                    |c, u, from| {
                        c.field_cost(u, -1, from);
                        Ok(())
                    },
                )?;
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 戦士),
                    |c, u, from| c.dynamic_bp(u, Formula::Allies(戦士, 500), from),
                )
            })
            .on(Drive, |c| {
                if let Some(target) = c.my_target() {
                    if c.is(target, 戦士) {
                        c.speed_move(target);
                    }
                }
                Ok(())
            })
            .on(PlayerAttack, |c| match c.my_source() {
                Some(source) => c.clock(source, 1),
                None => Ok(()),
            }),
        // ネフティス
        card("2-1-125")
            .on_self(Drive, |c| {
                c.purple(c.own(), 1);
                Ok(())
            })
            .on_self(Break, nephthys)
            .on_self(Event::Delete, nephthys),
        // 海賊王女シャーロッテ
        card("2-1-126")
            .on_self(Drive, |c| {
                let second = c.mine().purple >= 3;
                let (own, opp) = (c.own(), c.opp());
                if c.choose(own, true, second)? == 1 {
                    c.purple(own, 1);
                } else {
                    c.g.modify_gauge(own, 40.0);
                    c.g.modify_gauge(opp, -10.0);
                    c.purple(own, -3);
                }
                Ok(())
            })
            .on(PlayerAttack, |c| {
                if c.my_source().is_some() {
                    let own = c.own();
                    c.g.modify_gauge(own, 5.0);
                }
                Ok(())
            })
            .on(Joker, |c| {
                if c.target_card().is_some_and(|u| c.is_mine(u)) {
                    c.speed_move(c.me);
                    for unit in c.mine().field {
                        c.base_bp(unit, 2000.0)?;
                    }
                }
                Ok(())
            }),
        // パーフェクトテリトリー
        card("2-1-130").react(
            TurnStart,
            |c| c.can_pick(Owns) && !c.my_turn() && c.mine().field.len() <= 2,
            |c| {
                let target = c.pick(Owns)?;
                for keyword in [
                    破壊効果耐性,
                    消滅効果耐性,
                    不滅,
                    防御禁止,
                    固着,
                    加護,
                    沈黙効果耐性,
                ] {
                    c.grant(target, kw(keyword).turn_end())?;
                }
                Ok(())
            },
        ),
        // エクストリーム・サモン
        card("2-1-134").react(
            Drive,
            |c| {
                c.my_target()
                    .is_some_and(|u| c.info(u).kind != Kind::Advanced)
            },
            |c| {
                if let Some(target) = c.target() {
                    let same = |g: &Game, u| g.card(u).catalog == g.card(target).catalog;
                    let [trash, deck] =
                        [c.mine().trash, c.mine().deck].map(|from| c.only(&from, same));
                    let units: Cards = trash.into_iter().chain(deck).collect();
                    for unit in c.random(&units, c.room().min(4)) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            },
        ),
        // 二面性
        card("2-1-141").react(
            Drive,
            |c| c.room() > 0 && c.my_target().is_some_and(|u| !kindred(c, u).is_empty()),
            |c| {
                if let Some(driven) = c.target() {
                    let units = kindred(c, driven);
                    if let Some(unit) = c.random_one(&units) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            },
        ),
    ]
}

/// 【沈黙】を持つ敵ユニットを破壊する
fn thoth(c: &mut Ctx) -> Flow {
    if c.can_pick_if(OpponentsAny, |g, u| g.has(u, 沈黙)) {
        let target = c.pick_if(OpponentsAny, |g, u| g.has(u, 沈黙))?;
        c.destroy(target)?;
    }
    Ok(())
}
