use super::prelude::*;

pub fn cards() -> Vec<Def> {
    vec![
        // ＜ウィルス・成＞
        card("＜ウィルス・成＞").on(TurnEnd, |c| {
            let me = c.me;
            let targets = c.allies(|_, u| u != me);
            if c.my_turn() {
                if let Some(target) = c.random_one(&targets) {
                    c.clock(target, 1)?;
                }
            }
            Ok(())
        }),
        // ＜ウィルス・攻＞
        card("＜ウィルス・攻＞").on(Attack, |c| {
            if let Some(attacker) = c.target().filter(|_| !c.by_me()) {
                c.base_bp(attacker, 1000.0)?;
            }
            Ok(())
        }),
        // ＜ウィルス・灼＞
        card("＜ウィルス・灼＞").on(Attack, |c| {
            if !c.by_me() {
                for unit in c.others() {
                    c.damage(unit, 1000.0)?;
                }
            }
            Ok(())
        }),
        // ＜ウィルス・炎＞
        card("＜ウィルス・炎＞").on(TurnStart, |c| {
            let me = c.me;
            for unit in c.allies(|_, u| u != me) {
                c.damage(unit, 1000.0)?;
            }
            Ok(())
        }),
        // ＜ウィルス・焔＞
        card("＜ウィルス・焔＞").on(Drive, |c| {
            let opp = c.opp();
            let red = c
                .theirs()
                .trash
                .iter()
                .filter(|&&u| c.info(u).color == RED)
                .count();
            if !c.by_me() && red >= 5 && c.selectable(opp, Opponents, |_, _| true) {
                let target = c.pick_many(opp, Opponents, 1, |_, _| true)?[0];
                c.damage(target, 1000.0)?;
            }
            Ok(())
        }),
        // ＜ウィルス・蝕＞
        card("＜ウィルス・蝕＞").on(TurnStart, |c| {
            if c.my_turn() {
                c.purple(c.opp(), 1);
            }
            Ok(())
        }),
        // ＜ウィルス・護＞
        card("＜ウィルス・護＞").on(Drive, |c| {
            let yellow = c
                .theirs()
                .trash
                .iter()
                .filter(|&&u| c.info(u).color == YELLOW)
                .count();
            if c.s.source == Ref::Player(c.opp()) && yellow >= 5 {
                if let Some(target) = c.target() {
                    c.give(target, 加護)?;
                }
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
