use super::prelude::*;

/// レベル 3 になった味方がいれば、敵を 1 体選んでダメージを与える
fn over_flare(c: &mut Ctx, raised: u8) -> Flow {
    if c.lv(raised) == 3 && c.can_pick(Opponents) {
        let target = c.pick(Opponents)?;
        c.damage(target, 4000.0)?;
    }
    Ok(())
}

/// 敵が 1 体なら 10000、2 体以上ならランダムな 2 体に 5000 ダメージ
pub fn bubub(c: &mut Ctx) -> Flow {
    let field = c.theirs().field;
    if let [only] = field[..] {
        c.damage(only, 10000.0)?;
    } else {
        for unit in c.random(&field, 2) {
            c.damage(unit, 5000.0)?;
        }
    }
    Ok(())
}

fn gloom_forest(c: &mut Ctx) -> Flow {
    if let Some(target) = c.target() {
        c.cp(c.owner(target), -2);
    }
    Ok(())
}

fn genesis(c: &mut Ctx) -> Flow {
    let theirs = c.theirs().field;
    for unit in c.mine().field.into_iter().chain(theirs) {
        c.delete(unit)?;
    }
    Ok(())
}

fn weaklings(c: &Ctx) -> Cards {
    let limit = if c.lv(c.me) >= 3 { 2 } else { 1 };
    c.only(&c.units(), |g, u| g.info(u).cost <= limit)
}

fn scales(c: &mut Ctx) -> Flow {
    if c.my_target().is_some_and(|u| c.is(u, 昆虫)) && c.can_pick(Opponents) {
        let target = c.pick(Opponents)?;
        c.damage(target, 2000.0)?;
    }
    Ok(())
}

fn trample(c: &mut Ctx) -> Flow {
    if c.can_pick(OpponentsAny) {
        let target = c.pick(OpponentsAny)?;
        c.damage(target, 2000.0)?;
    }
    Ok(())
}

fn nurture(c: &mut Ctx, color: u8) -> Flow {
    if c.by_me() && c.can_pick_if(OwnsAny, |g, u| g.info(u).color == color) {
        let target = c.pick_if(OwnsAny, |g, u| g.info(u).color == color)?;
        c.clock(target, 1)?;
    }
    Ok(())
}

pub fn cards() -> Vec<Def> {
    vec![
        // ナイトメアシープ
        card("1-2-001").on(TurnStart, |c| nurture(c, RED)),
        // パピヨンガール
        card("1-2-002")
            .on_self(Drive, scales)
            .on(Drive, |c| {
                if c.target() == Some(c.me) {
                    Ok(())
                } else {
                    scales(c)
                }
            })
            .on_self(Break, scales)
            .on(Break, |c| {
                if c.target() == Some(c.me) {
                    Ok(())
                } else {
                    scales(c)
                }
            }),
        // 炎の魔導師ヒトミ
        card("1-2-003")
            .on(Attack, |c| match c.my_target() {
                Some(target) => c.clock(target, 1),
                None => Ok(()),
            })
            .on(ClockUp, |c| match c.my_target() {
                Some(target) if target != c.me => over_flare(c, target),
                _ => Ok(()),
            })
            .on_self(ClockUp, |c| {
                for unit in c.enemies(|g, u| g.lv(u) == 3) {
                    c.damage(unit, 5000.0)?;
                }
                over_flare(c, c.me)
            }),
        // スターフィッシュガール
        card("1-2-004").on_self(Overclock, |c| {
            if c.can_pick(Opponents) {
                for unit in c.pick_n(Opponents, 2)? {
                    c.damage(unit, 5000.0)?;
                }
            }
            Ok(())
        }),
        // アーミーアント
        card("1-2-005").field(|c| {
            c.mount(
                0,
                To::Me,
                |_, _| true,
                |c, u, from| c.dynamic_bp(u, Formula::Allies(昆虫, 2000), from),
            )
        }),
        // 石川五右衛門
        card("1-2-006")
            .on_self(Drive, |c| {
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                for unit in c.units() {
                    c.clock(unit, 2)?;
                }
                Ok(())
            }),
        // 狂気の黒騎士
        card("1-2-007").on_self(Attack, |c| {
            c.base_bp(c.me, c.mine().trash.len() as f32 * 500.0)?;
            Ok(())
        }),
        // 蠅魔王ベルゼブブ
        card("1-2-010").on_self(Drive, bubub).on_self(Attack, |c| {
            let insect = c.can_pick_if(OwnsAny, |g, u| g.is(u, 昆虫));
            let enemy = c.can_pick(OpponentsAny);
            let demons = c.count(c.own(), 悪魔);
            c.turn_bp(c.me, demons as f32 * 2000.0)?;
            if insect {
                let sacrifice = c.pick_if(OwnsAny, |g, u| g.is(u, 昆虫))?;
                if enemy {
                    let target = c.pick(OpponentsAny)?;
                    c.damage(target, 5000.0)?;
                }
                c.destroy(sacrifice)?;
            }
            Ok(())
        }),
        // 献身のフェリア
        card("1-2-011")
            .on_self(Drive, |c| {
                c.speed_move(c.me);
                Ok(())
            })
            .on_self(Overclock, |c| {
                let me = c.me;
                for unit in c.allies(|g, u| u != me && g.info(u).color == RED) {
                    c.speed_move(unit);
                }
                Ok(())
            }),
        // 道化師リカ
        card("1-2-012")
            .on(PlayerAttack, |c| {
                if c.on_me() && c.can_pick_if(Anyone, |g, u| g.lv(u) < 3) {
                    let target = c.pick_if(Anyone, |g, u| g.lv(u) < 3)?;
                    c.clock(target, 1)?;
                }
                Ok(())
            })
            .on_self(ClockUp, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.damage(target, 5000.0)?;
                }
                Ok(())
            }),
        // 絶望の天魔アザゼル
        card("1-2-014")
            .on_self(Drive, |c| {
                let trigger = c.theirs().trigger;
                if !trigger.is_empty() {
                    for card in c.random(&trigger, 2) {
                        c.destroy(card)?;
                    }
                } else if c.mine().trigger.len() < MAX_TRIGGER {
                    let intercepts = c.my_deck(|i| i.kind == Kind::Intercept);
                    if let Some(card) = c.random_one(&intercepts) {
                        c.relocate(card, Zone::Trigger)?;
                    }
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                let allies = c.allies(|g, u| g.lv(u) >= 2);
                for unit in c.enemies(|g, u| g.lv(u) >= 2) {
                    c.damage(unit, 6000.0)?;
                }
                for unit in allies {
                    c.speed_move(unit);
                }
                Ok(())
            }),
        // 神人ヤマトタケル
        card("1-2-016").field(|c| {
            c.mount(
                0,
                To::Me,
                |_, _| true,
                |c, u, from| c.dynamic_bp(u, Formula::Allies(神, 4000), from),
            )
        }),
        // フラン・ブラン
        card("1-2-019")
            .on(PlayerAttack, |c| {
                if c.on_me() && c.can_pick_if(Anyone, |g, u| g.lv(u) < 3) {
                    let target = c.pick_if(Anyone, |g, u| g.lv(u) < 3)?;
                    c.clock(target, 1)?;
                }
                Ok(())
            })
            .on_self(ClockUp, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.activate(target, false);
                }
                Ok(())
            }),
        // アフロディーテ
        card("1-2-020").field(|c| {
            c.mount(
                0,
                To::Owns,
                |c, u| c.lv(u) == 1,
                |c, u, from| c.grant(u, kw(加護).from(from)),
            )
        }),
        // プロメテウス
        card("1-2-021")
            .on_self(Attack, |c| {
                c.life(c.own(), -1);
                Ok(())
            })
            .on_self(Block, |c| {
                c.life(c.own(), -1);
                Ok(())
            })
            .on(TurnEnd, |c| {
                if c.my_turn() && c.lv(c.me) > 1 {
                    c.clock(c.me, -1)
                } else {
                    Ok(())
                }
            })
            .on_self(ClockUp, |c| {
                if c.lv(c.me) == 3 {
                    for unit in c.theirs().field {
                        c.delete(unit)?;
                    }
                    c.destroy(c.me)?;
                }
                Ok(())
            }),
        // 聖吹の精シルフ
        card("1-2-023")
            .on(Drive, |c| {
                let evolved = |u: u8| !c.is_mine(u) && c.info(u).kind == Kind::Advanced;
                if c.target().is_some_and(evolved) {
                    for unit in c.theirs().field {
                        c.activate(unit, false);
                    }
                }
                Ok(())
            })
            .on(PlayerAttack, |c| {
                let attacked = c.source().is_some_and(|u| !c.is_mine(u));
                if attacked && c.can_pick_if(OpponentsAny, |g, u| g.lv(u) >= 2) {
                    let target = c.pick_if(OpponentsAny, |g, u| g.lv(u) >= 2)?;
                    c.bounce(target, Zone::Hand)?;
                }
                Ok(())
            }),
        // 光神・アマテラス
        card("1-2-024")
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, u| c.lv(u) == 1,
                    |c, u, from| c.grant(u, kw(加護).from(from)),
                )
            })
            .on(PlayerAttack, |c| {
                if let Some(attacker) = c.source().filter(|&u| !c.is_mine(u) && c.on_me()) {
                    let growing = c.lv(c.me) < 3;
                    if c.state.on_field(attacker) {
                        c.delete(attacker)?;
                    }
                    if growing {
                        c.clock(c.me, 1)?;
                    }
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                if c.my_turn() && c.lv(c.me) == 1 {
                    let mut targets = Cards::default();
                    for (who, able) in [Owns, Opponents].map(|who| (who, c.can_pick(who))) {
                        if able {
                            targets.push(c.pick(who)?);
                        }
                    }
                    for unit in targets {
                        c.delete(unit)?;
                    }
                }
                Ok(())
            })
            .on_self(ClockUp, |c| {
                if c.lv(c.me) == 3 {
                    for unit in c.mine().field {
                        c.give(unit, 加護)?;
                    }
                    c.life(c.own(), 2);
                }
                Ok(())
            }),
        // マネキーニャ
        card("1-2-025").on(TurnEnd, |c| {
            if c.my_turn() {
                for unit in c.allies(|g, u| g.info(u).color == YELLOW) {
                    c.clock(unit, -2)?;
                }
            }
            Ok(())
        }),
        // 雷鳴のエメルダ
        card("1-2-026")
            .on(PlayerAttack, |c| {
                if c.on_me() && c.can_pick_if(Anyone, |g, u| g.lv(u) < 3) {
                    let target = c.pick_if(Anyone, |g, u| g.lv(u) < 3)?;
                    c.clock(target, 1)?;
                }
                Ok(())
            })
            .on_self(ClockUp, |c| {
                let theirs = c.theirs().field;
                let field = c.mine().field.into_iter().chain(theirs);
                let resting: Cards = field.filter(|&u| !c.active(u)).collect();
                for unit in resting {
                    c.damage(unit, 3000.0)?;
                }
                Ok(())
            }),
        // 断罪のメフィスト
        card("1-2-028").on_self(Drive, |c| {
            let (mine, theirs) = (c.mine().field.len(), c.theirs().field.len());
            if mine > 1 || theirs > 0 {
                for unit in c.others() {
                    c.delete(unit)?;
                }
                c.life(c.own(), if theirs >= 3 { -5 } else { -3 });
            }
            Ok(())
        }),
        // イエティ
        card("1-2-030").on(Break, |c| {
            if let Some(broken) = c.my_target() {
                if c.can_pick_if(Anyone, |_, u| u != broken) {
                    let target = c.pick_if(Anyone, |_, u| u != broken)?;
                    c.turn_bp(target, 3000.0)?;
                }
            }
            Ok(())
        }),
        // サイクロプス
        card("1-2-032")
            .on_self(Drive, |c| {
                c.activate(c.me, false);
                c.give(c.me, 呪縛)
            })
            .on(TurnStart, |c| {
                if c.my_turn() {
                    c.activate(c.me, false);
                }
                Ok(())
            })
            .on(Handes, |c| {
                let by_mine = c.source_card().is_some_and(|u| c.is_mine(u));
                if by_mine && c.target_card().is_some_and(|u| !c.is_mine(u)) && !c.active(c.me) {
                    c.activate(c.me, true);
                }
                Ok(())
            }),
        // 魅惑のテレス
        card("1-2-034")
            .on(TurnEnd, |c| {
                if !c.my_turn() {
                    let theirs = c.theirs().field;
                    for unit in c.mine().field.into_iter().chain(theirs) {
                        if c.lv(unit) >= 2 {
                            c.destroy(unit)?;
                        }
                    }
                }
                Ok(())
            })
            .on_self(Break, |c| {
                let trigger = c.theirs().trigger;
                match c.random_one(&trigger) {
                    Some(card) => c.destroy(card),
                    None => Ok(()),
                }
            }),
        // タナトス
        card("1-2-035")
            .on(Break, |c| {
                let undead = c.my_target().is_some_and(|u| u != c.me && c.is(u, 不死));
                if undead && c.lv(c.me) < 3 {
                    c.clock(c.me, 1)?;
                }
                Ok(())
            })
            .on_self(ClockUp, |c| c.discard_theirs(1)),
        // 海鳴の精ウンディーネ
        card("1-2-036")
            .on(Drive, |c| {
                if c.their_target()
                    .is_some_and(|u| c.info(u).kind == Kind::Advanced)
                {
                    c.life(c.opp(), -2);
                }
                Ok(())
            })
            .on(PlayerAttack, |c| {
                let attacked = c.source().is_some_and(|u| !c.is_mine(u));
                let trash = c.mine().trash;
                if attacked && !trash.is_empty() {
                    let index = (c.chance() * trash.len() as f64) as usize;
                    c.relocate(trash[index], Zone::Hand)?;
                }
                Ok(())
            }),
        // 海王ポセイドン
        card("1-2-037")
            .on_self(Drive, |c| {
                let trash = c.mine().trash;
                for card in c.random(&trash, 2) {
                    c.relocate(card, Zone::Hand)?;
                }
                Ok(())
            })
            .on(Attack, |c| {
                let trigger = c.mine().trigger;
                if let Some(attacker) = c.their_target().filter(|&u| c.state.on_field(u)) {
                    if let Some(card) = c.random_one(&trigger) {
                        c.destroy(card)?;
                        c.destroy(attacker)?;
                    }
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                let Player { deck, trigger, .. } = *c.mine();
                if c.my_turn() && trigger.len() < MAX_TRIGGER {
                    if let Some(card) = c.random_one(&deck) {
                        c.relocate(card, Zone::Trigger)?;
                    }
                }
                Ok(())
            }),
        // ヴォジャノーイ
        card("1-2-038")
            .on(
                TurnStart,
                |c| if c.by_me() { c.clock(c.me, 1) } else { Ok(()) },
            )
            .on_self(Overclock, |c| {
                if c.can_pick(Opponents) {
                    for unit in c.pick_n(Opponents, 2)? {
                        c.clock(unit, 1)?;
                    }
                }
                c.destroy(c.me)
            }),
        // 闇法師弁慶
        card("1-2-040").on_self(Battle, |c| {
            let rivals = [c.source(), c.target()].into_iter().flatten();
            let rival = rivals.into_iter().find(|&u| !c.is_mine(u));
            let outmatched = rival.is_some_and(|u| c.bp(u) > c.bp(c.me));
            let theirs = c.theirs().trigger;
            for card in c.mine().trigger.into_iter().chain(theirs) {
                c.destroy(card)?;
            }
            if outmatched {
                c.grant(c.me, kw(不滅).turn_end())?;
                c.base_bp(c.me, -2000.0)?;
            }
            Ok(())
        }),
        // ロキ
        card("1-2-041")
            .on_self(Drive, |c| {
                c.fetch(|i| i.kind == Kind::Intercept)?;
                Ok(())
            })
            .on_self(Overclock, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.destroy(target)?;
                }
                Ok(())
            }),
        // キジムナー
        card("1-2-043").on(TurnStart, |c| nurture(c, GREEN)),
        // クシナダヒメ
        card("1-2-044")
            .on(PlayerAttack, |c| {
                if c.on_me() && c.can_pick_if(Anyone, |g, u| g.lv(u) < 3) {
                    let target = c.pick_if(Anyone, |g, u| g.lv(u) < 3)?;
                    c.clock(target, 1)?;
                }
                Ok(())
            })
            .on_self(ClockUp, |c| {
                c.draw(1);
                Ok(())
            }),
        // ミノタンク
        card("1-2-045").on_self(Drive, |c| {
            let insects = c.my_deck(|i| i.unit() && i.is(昆虫));
            let count = if c.count(c.own(), 昆虫) >= 4 { 2 } else { 1 };
            for card in c.random(&insects, count) {
                c.relocate(card, Zone::Hand)?;
            }
            Ok(())
        }),
        // モロク
        card("1-2-046").on_self(Drive, |c| {
            if c.mine().life >= 4 {
                c.destroy(c.me)?;
            }
            Ok(())
        }),
        // ギザルゴン
        card("1-2-047")
            .on(Drive, |c| {
                let insect = c.my_target().is_some_and(|u| u != c.me && c.is(u, 昆虫));
                if insect && c.lv(c.me) < 3 {
                    c.clock(c.me, 1)?;
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                for unit in c.allies(|g, u| g.is(u, 昆虫)) {
                    c.base_bp(unit, 1000.0)?;
                }
                Ok(())
            }),
        // デーメーテール
        card("1-2-049").field(|c| {
            let shield = |c: &mut Ctx, u, from| c.grant(u, kw(秩序の盾).from(from));
            c.mount(0, To::Me, |c, u| c.lv(u) == 1, shield)?;
            c.mount(
                1,
                To::Owns,
                |c, u| c.lv(u) >= 2,
                |c, u, from| c.field_bp(u, 2000.0, from),
            )?;
            c.mount(
                2,
                To::Owns,
                |c, u| c.lv(u) >= 3,
                |c, u, from| c.grant(u, kw(不屈).from(from)),
            )
        }),
        // ゴーレム
        card("1-2-050")
            .on_self(Drive, |c| c.grant(c.me, kw(不屈).from((c.me, NO_CODE))))
            .on(TurnStart, |c| {
                if c.my_turn() {
                    c.activate(c.me, false);
                }
                Ok(())
            })
            .on(TurnEnd, |c| {
                if !c.my_turn() && c.lv(c.me) >= 2 && c.can_pick(OwnsAny) {
                    let target = c.pick(OwnsAny)?;
                    c.delete(target)?;
                }
                Ok(())
            }),
        // 鼓舞の精ノーム
        card("1-2-051")
            .on(Drive, |c| {
                let evolved = c
                    .their_target()
                    .is_some_and(|u| c.info(u).kind == Kind::Advanced);
                if evolved && c.can_pick(OwnsAny) {
                    let target = c.pick(OwnsAny)?;
                    c.base_bp(target, 5000.0)?;
                }
                Ok(())
            })
            .on(PlayerAttack, |c| {
                if c.source().is_some_and(|u| !c.is_mine(u)) {
                    let picks = [(OpponentsAny, -1000.0), (OwnsAny, 1000.0)];
                    for (who, value, able) in
                        picks.map(|(who, value)| (who, value, c.can_pick(who)))
                    {
                        if able {
                            let target = c.pick(who)?;
                            c.base_bp(target, value)?;
                        }
                    }
                }
                Ok(())
            }),
        // 鬼神・スサノオ
        card("1-2-052")
            .on_self(Drive, |c| c.give(c.me, 無我の境地))
            .on_self(ClockUp, |c| {
                if c.lv(c.me) == 3 {
                    for unit in c.theirs().field {
                        c.base_bp(unit, -2000.0)?;
                    }
                    c.give(c.me, 貫通)?;
                }
                c.activate(c.me, true);
                Ok(())
            })
            .on_self(Attack, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.grant(target, kw(強制防御).turn_end())?;
                }
                Ok(())
            }),
        // ケロルド・ハンゾウ
        card("1-2-053")
            .on_self(PlayerAttack, |c| {
                if c.lv(c.me) >= 3 {
                    Ok(())
                } else {
                    c.clock(c.me, 1)
                }
            })
            .on_self(Overclock, |c| {
                if c.can_pick(Opponents) {
                    for unit in c.pick_n(Opponents, 2)? {
                        c.base_bp(unit, -2000.0)?;
                    }
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |_, _| true,
                    |c, u, from| c.dynamic_bp(u, Formula::Allies(忍者, 1000), from),
                )
            }),
        // アルラウネ
        card("1-2-055")
            .on_self(Drive, gloom_forest)
            .on(Drive, |c| {
                if c.target_card() == Some(c.me) {
                    Ok(())
                } else {
                    gloom_forest(c)
                }
            })
            .on(TurnStart, |c| {
                c.cp(c.own(), 1);
                c.cp(c.opp(), 1);
                Ok(())
            }),
        // ヤマタノオロチ
        card("1-2-056")
            .on_self(Drive, |c| {
                let me = c.me;
                for unit in c.allies(|_, u| u != me) {
                    c.destroy(unit)?;
                }
                c.grant(me, kw(呪縛).from((me, NO_CODE)))?;
                c.grant(me, kw(固着).from((me, NO_CODE)))
            })
            .on(Drive, |c| {
                if let Some(driven) = c.my_target().filter(|&u| u != c.me && c.state.on_field(u)) {
                    c.destroy(driven)?;
                    c.activate(c.me, true);
                }
                Ok(())
            })
            .on_self(Win, |c| {
                c.base_bp(c.me, -3000.0)?;
                Ok(())
            })
            .on_self(PlayerAttack, |c| {
                c.base_bp(c.me, -3000.0)?;
                Ok(())
            }),
        // バックアップメンバー
        card("1-2-057").react(
            Break,
            |c| c.my_target().is_some(),
            |c| {
                c.fetch(Info::body)?;
                Ok(())
            },
        ),
        // 生産工場
        card("1-2-059")
            .react(
                Drive,
                |c| c.my_target().is_some(),
                |c| {
                    c.fetch(|i| i.is(昆虫))?;
                    Ok(())
                },
            )
            .react(
                Break,
                |c| c.my_target().is_some_and(|u| c.is(u, 昆虫)),
                |c| c.fetch_two_colors(昆虫),
            ),
        // 停戦協定
        card("1-2-060").react(
            TurnStart,
            |c| !c.by_me() && c.mine().field.is_empty() && c.can_pick(Opponents),
            |c| {
                let target = c.pick(Opponents)?;
                c.bounce(target, Zone::Hand)
            },
        ),
        // ツインロック
        card("1-2-061").react(
            TurnStart,
            |c| c.mine().field.is_empty() && !c.by_me() && c.can_pick(Opponents),
            |c| {
                for unit in c.pick_n(Opponents, 2)? {
                    c.activate(unit, false);
                }
                Ok(())
            },
        ),
        // 人の業
        card("1-2-062").react(
            Drive,
            |c| {
                let evolved = |u| c.info(u).kind == Kind::Advanced && c.state.on_field(u);
                c.their_target().is_some_and(evolved)
            },
            |c| {
                if let Some(target) = c.target() {
                    if c.mine().field.is_empty() {
                        c.destroy(target)?;
                        c.life(c.owner(target), -2);
                    } else {
                        c.activate(target, false);
                    }
                }
                Ok(())
            },
        ),
        // 世界創生
        card("1-2-063")
            .react(
                PlayerAttack,
                |c| {
                    let attacked = c.source().is_some_and(|u| !c.is_mine(u));
                    c.mine().life <= 1 && attacked && !c.units().is_empty()
                },
                genesis,
            )
            .react(
                TurnStart,
                |c| c.mine().life <= 1 && c.by_me() && !c.units().is_empty(),
                genesis,
            ),
        // 軍師の采配
        card("1-2-067").react(
            PlayerAttack,
            |c| c.on_me() && c.mine().field.is_empty() && c.can_pick(Opponents),
            |c| {
                let target = c.pick(Opponents)?;
                c.destroy(target)
            },
        ),
        // 人身御供
        card("1-2-068").react(
            TurnStart,
            |c| !c.by_me() && !c.mine().field.is_empty() && c.can_pick(Opponents),
            |c| {
                let count = if c.lv(c.me) == 3 { 3 } else { 2 };
                let selected = c.pick_n(Opponents, count)?;
                for unit in c.mine().field.into_iter().chain(selected) {
                    c.delete(unit)?;
                }
                Ok(())
            },
        ),
        // 弱肉強食
        card("1-2-069").react(
            Drive,
            |c| c.target().is_some() && !weaklings(c).is_empty(),
            |c| {
                for unit in weaklings(c) {
                    c.destroy(unit)?;
                }
                Ok(())
            },
        ),
        // センターポジション
        card("1-2-071").react(
            Drive,
            |c| c.mine().field.len() >= 3 && c.by_me(),
            |c| {
                for unit in c.mine().field {
                    c.base_bp(unit, 1000.0)?;
                }
                Ok(())
            },
        ),
        // デスティニーコントロール
        card("1-2-072").react(
            TurnEnd,
            |c| c.mine().field.is_empty() && !c.by_me(),
            |c| {
                c.life(c.opp(), -2);
                Ok(())
            },
        ),
        // 換金所
        card("1-2-073").react(
            TurnStart,
            |c| c.by_me() && c.mine().trigger.iter().any(|&u| u != c.me),
            |c| {
                let trigger = c.mine().trigger;
                if let Some(card) = c.random_one(&trigger) {
                    c.destroy(card)?;
                }
                c.cp(c.own(), 2);
                Ok(())
            },
        ),
        // リベリオンの盾
        card("1-2-075").react(
            PlayerAttack,
            |c| c.mine().field.is_empty() && c.on_me(),
            |c| {
                c.life(c.opp(), -1);
                Ok(())
            },
        ),
        // 帰還
        card("1-2-076").react(
            Attack,
            |c| {
                let present = c.their_target().is_some_and(|u| c.state.on_field(u));
                c.mine().field.is_empty() && !c.by_me() && present
            },
            |c| match c.target() {
                Some(attacker) => c.bounce(attacker, Zone::Hand),
                None => Ok(()),
            },
        ),
        // 挑発
        card("1-2-078").react(
            Attack,
            |c| !c.by_me() && c.their_target().is_some_and(|u| c.state.on_field(u)),
            |c| {
                if let Some(attacker) = c.target() {
                    c.damage(attacker, c.lv(c.me) as f32 * 2000.0 + 1000.0)?;
                }
                Ok(())
            },
        ),
        // チェインフレイム
        card("1-2-081").react(
            Drive,
            |c| c.my_target().is_some() && c.units().iter().any(|&u| c.lv(u) <= 1),
            |c| {
                let theirs = c.theirs().field;
                for unit in c.mine().field.into_iter().chain(theirs) {
                    if c.lv(unit) <= 1 {
                        c.damage(unit, 5000.0)?;
                    }
                }
                Ok(())
            },
        ),
        // 聖なる領域
        card("1-2-087").react(
            TurnStart,
            |c| !c.mine().field.is_empty(),
            |c| {
                for unit in c.mine().field {
                    c.grant(unit, kw(加護).turn_end())?;
                }
                Ok(())
            },
        ),
        // 冥土の献上品
        card("1-2-091").react(
            Drive,
            |c| c.their_target().is_some_and(|u| c.state.on_field(u)) && c.can_pick(OwnsAny),
            |c| {
                if let Some(summoned) = c.target().filter(|_| c.can_pick(OwnsAny)) {
                    let sacrifice = c.pick(OwnsAny)?;
                    c.destroy(sacrifice)?;
                    c.destroy(summoned)?;
                }
                Ok(())
            },
        ),
        // 大いなる世界
        card("1-2-098").react(
            Drive,
            |_| true,
            |c| {
                c.cp(c.own(), -12);
                c.cp(c.opp(), -12);
                Ok(())
            },
        ),
        // エナジードレイン
        card("1-2-099").react(
            Battle,
            |c| {
                let alive = |unit: Option<u8>| unit.is_some_and(|u| c.state.on_field(u));
                alive(c.source()) && alive(c.target())
            },
            |c| {
                if let (Some(source), Some(target)) = (c.source(), c.target()) {
                    let mine = c.is_mine(source);
                    let (own, rival) = if mine {
                        (source, target)
                    } else {
                        (target, source)
                    };
                    c.base_bp(own, 2000.0)?;
                    c.base_bp(rival, -2000.0)?;
                }
                Ok(())
            },
        ),
        // 肉焼き当番ピクシー
        card("1-2-101")
            .on(Attack, |c| {
                if let Some(attacker) = c.my_target() {
                    c.turn_bp(attacker, 3000.0)?;
                    for unit in c.mine().field {
                        c.damage(unit, 1000.0)?;
                    }
                }
                Ok(())
            })
            .on_self(ClockUp, |c| {
                if c.lv(c.me) == 3 {
                    for unit in c.only(&c.units(), |g, u| g.lv(u) <= 1) {
                        c.damage(unit, 5000.0)?;
                    }
                }
                Ok(())
            }),
        // サン・エレファント
        card("1-2-103")
            .on_self(Drive, |c| {
                trample(c)?;
                c.give(c.me, 固着)
            })
            .on(Drive, |c| {
                if c.my_target().is_some_and(|u| u != c.me && c.is(u, 獣)) {
                    trample(c)?;
                }
                Ok(())
            })
            .on_self(Overclock, |c| {
                let damage = 2000.0 * c.count(c.own(), 獣) as f32;
                if damage > 0.0 {
                    for unit in c.theirs().field {
                        c.damage(unit, damage)?;
                    }
                }
                Ok(())
            }),
        // メリュジーヌ
        card("1-2-104")
            .on(TurnEnd, |c| {
                if c.my_turn() {
                    let trigger = c.theirs().trigger;
                    if let Some(card) = c.random_one(&trigger) {
                        c.destroy(card)?;
                    }
                }
                Ok(())
            })
            .on(Lost, |c| {
                let mine = c.source_card().is_some_and(|u| c.is_mine(u));
                if mine && c.target_card().is_some_and(|u| !c.is_mine(u)) {
                    c.activate(c.me, true);
                }
                Ok(())
            }),
        // クリムゾンナース
        card("1-2-105").field(|c| {
            for unit in c.allies(|g, u| g.has(u, 行動制限) && g.is(u, 天使)) {
                c.speed_move(unit);
            }
            Ok(())
        }),
        // テューポーン
        card("1-2-106")
            .on_self(Drive, |c| c.clock(c.me, 1))
            .on_self(PlayerAttack, |c| {
                if c.lv(c.me) == 3 {
                    for unit in c.theirs().field {
                        c.damage(unit, 5000.0)?;
                    }
                    c.clock(c.me, -2)?;
                } else if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.damage(target, 5000.0)?;
                }
                Ok(())
            }),
        // ソードダンサー
        card("1-2-107").on_self(Drive, |c| {
            c.give(c.me, 加護)?;
            c.give(c.me, 沈黙効果耐性)
        }),
        // 黄金蝶の少女
        card("1-2-109")
            .on_self(Drive, |c| c.give(c.me, 加護))
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 神獣),
                    |c, u, from| {
                        c.field_bp(u, 3000.0, from)?;
                        c.grant(u, kw(不滅).from(from))
                    },
                )
            })
            .on(TurnEnd, |c| {
                if c.my_turn() {
                    Ok(())
                } else {
                    c.bounce(c.me, Zone::Hand)
                }
            }),
        // エンジェルビルダー
        card("1-2-110")
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 巨人),
                    |c, u, from| c.grant(u, kw(加護).from(from)),
                )
            })
            .on(Block, |c| {
                if c.my_target().is_some() {
                    c.turn_bp(c.me, 1000.0)?;
                }
                Ok(())
            }),
        // スペリオルドラゴン
        card("1-2-111").on(Attack, |c| {
            if c.can_pick(OpponentsAny) {
                if c.lv(c.me) < 3 {
                    let target = c.pick(OpponentsAny)?;
                    c.activate(target, false);
                } else {
                    for unit in c.pick_n(OpponentsAny, 2)? {
                        c.delete(unit)?;
                    }
                    c.clock(c.me, -2)?;
                }
            }
            Ok(())
        }),
        // 白夜刀のカンナ
        card("1-2-112")
            .on_self(PlayerAttack, |c| {
                if c.lv(c.me) >= 3 {
                    return Ok(());
                }
                c.clock(c.me, 1)
            })
            .on_self(Overclock, |c| {
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    c.activate(target, false);
                    c.give(target, 呪縛)?;
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Me,
                    |c, u| c.lv(u) == 1,
                    |c, u, from| c.grant(u, unblockable().from(from)),
                )
            }),
        // ファンガスガール
        card("1-2-113")
            .field(|c| {
                c.mount(
                    0,
                    To::Both,
                    |c, u| c.is(u, 珍獣),
                    |c, u, from| {
                        let value = if c.info(u).color == BLUE {
                            1000.0
                        } else {
                            -1000.0
                        };
                        c.field_bp(u, value, from)
                    },
                )
            })
            .on_self(Break, |c| {
                let fits = |i: &Info| i.kind == Kind::Unit && i.color == BLUE && i.is(珍獣);
                let beasts = c.my_trash(fits);
                if c.broken_by_effect() && c.room() > 0 {
                    if let Some(unit) = c.random_one(&beasts) {
                        c.summon(unit)?;
                    }
                }
                Ok(())
            }),
        // 蒼炎の魔術師ヒトミ
        card("1-2-114")
            .on(Break, |c| {
                let fits = |g: &Game, u| g.card(u).leaving.is_none() && g.lv(u) < 3;
                if c.my_target().is_some_and(|u| u != c.me) && c.can_pick_if(Anyone, fits) {
                    let target = c.pick_if(Anyone, fits)?;
                    c.clock(target, 1)?;
                }
                Ok(())
            })
            .on_self(ClockUp, |c| {
                if c.can_pick_if(OpponentsAny, |g, u| g.lv(u) >= 3) {
                    let target = c.pick_if(OpponentsAny, |g, u| g.lv(u) >= 3)?;
                    c.destroy(target)?;
                }
                Ok(())
            }),
        // ヒュプノス
        card("1-2-115").on(Handes, |c| {
            let (Some(source), Some(target)) = (c.source_card(), c.target_card()) else {
                return Ok(());
            };
            if c.is_mine(target) || !c.is_mine(source) {
                return Ok(());
            }
            if c.lv(c.me) < 3 {
                return c.salvage(Info::unit);
            }
            if c.can_pick(OpponentsAny) {
                let unit = c.pick(OpponentsAny)?;
                c.destroy(unit)?;
            }
            c.clock(c.me, -2)
        }),
        // シザードール
        card("1-2-116").on_self(Drive, |c| {
            for player in [c.own(), c.opp()] {
                let hand = c.player(player).hand;
                if let Some(card) = c.random_one(&hand) {
                    c.destroy(card)?;
                }
            }
            for player in [c.own(), c.opp()] {
                let trigger = c.player(player).trigger;
                if let Some(card) = c.random_one(&trigger) {
                    c.destroy(card)?;
                }
            }
            Ok(())
        }),
        // 角端
        card("1-2-117").on_self(Drive, |c| {
            let strongest = c.strongest(&c.theirs().field);
            if let Some(unit) = c.random_one(&strongest) {
                c.destroy(unit)?;
            }
            c.give(c.me, 加護)
        }),
        // 天剣の沖田
        card("1-2-118")
            .on_self(Battle, |c| {
                let rival = if c.target() == Some(c.me) {
                    c.source()
                } else {
                    c.target()
                };
                if let Some(rival) = rival {
                    c.destroy(rival)?;
                    c.activate(c.me, false);
                }
                Ok(())
            })
            .on(TurnStart, |c| {
                if c.my_turn() {
                    c.base_bp(c.me, -1000.0)?;
                }
                Ok(())
            })
            .on_self(Break, |c| {
                let samurai = c.my_deck(|i| i.unit() && i.is(侍));
                if c.count(c.own(), 侍) >= 3 && !samurai.is_empty() {
                    let card = c.select(&samurai)?;
                    c.relocate(card, Zone::Hand)?;
                }
                Ok(())
            }),
        // グラスホッパーガール
        card("1-2-119")
            .on_self(Drive, |c| c.give(c.me, 貫通))
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 昆虫),
                    |c, u, from| c.field_bp(u, 1000.0, from),
                )
            }),
        // クロウテング
        card("1-2-121")
            .on_self(Drive, |c| {
                if c.can_pick_if(OwnsAny, |g, u| g.is(u, 忍者)) {
                    let target = c.pick_if(OwnsAny, |g, u| g.is(u, 忍者))?;
                    c.clock(target, 1)?;
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 忍者) && c.lv(u) >= 3,
                    |c, u, from| c.grant(u, pass(3).from(from)),
                )
            }),
        // アームズドラゴン
        card("1-2-122")
            .on_self(Drive, |c| {
                c.give(c.me, 不屈)?;
                if c.can_pick(OpponentsAny) {
                    let target = c.pick(OpponentsAny)?;
                    let half = c.card(target).bp / 2.0;
                    c.base_bp(target, -half)?;
                }
                Ok(())
            })
            .on_self(Battle, |c| {
                c.turn_bp(c.me, c.bp(c.me) * 2.0)?;
                Ok(())
            }),
        // ティターニア
        card("1-2-124")
            .on_self(Drive, |c| c.give(c.me, 王の治癒力))
            .on(Battle, |c| {
                if c.lv(c.me) == 3 {
                    for unit in c.theirs().field {
                        c.base_bp(unit, -3000.0)?;
                    }
                    return c.clock(c.me, -2);
                }
                let theirs = |&u: &u8| !c.is_mine(u) && c.card(u).zone != Zone::Nowhere;
                if let Some(rival) = [c.source(), c.target()].into_iter().flatten().find(theirs) {
                    c.base_bp(rival, -1000.0)?;
                }
                Ok(())
            }),
        // 盗賊の手
        card("1-2-128").react(
            Drive,
            |c| c.theirs().trash.len() >= 3 && !c.by_me(),
            |c| {
                let trash = c.theirs().trash;
                for card in c.select_n(c.own(), &trash, 3)? {
                    c.delete(card)?;
                }
                c.draw(1);
                Ok(())
            },
        ),
        // 拒絶する世界
        card("1-2-129").react(
            Drive,
            |c| c.units().len() >= 9,
            |c| {
                for player in [0, 1] {
                    for card in c.player(player).hand {
                        c.destroy(card)?;
                    }
                }
                Ok(())
            },
        ),
        // 聖女の祈り
        card("1-2-130").react(
            TurnStart,
            |c| c.my_turn() && c.mine().field.is_empty(),
            |c| {
                if c.mine().field.is_empty() {
                    c.draw(1);
                    c.cp(c.own(), 1);
                }
                Ok(())
            },
        ),
        // 女神の詩
        card("1-2-131")
            .react(Drive, |c| c.by_me(), |c| c.tutor(|i| i.is(神)))
            .react(
                Break,
                |c| c.my_target().is_some_and(|u| c.is(u, 神)),
                |c| match c.target() {
                    Some(target) => c.bounce(target, Zone::Hand),
                    None => Ok(()),
                },
            ),
        // 伝説の奇術師
        card("1-2-132").react(
            PlayerAttack,
            |c| c.my_source().is_none() || !c.mine().hand.is_empty(),
            |c| {
                let from = if c.my_source().is_some() {
                    let hand = c.mine().hand;
                    if hand.is_empty() {
                        return Ok(());
                    }
                    let card = c.select(&hand)?;
                    c.delete(card)?;
                    c.my_trash(|i| i.kind == Kind::Trigger)
                } else {
                    c.my_deck(|i| i.kind == Kind::Trigger)
                };
                for card in c.random(&from, 2) {
                    c.relocate(card, Zone::Hand)?;
                }
                Ok(())
            },
        ),
        // 歴戦の勇士
        card("1-2-137")
            .react(
                TurnStart,
                |c| !c.my_turn() && c.mine().field.len() == 1,
                |c| {
                    if let Some(&target) = c.mine().field.first() {
                        c.turn_bp(target, 5000.0)?;
                        c.grant(target, kw(加護).turn_end())?;
                        c.grant(target, kw(沈黙効果耐性).turn_end())?;
                    }
                    c.fetch(|i| i.kind == Kind::Intercept)?;
                    Ok(())
                },
            )
            .react(
                Battle,
                |c| c.mine().field.len() <= 1,
                |c| {
                    if let Some(own) = c.my_source().or(c.target()) {
                        c.turn_bp(own, 10000.0)?;
                    }
                    Ok(())
                },
            ),
        // グラウンド・ヘヴィ
        card("1-2-140").react(
            Drive,
            |c| {
                let Player { hand, field, .. } = c.mine();
                let present = c
                    .target_card()
                    .is_some_and(|u| c.is_mine(u) && c.state.on_field(u));
                c.by_me()
                    && if hand.is_empty() {
                        !field.is_empty()
                    } else {
                        present
                    }
            },
            |c| {
                let Some(target) = c.target() else {
                    return Ok(());
                };
                let everyone = c.mine().hand.is_empty();
                for unit in c.allies(|_, u| everyone || u == target) {
                    c.give(unit, 固着)?;
                    c.give(unit, 無我の境地)?;
                }
                Ok(())
            },
        ),
        // 封札の煉獄炎
        card("1-2-141").react(
            Drive,
            |c| {
                c.their_target()
                    .is_some_and(|u| c.lv(u) <= 2 || c.state.on_field(u))
            },
            |c| {
                let Some(target) = c.target() else {
                    return Ok(());
                };
                if c.lv(target) == 3 {
                    c.damage(target, 10000.0)?;
                    return Ok(());
                }
                if c.state.on_field(target) {
                    c.damage(target, 3000.0)?;
                }
                let deck = c.mine().deck;
                match c.random_one(&deck) {
                    Some(card) => c.relocate(card, Zone::Trigger),
                    None => Ok(()),
                }
            },
        ),
        // 封札の死壊石
        card("1-2-147").react(
            Drive,
            |c| {
                let enemy = c.target().filter(|&u| !c.is_mine(u));
                enemy.is_some_and(|u| c.lv(u) <= 2 || c.state.on_field(u))
            },
            |c| {
                let Some(target) = c.target() else {
                    return Ok(());
                };
                if c.lv(target) == 3 {
                    return c.destroy(target);
                }
                if c.state.on_field(target) && !c.is_mine(target) {
                    c.clock(target, 1)?;
                }
                let trash = c.mine().trash;
                let units = c.only(&trash, |g, u| g.info(u).unit());
                match c.random_one(&units) {
                    Some(card) => c.relocate(card, Zone::Hand),
                    None => Ok(()),
                }
            },
        ),
        // 潜在解放
        card("1-2-148").react(
            Battle,
            |c| !c.theirs().trigger.is_empty(),
            |c| {
                if let Some(own) = c.my_fighter() {
                    c.turn_bp(own, 5000.0)?;
                }
                Ok(())
            },
        ),
    ]
}
