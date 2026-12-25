use super::prelude::*;

pub fn cards() -> Vec<Def> {
    vec![
        // カエル
        card("カエル").on_self(PlayerAttack, |c| {
            let units = c.my_trash(|i| i.kind == Kind::Unit);
            if c.room() > 0 {
                if let Some(unit) = c.random_one(&units) {
                    if c.summon(unit)? {
                        c.destroy(c.me)?;
                    }
                }
            }
            Ok(())
        }),
        // クンフーマスター
        card("クンフーマスター").on_self(Break, |c| {
            if c.s.cause == Cause::Battle {
                c.cp(c.own(), 1);
                c.draw(1);
            }
            Ok(())
        }),
        // 改造人機フランケンR
        card("改造人機フランケンR").on_self(Break, |c| {
            if c.s.cause == Cause::Battle {
                c.purple(c.own(), 1);
            }
            Ok(())
        }),
    ]
}
