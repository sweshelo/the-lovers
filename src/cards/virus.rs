use super::prelude::*;

pub fn cards() -> Vec<Def> {
    vec![card("＜ウィルス・黙＞").on(Attack, |c| {
        let me = c.me;
        let units = c.only(&c.mine().field, |_, u| u != me);
        if !c.by_me() {
            if let Some(unit) = c.random_one(&units) {
                c.give(unit, 沈黙)?;
            }
        }
        Ok(())
    })]
}
