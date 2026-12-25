//! TS 版から書き出しておいた対局を再生し、すべての手で同じ状態になることを確かめる。

use the_lovers::db::Db;
use the_lovers::replay::{verify, Report};

#[test]
fn matches_the_fool() {
    let db = Db::parse(include_str!("../data/cards.tsv"));
    let mut report = Report::default();
    verify(&db, include_str!("replay.txt"), &mut report);
    assert_eq!(report.problems, Vec::<String>::new());
    assert_eq!((report.games, report.endings), (12, 12));
}
