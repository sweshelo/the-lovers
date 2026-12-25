use super::prelude::*;

pub fn cards() -> Vec<Def> {
    vec![
        // バク・ダルマン
        card("1-0-003").on_self(Overclock, |c| {
            for unit in c.theirs().field {
                c.damage(unit, 3000.0)?;
            }
            Ok(())
        }),
        // 魔槍のリリム
        card("1-0-012")
            .on_self(Drive, |c| {
                if c.can_pick(Opponents) {
                    let target = c.pick(Opponents)?;
                    c.damage(target, 4000.0)?;
                }
                Ok(())
            })
            .on_self(Attack, |c| {
                let trigger = c.theirs().trigger;
                match c.random_one(&trigger) {
                    Some(card) => c.destroy(card),
                    None => Ok(()),
                }
            }),
        // カイム
        card("1-0-020").on_self(Drive, |c| {
            c.fetch(|i| i.kind == Kind::Trigger)?;
            Ok(())
        }),
        // ミイラくん
        card("1-0-027").on_self(Break, |c| c.discard_theirs(1)),
        // 見習い魔導士リーナ
        card("1-0-031").on_self(Overclock, |c| c.revive(1)),
        // 堕天馬アルゲニブ
        card("1-0-035")
            .on_self(Drive, |c| {
                let field = c.theirs().field;
                match c.random_one(&field) {
                    Some(target) => c.give(target, 沈黙),
                    None => Ok(()),
                }
            })
            .on_self(PlayerAttack, |c| c.revive(1))
            .on_self(Break, |c| {
                c.fetch(|i| i.is(獣))?;
                Ok(())
            }),
        // 冥王ハデス
        card("1-0-039").on_self(Drive, |c| {
            for unit in c.enemies(|g, u| g.lv(u) >= 2) {
                c.destroy(unit)?;
            }
            Ok(())
        }),
        // ハッパロイド
        card("1-0-040").on_self(Drive, |c| {
            c.draw(1);
            Ok(())
        }),
        // グラインドビートル
        card("1-0-043").on_self(Drive, |c| {
            let combo = c.green_combo(2);
            c.cp(c.own(), 2);
            if combo {
                c.draw(1);
            }
            Ok(())
        }),
        // 何でも屋の陳列台
        card("1-0-062").react(
            Drive,
            |c| c.my_target().is_some(),
            |c| {
                c.draw(1);
                Ok(())
            },
        ),
        // インペリアルソード
        card("1-0-078").react(
            Drive,
            |c| c.my_target().is_some_and(|u| c.state.on_field(u)),
            |c| {
                if let Some(target) = c.target() {
                    c.speed_move(target);
                }
                Ok(())
            },
        ),
        // 大天使ミカエル
        card("1-0-108")
            .on_self(Drive, |c| {
                for unit in c.mine().field {
                    c.activate(unit, true);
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
        // ＫＰ
        card("1-0-114").on_self(Overclock, |c| {
            for unit in c.units() {
                c.bounce(unit, Zone::Hand)?;
            }
            Ok(())
        }),
    ]
}
