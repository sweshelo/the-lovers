use super::prelude::*;

pub fn cards() -> Vec<Def> {
    vec![
        // ＜ウィルス・炎＞
        card("＜ウィルス・炎＞").on(TurnStart, |c| {
            let me = c.me;
            for unit in c.allies(|_, u| u != me) {
                c.damage(unit, 1000.0)?;
            }
            Ok(())
        }),
        // ＜ウィルス・費＞
        card("＜ウィルス・費＞").on(TurnEnd, |c| {
            let me = c.me;
            let targets = c.allies(|_, u| u != me);
            if c.my_turn() {
                if let Some(unit) = c.random_one(&targets) {
                    c.activate(unit, false);
                }
            }
            Ok(())
        }),
        // ＜ウィルス・黙＞
        card("＜ウィルス・黙＞").on(Attack, |c| {
            let me = c.me;
            let units = c.only(&c.mine().field, |_, u| u != me);
            if !c.by_me() {
                if let Some(unit) = c.random_one(&units) {
                    c.give(unit, 沈黙)?;
                }
            }
            Ok(())
        }),
    ]
}
