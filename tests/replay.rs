//! TS 版から書き出しておいた対局を再生し、すべての手で同じ状態になることを確かめる。

use the_lovers::db::{Db, Species};
use the_lovers::replay::{verify, Report};

#[test]
fn matches_the_fool() {
    let db = Db::parse(include_str!("../data/cards.tsv"));
    let mut report = Report::default();
    verify(&db, include_str!("replay.txt"), &mut report);
    assert_eq!(report.problems, Vec::<String>::new());
    assert_eq!((report.games, report.endings), (36, 36));
}

/// 種族全体からランダムにカードを作る効果（2-3-005、2-3-015）は、作られる側がすべて移植済みでなければならない
#[test]
fn randomly_created_cards_are_ported() {
    let db = Db::parse(include_str!("../data/cards.tsv"));
    let pool = |i: &&the_lovers::db::Info| i.is(Species::魔導士) || i.is(Species::機械);
    let missing: Vec<&str> = db
        .cards
        .iter()
        .filter(pool)
        .filter(|i| !i.ported)
        .map(|i| i.id.as_str())
        .collect();
    assert_eq!(missing, Vec::<&str>::new());
}
