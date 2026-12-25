use super::prelude::*;

pub fn cards() -> Vec<Def> {
    vec![
        // 見習い魔導士リーナ
        card("1-0-031").on_self(Overclock, |c| c.revive(1)),
        // グラインドビートル
        card("1-0-043").on_self(Drive, |c| {
            let combo = c.green_combo(2);
            c.cp(c.own(), 2);
            if combo {
                c.draw(1);
            }
            Ok(())
        }),
    ]
}
