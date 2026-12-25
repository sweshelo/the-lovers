use super::prelude::*;

pub fn cards() -> Vec<Def> {
    vec![
        // 迷子センター
        card("SP-043").react(
            Drive,
            |c| c.my_target().is_some() && !c.theirs().hand.is_empty(),
            |c| {
                let Player { hand, trash, .. } = *c.theirs();
                let selected = if hand.is_empty() {
                    None
                } else {
                    Some(c.select(&hand)?)
                };
                if let Some(card) = c.random_one(&trash) {
                    c.relocate(card, Zone::Hand)?;
                }
                match selected {
                    Some(card) => c.destroy(card),
                    None => Ok(()),
                }
            },
        ),
        // 魔力解放
        card("SP-045").react(
            Drive,
            |c| c.my_target().is_some() && c.mine().purple >= 3,
            |c| {
                c.salvage(|_| true)?;
                c.draw(1);
                Ok(())
            },
        ),
        // 灼熱のサンビスタ
        card("SP-046").on_self(Drive, |c| {
            let intercepts = c.my_deck(|i| i.kind == Kind::Intercept && i.color == RED);
            if c.mine().trigger.len() < MAX_TRIGGER {
                if let Some(card) = c.random_one(&intercepts) {
                    c.relocate(card, Zone::Trigger)?;
                }
            }
            Ok(())
        }),
    ]
}
