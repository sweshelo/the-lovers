# the-lovers

CODE OF JOKER のシミュレータ [the-fool](https://github.com/sweshelo/the-fool) を、機械学習のために Rust で書き直したエンジンです。
ルールの「正」は TypeScript 版の the-fool です。こちらは同じ乱数と同じ選択を与えれば同じ盤面になることを目標とし、差分テストで確かめています。

## 使い方

Rust だけでビルドできます（サブモジュールや Bun は不要です）。

```bash
cargo test --release
```

```bash
# ランダム対ランダムの速度: 秒数、スレッド数、選択の受け渡し方（inline / tape）
cargo run --release -- bench 8 4 tape
```

ライブラリとしての入口は `Game::new(&mut State, &Db, &mut dyn Agent)` です。`legal_actions` で合法手を列挙し、`act` で 1 手進めます。
効果の途中の選択は `Agent::choose` に渡されます。

- `Inline`: その場で答えを返す。ランダムプレイ向け。
- `Tape`: 答えがまだない選択に当たると `Err(Stop::NeedChoice)` で中断する。答えを足して、手の先頭からやり直す。推論をまとめて行う学習や探索向け。

`State` はポインタを持たない固定長のデータなので、そのまま複製できます。繰り返し複製するときは `clone_from` が速いです。

## 構成

| 場所 | 内容 |
| --- | --- |
| `src/state.rs` | 盤面 |
| `src/game.rs` | 手番の進行、操作、合法手 |
| `src/resolve.rs` | イベントの解決（the-fool の `Stack`） |
| `src/effect.rs` | 破壊、ダメージ、BP の増減など（the-fool の `Effect`） |
| `src/ctx.rs` | カード効果を書くための道具（the-fool の `EffectHelper` と `System`） |
| `src/cards/` | カードごとの効果。弾ごとに 1 ファイル |
| `src/replay.rs` | 差分テスト |
| `tools/dump.ts` | the-fool で自己対戦を行い、差分テスト用に書き出すスクリプト |
| `data/cards.tsv` | the-fool のカタログから書き出したカードの一覧 |
| `data/ported.txt` | 効果を移植済みのカード |

## 移植の範囲

効果を移植済みのカードは `data/ported.txt` にあります（効果が共通の再録は代表の ID だけを載せています）。
未移植のカードもカタログには載っているのでデッキに入れられますが、効果は何も起きません。学習に使う前に `Info::ported` を確認してください。

「【機械】のカードをランダムに作る」のような効果は、その種族のカードすべてを必要とします。そうした効果を移植するときは、対象の種族もまとめて移植します。
同じ理由で、次のカードはあえて移植していません。

| カード | 作られるカード |
| --- | --- |
| PR-216 ぶくなぎ綾花 | ジョーカーとウィルスを除く全カード |
| 2-3-152 アンデッドパレード | 【不死】のすべて |

## 差分テスト

the-fool をこのリポジトリと同じ階層に置き、`bun install` とサブモジュールの初期化を済ませておきます。

```bash
bun tools/dump.ts --out dump/a.txt --games 300 --seed 1
```

```bash
cargo run --release -- verify dump/a.txt
```

1 手ごとに、合法手であること、選択肢、乱数の消費数、手の後の盤面（両者の全領域、BP、キーワード、補正の数など）を比べます。
決着がついた手だけは勝者と理由を比べます。the-fool は決着後も残りの処理を続けるためです。

書き出しスクリプトは the-fool のソースを変更しません。速度のための差し替えは実行時に行い、`--original` で外せます。
山札の最初の切り方だけは、乱数の消費を再現できるように常に差し替えています。

高速化のように挙動を変えない変更では、変更の前後で次の出力が同じになることも確かめます。決まった対局を行い、全手の盤面のハッシュを出します。

```bash
cargo run --release -- digest 10000 1
```

常時効果（`field` / `hand`）は、盤面が変わっていなければかけ直しを省きます。
そのため、結果は盤面だけで決まるように書き、盤面の書き換えは `card_mut` や `push_delta` などを通します。
`debug_assertions` を有効にしてビルドすると、省いた処理も実行し、盤面が変わらないことを検査します。

## カードを移植する

1. the-fool の `src/game-data/effects/cards/<ID>.ts` を読み、`src/cards/` の該当する弾に `card("<ID>")` を足す。効果が共通の再録は 1 度だけでよい。
2. `cargo run --release -- ported > data/ported.txt`
3. `bun tools/dump.ts --focus <ID>,<ID> ...` でそのカードを多く含む対局を書き出し、`verify` で確かめる。

the-fool の挙動は、不具合に見えるものも含めてそのまま写します。直すときは the-fool を先に直します。
