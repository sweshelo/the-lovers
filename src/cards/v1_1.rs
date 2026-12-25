use super::prelude::*;

fn calamity(c: &mut Ctx) -> Flow {
    for unit in c.units() {
        c.turn_bp(unit, 2000.0)?;
    }
    if !c.my_turn() {
        c.cp(c.own(), 1);
    }
    Ok(())
}

pub fn cards() -> Vec<Def> {
    vec![
        // デビルウィンナー
        card("1-1-001").on_self(Drive, |c| {
            c.fetch(|i| i.body() && i.color == RED)?;
            Ok(())
        }),
        // 風紀委員マコ
        card("1-1-003").on_self(Drive, |c| {
            let second = c.mine().cp >= 1;
            if c.choose(c.own(), true, second)? == 2 {
                c.cp(c.own(), -1);
                c.speed_move(c.me);
            }
            c.fetch(|i| i.is(悪魔))?;
            Ok(())
        }),
        // カパエル
        card("1-1-007").on_self(Drive, |c| {
            c.fetch(|i| i.body() && i.color == YELLOW)?;
            Ok(())
        }),
        // プリティベル
        card("1-1-008")
            .on_self(Drive, |c| {
                c.fetch(|i| i.is(精霊))?;
                Ok(())
            })
            .on(TurnEnd, |c| {
                let field = c.theirs().field;
                match c.random_one(&field) {
                    Some(target) if c.my_turn() => c.give(target, 呪縛),
                    _ => Ok(()),
                }
            }),
        // 聖天使ニケ
        card("1-1-011")
            .on_self(Drive, |c| c.give(c.me, 加護))
            .on_self(Attack, |c| {
                if c.can_pick(Owns) {
                    let target = c.pick(Owns)?;
                    c.activate(target, true);
                }
                Ok(())
            })
            .field(|c| {
                c.mount(
                    0,
                    To::Owns,
                    |c, u| c.is(u, 天使) && c.mine().life <= 6,
                    |c, u, from| c.grant(u, kw(加護).from(from)),
                )
            }),
        // ダークテイマー
        card("1-1-012").on_self(Drive, |c| {
            if c.can_pick(OwnsAny) {
                let target = c.pick(OwnsAny)?;
                c.destroy(target)?;
                c.cp(c.own(), 2);
            }
            Ok(())
        }),
        // 卑弥呼
        card("1-1-017")
            .on_self(Drive, |c| {
                c.fetch(|i| i.kind == Kind::Intercept)?;
                Ok(())
            })
            .on(Break, |c| match c.my_target() {
                Some(target) if target != c.me => calamity(c),
                _ => Ok(()),
            })
            .on_self(Break, |c| {
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.destroy(target)?;
                }
                calamity(c)
            }),
        // ブロックナイト
        card("1-1-018").on_self(Drive, |c| {
            c.fetch(|i| i.body() && i.color == GREEN)?;
            Ok(())
        }),
        // 深緑の魔導書
        card("1-1-026").react(
            Drive,
            |c| c.by_me(),
            |c| {
                c.fetch(|i| i.color == GREEN)?;
                Ok(())
            },
        ),
        // 学びの庭
        card("1-1-027").react(
            Drive,
            |c| c.my_target().is_some(),
            |c| {
                let count = if c.count(c.own(), 珍獣) >= 4 { 2 } else { 1 };
                for _ in 0..count {
                    c.fetch(|i| i.is(珍獣))?;
                }
                Ok(())
            },
        ),
        // 天空の楽園
        card("1-1-028")
            .react(
                Drive,
                |c| c.my_target().is_some(),
                |c| {
                    c.fetch(|i| i.is(天使))?;
                    Ok(())
                },
            )
            .react(
                PlayerAttack,
                |c| c.my_source().is_some_and(|u| c.is(u, 天使)),
                |c| c.fetch_two_colors(天使),
            ),
        // ギャウルス
        card("1-1-054")
            .on_self(Drive, |c| {
                c.fetch(|i| i.is(ドラゴン))?;
                Ok(())
            })
            .on_self(Break, |c| {
                let hand = c.mine().hand;
                let targets = c.only(&hand, |g, u| g.info(u).unit() && g.is(u, ドラゴン));
                if let Some(card) = c.random_one(&targets) {
                    c.cost(card, -1);
                }
                Ok(())
            }),
        // 暗黒街の武器商人
        card("1-1-058").react(
            TurnEnd,
            |c| c.my_turn(),
            |c| {
                c.draw(1);
                c.cp(c.own(), 1);
                Ok(())
            },
        ),
        // 世界樹の恵み
        card("1-1-060")
            .react(
                Drive,
                |c| c.my_target().is_some(),
                |c| {
                    c.fetch(|i| i.is(精霊))?;
                    Ok(())
                },
            )
            .react(
                Attack,
                |c| c.my_target().is_some_and(|u| c.is(u, 精霊)) && c.can_pick(Opponents),
                |c| {
                    let target = c.pick(Opponents)?;
                    c.activate(target, false);
                    Ok(())
                },
            ),
        // ヘラクレス
        card("1-1-086")
            .on_self(Drive, |c| c.give(c.me, 不屈))
            .on(TurnStart, |c| {
                if c.by_me() {
                    c.base_bp(c.me, 1000.0)?;
                }
                Ok(())
            })
            .on_self(Block, |c| {
                c.cp(c.opp(), -3);
                Ok(())
            }),
        // 無限の魔法石
        card("1-1-090").react(
            Drive,
            |c| {
                let mine = c.mine();
                c.by_me() && !mine.deck.is_empty() && (c.lv(c.me) >= 3 || !mine.hand.is_empty())
            },
            |c| {
                if c.lv(c.me) <= 2 {
                    let hand = c.mine().hand;
                    let discard = c.select(&hand)?;
                    c.destroy(discard)?;
                }
                let found = c.search()?;
                c.relocate(found, Zone::Hand)
            },
        ),
        // トリックオアトリート
        card("1-1-092")
            .react(
                Drive,
                |c| c.my_target().is_some(),
                |c| {
                    c.fetch(|i| i.kind == Kind::Trigger)?;
                    Ok(())
                },
            )
            .react(
                PlayerAttack,
                |c| c.my_source().is_some(),
                |c| {
                    c.draw(1);
                    Ok(())
                },
            )
            .react(
                Win,
                |c| c.my_target().is_some(),
                |c| {
                    c.fetch(|i| i.kind == Kind::Intercept)?;
                    Ok(())
                },
            ),
    ]
}
