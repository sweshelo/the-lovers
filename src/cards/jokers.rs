//! ジョーカー。全 47 種。`usable` が TS 版の `checkJoker` にあたる。

use super::prelude::*;
use crate::game::Game;

fn hand_has_room(g: &Game, me: u8) -> bool {
    g.player(g.owner(me)).hand.len() < MAX_HAND
}
fn enemies(g: &Game, me: u8) -> bool {
    !g.player(1 - g.owner(me)).field.is_empty()
}
fn anyone(g: &Game, _: u8) -> bool {
    !g.units().is_empty()
}
fn ally_selectable(g: &Game, me: u8) -> bool {
    g.selectable(g.owner(me), OwnsAny, |_, _| true)
}
fn enemy_selectable(g: &Game, me: u8) -> bool {
    g.selectable(g.owner(me), OpponentsAny, |_, _| true)
}
fn always(_: &Game, _: u8) -> bool {
    true
}

pub fn cards() -> Vec<Def> {
    vec![
        // ---- 死神 ----
        card("インペイルメント")
            .usable(enemy_selectable)
            .on_self(Joker, |c| {
                let target = c.pick(Opponents)?;
                c.damage(target, 10000.0)?;
                Ok(())
            }),
        card("パニッシュメントブレイク")
            .usable(enemies)
            .on_self(Joker, |c| {
                for unit in c.theirs().field {
                    c.damage(unit, 7000.0)?;
                }
                Ok(())
            }),
        card("スプレンドシックル")
            .usable(ally_selectable)
            .on_self(Joker, |c| {
                for unit in c.pick_n(OwnsAny, 2)? {
                    c.clock(unit, 1)?;
                }
                Ok(())
            }),
        // ---- 死神 Ω ----
        card("アブソリュート・アーク")
            .usable(|g, me| {
                let player = g.player(g.owner(me));
                player.field.len() >= MAX_FIELD && player.hand.len() >= MAX_HAND
            })
            .on_self(Joker, |c| {
                c.life(c.opp(), -c.theirs().life);
                Ok(())
            }),
        card("グラフィティ・アース")
            .usable(hand_has_room)
            .on_self(Joker, |c| {
                for _ in 0..3 {
                    if let Some(card) = c.g.draw(c.own()) {
                        c.g.state.push_delta(card, Delta::new(Mod::Cost, -1.0));
                    }
                }
                Ok(())
            }),
        card("ミラージュ・アウローラ")
            .usable(ally_selectable)
            .on_self(Joker, |c| {
                let target = c.pick(OwnsAny)?;
                c.grant(target, pass(0))
            }),
        card("リジェネレート・デリュージ")
            .usable(|g, me| {
                let player = g.player(g.owner(me));
                player.field.len() < MAX_FIELD && player.trash.iter().any(|&u| cheap(g, u))
            })
            .on_self(Joker, |c| {
                let trash = c.mine().trash;
                let units = c.only(&trash, cheap);
                let room = MAX_FIELD - c.mine().field.len();
                for unit in c.random(&units, room) {
                    c.summon(unit)?;
                }
                Ok(())
            }),
        card("スプレッド・インフェルノ")
            .usable(enemy_selectable)
            .on_self(Joker, |c| {
                let target = c.pick(Opponents)?;
                c.damage(target, 5000.0)?;
                for unit in c.theirs().field {
                    c.damage(unit, 2000.0)?;
                }
                Ok(())
            }),
        // ---- 正義 ----
        card("ブレイブシールド")
            .usable(|g, me| g.selectable(g.owner(me), OwnsAny, |g, u| !g.active(u)))
            .on_self(Joker, |c| {
                let target = c.pick_if(OwnsAny, |g, u| !g.active(u))?;
                c.activate(target, true);
                Ok(())
            }),
        card("ディバインシールド")
            .usable(|g, me| g.player(g.owner(me)).field.iter().any(|&u| !g.active(u)))
            .on_self(Joker, |c| {
                for unit in c.mine().field {
                    c.activate(unit, true);
                }
                Ok(())
            }),
        card("セイクリッドシールド")
            .usable(ally_selectable)
            .on_self(Joker, |c| {
                let target = c.pick(OwnsAny)?;
                c.base_bp(target, 2000.0)?;
                c.give(target, 加護)
            }),
        // ---- 剛毅 ----
        card("飛龍乗雲の拳").usable(anyone).on_self(Joker, |c| {
            for unit in c.mine().field {
                c.give(unit, 貫通)?;
            }
            for unit in c.theirs().field {
                c.base_bp(unit, -5000.0)?;
            }
            Ok(())
        }),
        card("威気衝天の籠")
            .usable(ally_selectable)
            .on_self(Joker, |c| {
                let target = c.pick(OwnsAny)?;
                c.base_bp(target, c.card(target).bp)?;
                c.give(target, 不屈)?;
                c.give(target, 貫通)
            }),
        card("蘭翔鳳集の舞")
            .usable(|g, me| g.player(g.owner(me)).deck.iter().any(|&u| summonable(g, u)))
            .on_self(Joker, |c| {
                let deck = c.mine().deck;
                let units = c.only(&deck, summonable);
                if !units.is_empty() {
                    let unit = c.select(&units)?;
                    if c.summon(unit)? {
                        c.base_bp(unit, 3000.0)?;
                    }
                }
                Ok(())
            }),
        // ---- 戦車 ----
        card("エイミングクラッシュ")
            .usable(enemy_selectable)
            .on_self(Joker, |c| {
                let target = c.pick(OpponentsAny)?;
                c.give(target, 強制防御)?;
                c.cp(c.own(), 1);
                c.cp(c.opp(), 1);
                Ok(())
            }),
        card("マッシヴサージ")
            .usable(|g, me| !g.player(g.owner(me)).field.is_empty())
            .on_self(Joker, |c| {
                for unit in c.mine().field {
                    c.base_bp(unit, 5000.0)?;
                    c.give(unit, 不屈)?;
                }
                Ok(())
            }),
        card("ターミネートコマンド")
            .usable(ally_selectable)
            .on_self(Joker, |c| {
                for unit in c.pick_n(Owns, 2)? {
                    c.give(unit, 貫通)?;
                    c.base_bp(unit, 2000.0)?;
                }
                Ok(())
            }),
        // ---- 悪魔 ----
        card("カーニバルドミネイト")
            .usable(|g, me| hand_has_room(g, me) || enemy_trigger(g, me))
            .on_self(Joker, |c| {
                let trigger = c.theirs().trigger;
                for card in c.random(&trigger, 2) {
                    c.destroy(card)?;
                }
                c.draw(2);
                Ok(())
            }),
        card("ギルティアッシュ")
            .usable(enemy_trigger)
            .on_self(Joker, |c| {
                let trigger = c.theirs().trigger;
                let target = c.select(&trigger)?;
                c.destroy(target)
            }),
        card("ボルカニックディザスター")
            .usable(anyone)
            .on_self(Joker, |c| {
                for unit in c.units() {
                    c.damage(unit, 7000.0)?;
                }
                Ok(())
            }),
        // ---- 皇帝 ----
        card("デリートレイド").usable(enemies).on_self(Joker, |c| {
            let field = c.theirs().field;
            for unit in c.random(&field, 2) {
                c.destroy(unit)?;
            }
            c.life(c.opp(), -1);
            Ok(())
        }),
        card("ヘレティックスカー")
            .usable(always)
            .on_self(Joker, |c| {
                c.life(c.opp(), -2);
                Ok(())
            }),
        card("インペリアルクルセイド")
            .usable(enemies)
            .on_self(Joker, |c| {
                for unit in c.theirs().field {
                    c.destroy(unit)?;
                }
                Ok(())
            }),
        // ---- 女帝 ----
        card("チェックメイトアクト")
            .usable(enemy_selectable)
            .on_self(Joker, |c| {
                for unit in c.pick_n(OpponentsAny, 2)? {
                    c.give(unit, 防御禁止)?;
                }
                let deck = c.mine().deck;
                let cards = c.only(&deck, |g, u| g.info(u).kind == Kind::Intercept);
                for card in c.random(&cards, 2) {
                    c.relocate(card, Zone::Trigger)?;
                }
                Ok(())
            }),
        card("インサイトストライフ")
            .usable(ally_selectable)
            .on_self(Joker, |c| {
                let target = c.pick(Owns)?;
                c.speed_move(target);
                Ok(())
            }),
        card("シャープリィスライヴ")
            .usable(|g, me| !g.player(g.owner(me)).field.is_empty())
            .on_self(Joker, |c| {
                for unit in c.mine().field {
                    c.clock(unit, 1)?;
                }
                Ok(())
            }),
        // ---- 隠者 ----
        card("エビルガンビット")
            .usable(|g, me| {
                let player = g.player(g.owner(me));
                !player.hand.is_empty() && !player.deck.is_empty()
            })
            .on_self(Joker, |c| {
                let hand = c.mine().hand;
                let discard = c.select(&hand)?;
                c.destroy(discard)?;
                let found = c.search()?;
                c.relocate(found, Zone::Hand)
            }),
        card("ルインリード")
            .usable(|g, me| g.player(g.owner(me)).hand.len() >= 2)
            .on_self(Joker, |c| {
                let hand = c.mine().hand;
                for card in c.select_n(c.own(), &hand, 2)? {
                    c.destroy(card)?;
                }
                c.draw(3);
                Ok(())
            }),
        card("サイレンスビロウ")
            .usable(enemies)
            .on_self(Joker, |c| {
                for unit in c.theirs().field {
                    c.give(unit, 沈黙)?;
                    c.base_bp(unit, -2000.0)?;
                }
                Ok(())
            }),
        // ---- 女教皇 ----
        card("アビスイミテーション")
            .usable(enemies)
            .on_self(Joker, |c| {
                for unit in c.theirs().field {
                    c.give(unit, 進化禁止)?;
                    c.give(unit, 撤退禁止)?;
                    c.g.death_counter(unit, 1);
                }
                Ok(())
            }),
        card("フォースリべレーション")
            .usable(can_reclaim)
            .on_self(Joker, |c| {
                let trash = c.mine().trash;
                for card in c.random(&trash, 2) {
                    c.relocate(card, Zone::Hand)?;
                }
                c.draw(2);
                Ok(())
            }),
        card("ソウルエクスキューション")
            .usable(enemies)
            .on_self(Joker, |c| {
                let field = c.theirs().field;
                for unit in c.random(&field, 2) {
                    c.give(unit, 沈黙)?;
                }
                Ok(())
            }),
        // ---- 恋人 ----
        card("アナザー×バイザー")
            .usable(|g, me| !g.player(g.owner(me)).hand.is_empty())
            .on_self(Joker, |c| {
                let hand = c.mine().hand;
                let card = c.select(&hand)?;
                if c.info(card).unit() {
                    c.clock(card, 2)?;
                }
                Ok(())
            }),
        card("フェイク×メイク")
            .usable(|g, me| hand_has_room(g, me) && !g.player(g.owner(me)).hand.is_empty())
            .on_self(Joker, |c| {
                let hand = c.mine().hand;
                let card = c.select(&hand)?;
                c.g.make_copy(c.own(), card, Zone::Hand);
                Ok(())
            }),
        card("ティンクル×リンク")
            .usable(always)
            .on_self(Joker, |c| {
                for player in [c.own(), c.opp()] {
                    c.draw_for(player, 5usize.saturating_sub(c.player(player).hand.len()));
                }
                Ok(())
            }),
        // ---- 魔術師 ----
        card("リトルウォンド").usable(always).on_self(Joker, |c| {
            c.cp(c.own(), 8);
            Ok(())
        }),
        card("トリックフィンガー")
            .usable(always)
            .on_self(Joker, |c| {
                c.draw(2);
                Ok(())
            }),
        card("ワンダフルハンド").usable(always).on_self(Joker, |c| {
            c.draw(MAX_HAND - c.mine().hand.len());
            Ok(())
        }),
        // ---- 月 ----
        card("月花熾滅")
            .usable(|g, me| {
                g.player(1 - g.owner(me))
                    .field
                    .iter()
                    .any(|&u| g.lv(u) >= 2)
            })
            .on_self(Joker, |c| {
                let field = c.theirs().field;
                for unit in c.only(&field, |g, u| g.lv(u) >= 2) {
                    c.destroy(unit)?;
                }
                Ok(())
            }),
        card("冥札再臨").usable(can_reclaim).on_self(Joker, |c| {
            let trash = c.mine().trash;
            let card = c.select(&trash)?;
            c.relocate(card, Zone::Hand)
        }),
        card("明天凶殺")
            .usable(|g, me| !g.player(1 - g.owner(me)).hand.is_empty())
            .on_self(Joker, |c| {
                for card in c.theirs().hand {
                    c.destroy(card)?;
                }
                Ok(())
            }),
        // ---- 星 ----
        card("ライズアンドシャイン")
            .usable(anyone)
            .on_self(Joker, |c| {
                for unit in c.units() {
                    c.delete(unit)?;
                }
                Ok(())
            }),
        card("スターインパクト")
            .usable(enemy_trigger)
            .on_self(Joker, |c| {
                for card in c.theirs().trigger {
                    c.relocate(card, Zone::Deck)?;
                }
                Ok(())
            }),
        card("スターライト")
            .usable(|g, me| g.selectable(g.owner(me), OpponentsAny, |g, u| g.info(u).cost <= 5))
            .on_self(Joker, |c| {
                let target = c.pick_if(OpponentsAny, |g, u| g.info(u).cost <= 5)?;
                c.bounce(target, Zone::Hand)
            }),
        // ---- 塔 ----
        card("極意・シュヴァリエドゥーク")
            .usable(ally_selectable)
            .on_self(Joker, |c| {
                for unit in c.pick_n(Owns, 2)? {
                    c.bounce(unit, Zone::Hand)?;
                    let discount = Delta::new(Mod::Cost, -2.0).permanent();
                    c.g.state.push_delta(unit, discount);
                }
                Ok(())
            }),
        card("秘技・エクリプスセイバー")
            .usable(|g, me| !g.player(g.owner(me)).delete.is_empty())
            .on_self(Joker, |c| {
                let deleted = c.mine().delete;
                let card = c.select(&deleted)?;
                c.relocate(card, Zone::Hand)
            }),
        card("奥義・タワーエグゼクト")
            .usable(anyone)
            .on_self(Joker, |c| {
                for unit in c.units() {
                    c.bounce(unit, Zone::Hand)?;
                }
                Ok(())
            }),
    ]
}

fn cheap(g: &Game, uid: u8) -> bool {
    g.info(uid).kind == Kind::Unit && g.info(uid).cost <= 3
}
fn summonable(g: &Game, uid: u8) -> bool {
    g.info(uid).kind == Kind::Unit && g.info(uid).cost <= 7
}
fn enemy_trigger(g: &Game, me: u8) -> bool {
    !g.player(1 - g.owner(me)).trigger.is_empty()
}
fn can_reclaim(g: &Game, me: u8) -> bool {
    hand_has_room(g, me) && !g.player(g.owner(me)).trash.is_empty()
}
