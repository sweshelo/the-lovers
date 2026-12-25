//! カード効果。弾ごとに 1 ファイルで、TS 版の `src/game-data/effects/cards` と 1 対 1 に対応する。

mod jokers;
mod pr;
mod sp;
mod token;
mod v1_0;
mod v1_1;
mod v1_2;
mod v1_3;
mod v1_4;
mod v2_0;
mod v2_1;
mod v2_2;
mod v2_3;
mod virus;

use crate::db::Def;

/// カード定義で使う名前をまとめて取り込む
pub(crate) mod prelude {
    pub use crate::agent::{Flow, Stop};
    pub use crate::ctx::Who::*;
    pub use crate::ctx::{kw, pass, unblockable, Ctx, To};
    pub use crate::db::Species::*;
    pub use crate::db::{card, Def, Info, Kind, Species, BLUE, GREEN, PURPLE, RED, YELLOW};
    pub use crate::game::{Cause, Game, Ref};
    pub use crate::state::Event::*;
    pub use crate::state::Keyword::*;
    pub use crate::state::{Cards, Delta, Event, Formula, Keyword, Mod, Player, Zone};
    pub use crate::state::{MAX_FIELD, MAX_HAND, MAX_LIFE, MAX_TRIGGER, NO_CODE};
}

pub fn all() -> Vec<Def> {
    [
        jokers::cards(),
        pr::cards(),
        sp::cards(),
        token::cards(),
        v1_0::cards(),
        v1_1::cards(),
        v1_2::cards(),
        v1_3::cards(),
        v1_4::cards(),
        v2_0::cards(),
        v2_1::cards(),
        v2_2::cards(),
        v2_3::cards(),
        virus::cards(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
