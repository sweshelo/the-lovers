/**
 * TS 版エンジン（the-fool）で自己対戦を行い、1 手ごとの状態を書き出す。
 * Rust 版は `the-lovers verify` でこれを再生し、同じ状態になるか確かめる。
 *
 * the-fool をこのリポジトリと同じ階層に置き、`bun install` とサブモジュールの初期化を済ませておく。
 *
 *   bun tools/dump.ts --cards data/cards.tsv                                カードの一覧だけを書き出す
 *   bun tools/dump.ts --out dump/a.txt --games 300                  移植済みカードのランダムデッキ
 *   bun tools/dump.ts --out dump/a.txt --games 300 --decks d.json   移植済みカードだけで組まれた実デッキ
 *
 * --focus 2-0-121,PR-244 を付けると、ランダムデッキの 4 割と（あれば）ジョーカーをそのカードで埋める。
 * --original を付けると、速度のための差し替えをせず、元のエンジンのまま実行する（約 10 倍遅い）。
 */
import { resolve } from 'path';
import { parseArgs } from 'util';
import type { Message } from '@/submodule/suit/types/message/message';
import type { KeywordEffect } from '@/submodule/suit/types/game/card';
import type { Core } from '@/package/core';
import type { Card as CardType } from '@/package/core/class/card';
import type { Player as PlayerType } from '@/package/core/class/Player';

const { values: args } = parseArgs({
  options: {
    cards: { type: 'string' },
    out: { type: 'string' },
    games: { type: 'string', default: '100' },
    seed: { type: 'string', default: '1' },
    decks: { type: 'string' },
    ported: { type: 'string', default: 'data/ported.txt' },
    focus: { type: 'string', default: '' },
    original: { type: 'boolean', default: false },
  },
});

// エンジンは設定ファイルを作業ディレクトリから読むため、the-fool に移ってから読み込む
const here = process.cwd();
const local = (path: string) => resolve(here, path);
process.chdir(new URL('../../the-fool', import.meta.url).pathname);

// ---- 時間と乱数とログを差し替える（エンジンを import する前に行う） ----
let seed = Number(args.seed) >>> 0;
const random = () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const pick = <T>(items: readonly T[]): T | undefined => items[Math.floor(random() * items.length)];

/** エンジンが消費した乱数と、選択への答え */
let consumed: number[] = [];
let answers: string[] = [];
const engineRandom = () => {
  const value = random();
  consumed.push(value);
  return value;
};
Math.random = engineRandom;

const print = console.log.bind(console);
const errors = new Map<string, number>();
console.log = () => {};
console.warn = () => {};
console.error = (...data: unknown[]) => {
  const error = data.find(item => item instanceof Error);
  const key = error instanceof Error ? error.message : String(data[0]);
  errors.set(key, (errors.get(key) ?? 0) + 1);
};

const { default: catalog } = await import('@/game-data/catalog');
const { applyEffectsToCatalog, System, EffectHelper } = await import('@/game-data/effects');
const { Core: CoreClass } = await import('@/package/core');
const { Player } = await import('@/package/core/class/Player');
const { Card, Unit, Evolve } = await import('@/package/core/class/card');
const { Atom } = await import('@/package/core/class/card/Atom');
const { Room } = await import('@/package/server/room/room');
const { config } = await import('@/config');
const { JOKER_GAUGE_AMOUNT } = await import('@/submodule/suit/constant/joker');
await applyEffectsToCatalog();

// ---- カードの一覧 ----
const effectsDir = new URL(import.meta.resolve('@/game-data/effects/cards/1-0-019.ts'));

/** 効果の実体があるカードの ID。別のカードの効果を再エクスポートしていればたどる */
async function effectOf(id: string): Promise<string> {
  const file = Bun.file(new URL(`./${encodeURIComponent(id)}.ts`, effectsDir));
  if (!(await file.exists())) return id;
  const origin = (await file.text()).match(/(?:im|ex)port \{ effects \} from '\.\/([^']+?)(?:\.ts)?'/)?.[1];
  return origin ? effectOf(origin) : id;
}
const reacts = (c: object) =>
  Object.keys(c).some(key => /^(on|check|isBootable|fieldEffect|handEffect)/.test(key));

const entries = [...catalog.values()];
const names = [...new Set(entries.map(c => c.name))];
const cardIndex = new Map(entries.map((c, i) => [c.id, i]));
const effectIds = new Map<string, string>();
for (const c of entries) effectIds.set(c.id, reacts(c) ? await effectOf(c.id) : '-');

function cardLine(c: (typeof entries)[number]): string {
  const min = c.ability?.match(/コストは(\d+)以下にならない/)?.[1];
  const max = c.ability?.match(/コストは(\d+)以上にならない/)?.[1];
  const uses = c.ability?.match(
    /このインターセプト(?:カード)?は(\d+)回使用すると捨札にいく/
  )?.[1];
  return [
    c.id,
    c.type,
    c.color ?? 0,
    c.cost ?? 0,
    min ? Number(min) + 1 : 0,
    max ? Number(max) - 1 : 99,
    ...[0, 1, 2].map(i => c.bp?.[i] ?? 0),
    names.indexOf(c.name),
    c.type === 'intercept' ? (uses ?? 1) : 1,
    c.gauge ? JOKER_GAUGE_AMOUNT[c.gauge] : 0,
    effectIds.get(c.id),
    c.name,
    (c.species ?? []).join(','),
  ].join('\t');
}
if (args.cards) await Bun.write(local(args.cards), `${entries.map(cardLine).join('\n')}\n`);
if (!args.out) process.exit(0);

// ---- エンジンの差し替え ----
System.sleep = () => Promise.resolve();
Object.defineProperty(globalThis, 'setTimeout', {
  value: (callback: () => void) => queueMicrotask(callback),
});

// カードに生成順の番号を振る。Rust 版の `Card::birth` と対応する
const births = new Map<string, number>();
Object.setPrototypeOf(
  Card,
  class extends Atom {
    constructor(owner: PlayerType) {
      super(owner);
      births.set(this.id, births.size);
    }
  }
);

// 山札の並べ替えは `sort(() => Math.random() - 0.5)` で、結果が JS エンジンの実装に依存する。
// 再現できるよう、エンジン内の他の場所と同じシャッフルに置き換える
const { initDeck } = Player.prototype;
Player.prototype.initDeck = function () {
  Math.random = () => 0.5;
  const deck = initDeck.call(this);
  Math.random = engineRandom;
  return EffectHelper.shuffle(deck);
};

if (!args.original) {
  // 結果を変えずに、遅い箇所だけを書き換える
  Object.defineProperty(Card.prototype, 'catalog', {
    get(this: CardType) {
      return catalog.get(this.catalogId);
    },
  });
  let sequence = 0;
  crypto.randomUUID = () => `00000000-0000-0000-0000-${String(++sequence).padStart(12, '0')}`;
}

// ---- 自動応答する Room ----
const uidOf = (id: string) => births.get(id) ?? -1;
const uidsOf = (cards: { id: string }[]) => cards.map(card => uidOf(card.id)).join(',');

class SelfPlayRoom extends Room {
  finished: string | undefined;
  winner: string | undefined;
  redraws: number[] = [];

  override broadcastToAll(message: Message) {
    this.respond(message);
  }
  override broadcastToPlayer(playerId: string, message: Message) {
    this.respond(message, playerId);
  }

  private respond({ payload }: Message, playerId?: string) {
    const { core } = this;
    switch (payload.type) {
      case 'SituationCompleted':
        if (!this.finished) this.winner = payload.winner;
        this.finished ??= payload.reason;
        return;
      case 'MulliganStart':
        queueMicrotask(() => {
          for (const id of core.effectResponses.keys())
            if (id.startsWith(`${core.id}_mulligan_${playerId}_`)) {
              const retry = random() < 0.3;
              if (retry) this.redraws.push(playerId === 'p0' ? 0 : 1);
              return core.handleEffectResponse(id, [retry ? 'retry' : 'done']);
            }
        });
        return;
      case 'DisplayEffect':
        queueMicrotask(() => core.handleContinue(payload.promptId));
        return;
      case 'Choices': {
        const { choices, promptId } = payload;
        const items = choices.items.map((item: { id: string }) => item.id);
        const label = (id: string) => (choices.type === 'option' ? id : uidOf(id));
        const all = items.map(label).join(',');
        const cancelable =
          choices.type === 'intercept' || ('isCancelable' in choices && choices.isCancelable);
        const count = choices.type === 'card' ? (choices.count ?? 1) : 1;
        const answer: string[] = [];
        if (!cancelable || random() < 0.5)
          while (answer.length < count && items.length > 0)
            answer.push(...items.splice(Math.floor(random() * items.length), 1));
        answers.push(`${all}/${answer.map(label).join(',')}`);
        queueMicrotask(() => core.handleEffectResponse(promptId, answer));
        return;
      }
    }
  }
}

// ---- デッキ ----
interface Deck {
  cards: string[];
  jokers: string[];
}
const ported = new Set((await Bun.file(local(args.ported)).text()).split('\n').filter(Boolean));
const playable = (id: string) => {
  const effect = effectIds.get(id);
  return effect !== undefined && (effect === '-' || ported.has(effect));
};

async function loadDecks(path: string): Promise<Deck[]> {
  const decks: Deck[] = (await Bun.file(local(path)).json()).map(
    (d: { cards?: string[]; fixed?: string[]; jokers: string[] }) => ({
      cards: d.cards ?? d.fixed ?? [],
      jokers: d.jokers,
    })
  );
  return decks.filter(d => d.cards.length === 40 && [...d.cards, ...d.jokers].every(playable));
}
const decks = args.decks ? await loadDecks(args.decks) : [];
if (args.decks && decks.length === 0) throw new Error('移植済みカードだけで組まれたデッキがありません');

const pool = entries.filter(c => ported.has(effectIds.get(c.id) ?? '')).map(c => c.id);
const focus = args.focus.split(',').filter(Boolean);
const focusJokers = focus.filter(id => catalog.get(id)?.type === 'joker');
function buildDeck(): Deck {
  const deck = pick(decks);
  if (deck) return deck;
  const of = (type: string, colors: number[]) =>
    pool.filter(id => {
      const c = catalog.get(id);
      return c?.type === type && (type === 'joker' || colors.includes(c.color));
    });
  const take = (from: string[], n: number) =>
    from.length > 0 ? Array.from({ length: n }, () => pick(from) ?? '') : [];
  // 色を揃えないとインターセプトも進化もほとんど使えないため、2 色に絞る
  const colors = [pick([2, 4]) ?? 2, pick([1, 2, 3, 4, 5]) ?? 4, 6];
  const cards = [
    ...take(focus.filter(id => catalog.get(id)?.type !== 'joker'), 16),
    ...take(of('advanced_unit', colors), 5),
    ...take(of('trigger', colors), 6),
    ...take(of('intercept', colors), 8),
  ];
  return {
    cards: [...cards, ...take(of('unit', colors), 40 - cards.length)],
    jokers: take(focusJokers.length > 0 ? focusJokers : of('joker', colors), 2),
  };
}

// ---- 合法手の列挙 ----
type Payload = Message['payload'];

function legalActions(core: Core): Payload[] {
  const player = core.getTurnPlayer();
  const { rule } = core.room;
  const base = { player: player.id, remainingTime: 30 };
  const actions: Payload[] = [];
  for (const card of player.hand) {
    if (player.trigger.length < rule.player.max.trigger)
      actions.push({ type: 'TriggerSet', player: player.id, target: card });
    const same = player.hand.find(
      c => c !== card && c.catalog.name === card.catalog.name && card.lv < 3
    );
    if (same)
      actions.push({
        type: 'Override',
        player: player.id,
        parent: { id: card.id },
        target: { id: same.id },
      });
    if (random() < 0.05) actions.push({ type: 'Discard', player: player.id, target: card });

    if (!(card instanceof Unit)) continue;
    if (card.delta.some(delta => delta.effect.type === 'banned')) continue;
    const mitigate = player.trigger.some(
      c =>
        c.catalog.color === card.catalog.color &&
        (c.catalog.type === 'unit' || c.catalog.type === 'advanced_unit')
    );
    if (card.currentCost - (mitigate ? 1 : 0) > player.cp.current) continue;
    if (card instanceof Evolve) {
      for (const source of player.field)
        if (
          source.catalog.color === card.catalog.color &&
          !source.catalog.species?.includes('ウィルス') &&
          !source.hasKeyword('進化禁止')
        )
          actions.push({
            type: 'EvolveDrive',
            ...base,
            target: { id: card.id },
            source: { id: source.id },
          });
    } else if (player.field.length < rule.player.max.field) {
      actions.push({ type: 'UnitDrive', ...base, target: { id: card.id } });
    }
  }
  const canAttack = !(rule.system.handicap.attack && core.turn === 1);
  for (const unit of player.field) {
    if (canAttack && unit.active && !unit.hasKeyword('行動制限') && !unit.hasKeyword('攻撃禁止'))
      actions.push({ type: 'Attack', ...base, target: unit });
    if (unit.canBoot) actions.push({ type: 'Boot', ...base, target: unit });
    if (
      random() < 0.05 &&
      !unit.hasKeyword('撤退禁止') &&
      !unit.catalog.species?.includes('ウィルス')
    )
      actions.push({ type: 'Withdrawal', player: player.id, target: unit });
  }
  for (const joker of player.joker.card)
    if (joker.isAvailable) actions.push({ type: 'JokerDrive', ...base, target: { id: joker.id } });
  return actions;
}

// ---- 書き出し ----
/** Rust 版の `Keyword` と同じ並び */
const keywords: KeywordEffect[] = [
  '行動制限', '不屈', '貫通', '無我の境地', '固着', '加護', '次元干渉', '呪縛', '不滅', '王の治癒力',
  '秩序の盾', '沈黙', '強制防御', '攻撃禁止', '防御禁止', '破壊効果耐性', '消滅効果耐性', '進化禁止',
  'セレクトハック', '狂戦士', '神託', 'オーバーヒート', '沈黙効果耐性', '撤退禁止', '起動',
];
const bit = (value: unknown) => (value ? 1 : 0);

function snapshot(core: Core): string {
  const kept = (cards: CardType[]) =>
    cards
      .map(c => [uidOf(c.id), cardIndex.get(c.catalogId), c.lv, c.currentCost, c.delta.length].join(':'))
      .join(',');
  const players = core.players.map(p =>
    [
      p.life.current,
      p.cp.current,
      p.joker.gauge,
      p.purple ?? 0,
      kept(p.hand),
      p.field
        .map(u =>
          [
            uidOf(u.id),
            cardIndex.get(u.catalogId),
            u.lv,
            u.bp,
            u.currentBP,
            [u.active, u.overclocked, u.isCopy, u.isBooted].map(bit).join(''),
            u.delta.length,
            keywords.reduce((bits, k, i) => bits | (bit(u.hasKeyword(k)) << i), 0),
          ].join(':')
        )
        .join(','),
      kept(p.trigger),
      uidsOf(p.trash),
      uidsOf(p.delete),
      uidsOf(p.called),
      p.deck.map(c => (c.lv > 1 ? `${uidOf(c.id)}*${c.lv}` : uidOf(c.id))).join(','),
    ].join('|')
  );
  return `${core.turn} ${players.join(' ')}`;
}

const lines: string[] = [];
/** 直前の操作で消費した乱数・選択と、操作後の状態を書き出す */
function record(core: Core, action: string) {
  lines.push(`A ${action}`, `R ${consumed.join(',')}`, `P ${answers.join(';')}`);
  lines.push(`S ${snapshot(core)}`);
  consumed = [];
  answers = [];
}

let turns = 0;
async function play() {
  const room = new SelfPlayRoom('dump', structuredClone(config.game));
  room.sync = () => {};
  room.soundEffect = () => {};
  room.visualEffect = () => {};
  const core: Core = new CoreClass(room);
  room.core = core;
  for (const id of ['p0', 'p1'])
    core.players.push(new Player({ id, name: id, deck: buildDeck() }, core));
  core.firstPlayerIndex = random() < 0.5 ? 0 : 1;

  // 番号を「山札の上から順、続けてジョーカー」に振り直し、山札の作り直しも同じ並びから始める
  births.clear();
  for (const p of core.players) {
    p.library = p.deck.map(c => c.catalogId);
    for (const card of [...p.deck, ...p.joker.card]) births.set(card.id, births.size);
  }
  const list = (cards: CardType[]) => cards.map(c => cardIndex.get(c.catalogId)).join(',');
  const sides = core.players.map(p => `${list(p.deck)} ${list(p.joker.card)}`);
  lines.push(`G ${core.firstPlayerIndex} ${sides.join(' ')}`);
  consumed = [];
  answers = [];
  await core.start();
  record(core, `Start ${room.redraws.join(',')}`);

  // 試合ごとに打ち方を変え、起こりにくい状況（手札が満杯、レベル 3、長期戦など）も踏ませる
  const habits = new Map<Payload['type'], number>();
  const weight = ({ type }: Payload) => {
    const known = habits.get(type) ?? Math.exp(random() * 4 - 2);
    habits.set(type, known);
    return known;
  };
  const choose = (actions: Payload[]) => {
    let rest = random() * actions.reduce((sum, action) => sum + weight(action), 0);
    return actions.find(action => (rest -= weight(action)) < 0);
  };
  const patience = 0.03 + random() * 0.25;

  let inTurn = 0;
  let turn = core.turn;
  while (!room.finished) {
    if (core.turn !== turn) {
      turn = core.turn;
      inTurn = 0;
    }
    const actions = legalActions(core);
    const end: Payload = { type: 'TurnEnd', remainingTime: 30 };
    const payload =
      actions.length === 0 || inTurn++ > 40 || random() < patience ? end : (choose(actions) ?? end);
    try {
      await core.handleMessage({ action: { type: 'game', handler: 'core' }, payload });
    } catch (error) {
      // Terminate は resolveStack の外側の Stack からここまで届く
      if (!room.finished) console.error(error);
    }
    if (room.finished) lines.push(`E ${room.finished} ${room.winner ?? '-'}`);
    const cards: { id: string }[] = [];
    if (payload.type === 'Override') cards.push(payload.parent);
    if ('target' in payload) cards.push(payload.target);
    if (payload.type === 'EvolveDrive') cards.push(payload.source);
    record(core, `${payload.type} ${uidsOf(cards)}`);
  }
  turns += core.turn;
  await room.dispose();
}

const games = Number(args.games);
for (let i = 0; i < games; i++) await play();
await Bun.write(local(args.out), `${lines.join('\n')}\n`);
print(
  JSON.stringify({
    games,
    decks: decks.length,
    turnsPerGame: +(turns / games).toFixed(1),
    errors: [...errors].sort((a, b) => b[1] - a[1]).slice(0, 8),
  })
);
process.exit(0);
