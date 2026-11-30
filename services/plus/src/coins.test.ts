import { beforeEach, describe, expect, it } from 'vitest';
import { bytesOf, CHAINS, COIN_GRACE, coinsFor, coinsOn, dollars, forgetRate, quote, scan, unitsOf, type CoinEnv, type Deps } from './coins';

// A D1 for the tests: node:sqlite behind the few calls this code makes.
type Sqlite = { prepare(sql: string): { get(...a: unknown[]): unknown; all(...a: unknown[]): unknown[]; run(...a: unknown[]): { changes: number } }; exec(sql: string): void };
const { DatabaseSync } = (await import(/* @vite-ignore */ 'node:' + 'sqlite')) as { DatabaseSync: new (path: string) => Sqlite };
const SCHEMA = (await import(/* @vite-ignore */ 'node:' + 'fs')).readFileSync(new URL('../schema.sql', (import.meta as unknown as { url: string }).url), 'utf8') as string;

function fakeD1(): D1Database {
  const db = new DatabaseSync(':memory:');
  db.exec(SCHEMA);
  const statement = (sql: string, args: unknown[] = []) => ({
    bind: (...next: unknown[]) => statement(sql, next),
    first: async () => (db.prepare(sql).get(...args) as unknown) ?? null,
    all: async () => ({ results: db.prepare(sql).all(...args), success: true }),
    run: async () => ({ meta: { changes: db.prepare(sql).run(...args).changes } }),
  });
  return {
    prepare: (sql: string) => statement(sql),
    batch: async (list: { run(): Promise<unknown> }[]) => {
      const out = [];
      for (const s of list) out.push(await s.run());
      return out;
    },
  } as unknown as D1Database;
}

const OURS = '0x00000000000000000000000000000000000000AB';
const HOUR = 3600_000;
const START = Date.parse('2026-11-30T06:00:00Z');
const HEAD = 1_000_000;
let now: number;
let env: CoinEnv;
let logs: Record<string, unknown>[];
let blockTime: number;
let rate: string | null;
let nodeDown: boolean;
let calls: { method: string; url: string; params: unknown[] }[];

const deps: Deps = {
  now: () => now,
  fetch: (async (input: string, init?: RequestInit) => {
    const url = String(input);
    if (!init?.method) {
      if (rate === null) return new Response('', { status: 500 });
      return Response.json(url.includes('bitkub') ? [{ highest_bid: rate }] : {});
    }
    const { method, params } = JSON.parse(String(init.body)) as { method: string; params: unknown[] };
    calls.push({ method, url, params });
    if (nodeDown) return Response.json({ error: { code: -32005 } });
    if (method === 'eth_blockNumber') return Response.json({ result: `0x${HEAD.toString(16)}` });
    if (method === 'eth_getBlockByNumber') return Response.json({ result: { timestamp: `0x${Math.floor(blockTime / 1000).toString(16)}` } });
    const filter = params[0] as { address: string[]; fromBlock: string; toBlock: string };
    const at = (hex: unknown) => parseInt(String(hex), 16);
    return Response.json({ result: logs.filter((l) => at(l.blockNumber) >= at(filter.fromBlock) && at(l.blockNumber) <= at(filter.toBlock)) });
  }) as unknown as typeof fetch,
};

const topic = (address: string) => `0x${address.slice(2).padStart(64, '0')}`;
function log(raw: bigint, over: Record<string, unknown> = {}) {
  return {
    address: CHAINS.bsc.tokens[0]!.address,
    topics: ['0xddf252ad1be2c89b69c2b068fc378daa952ba7f163c4a11628f55a4df523b3ef', topic(`0x${'c'.repeat(40)}`), topic(OURS.toLowerCase())],
    data: `0x${raw.toString(16)}`,
    blockNumber: `0x${(HEAD - 50).toString(16)}`,
    transactionHash: `0x${'d'.repeat(64)}`,
    logIndex: '0x3',
    ...over,
  };
}

async function order(id: string, amount = 199) {
  await env.DB.prepare("INSERT INTO orders (id, owner, tier, amount, cents, status, created) VALUES (?, 'a@example.com', 'plus', ?, 1, 'open', ?)").bind(id, amount, now).run();
  return quote(env, deps, { id, amount, expires: now + HOUR });
}
const wei = (amount: string) => BigInt(Math.round(Number(amount) * 1e6)) * 10n ** 12n;

beforeEach(() => {
  forgetRate();
  now = START;
  blockTime = START + 60_000;
  logs = [];
  rate = '33.80';
  nodeDown = false;
  calls = [];
  env = { DB: fakeD1(), COIN_PAY: 'on', COIN_ADDRESS_BSC: OURS, COIN_FEE_PERCENT: '10' };
});

describe('the switch', () => {
  it('needs "on" and a whole address', () => {
    expect(coinsOn(env)).toBe(true);
    expect(coinsOn({ ...env, COIN_PAY: 'off' })).toBe(false);
    expect(coinsOn({ ...env, COIN_ADDRESS_BSC: '0x123' })).toBe(false);
  });
});

describe('a TRON address', () => {
  const TRON = 'TFiZHSMXWBtrZJQRgjsTmMMrW6cjsqqFRS';
  it('becomes the bytes of the logs', () => {
    expect(bytesOf('tron', TRON)).toBe('3f0b723802df62d2dadf86c3152f785627cde45a');
    expect(`0x${bytesOf('tron', 'TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t')}`).toBe(CHAINS.tron.tokens[0]!.address);
    expect(bytesOf('tron', OURS)).toBeNull();
    expect(bytesOf('bsc', TRON)).toBeNull();
  });
  it('is read and paid like the others', async () => {
    env = { DB: env.DB, COIN_PAY: 'on', COIN_ADDRESS_TRON: TRON };
    const q = (await order('order00001'))!;
    expect(q.options).toMatchObject([{ chain: 'tron', symbol: 'USDT', address: TRON }]);
    const raw = BigInt(Math.round(Number(q.amount) * 1e6));
    logs = [log(raw, { address: CHAINS.tron.tokens[0]!.address, topics: [log(0n).topics[0], topic(`0x${'c'.repeat(40)}`), topic('0x3f0b723802df62d2dadf86c3152f785627cde45a')] })];
    expect((await scan(env, deps))[0]?.payer).toMatch(/^USDT tron/);
  });
});

describe('the least order', () => {
  it('keeps an order under the least deposit away from coins', () => {
    const least = { ...env, COIN_MIN_BAHT: '45' };
    expect(coinsFor(least, 20)).toBe(false);
    expect(coinsFor(least, 49)).toBe(true);
    expect(coinsFor({ ...least, COIN_PAY: 'off' }, 49)).toBe(false);
  });
});

describe('the quote', () => {
  it('adds the fee, rounds up to the cent, and tags it', async () => {
    const q = (await order('order00001'))!;
    // 199 + 10% = 218.90 baht at 33.80 = 6.4763…, so 6.48 and a tag under a cent.
    expect(Number(q.amount)).toBeGreaterThan(6.48);
    expect(Number(q.amount)).toBeLessThan(6.49);
    expect(q).toMatchObject({ baht: 199, fee: 10, rate: 33.8 });
    expect(q.options.map((o) => `${o.chain} ${o.symbol}`)).toEqual(['bsc USDT', 'bsc USDC']);
  });
  it('is the same when asked again', async () => {
    const q = (await order('order00001'))!;
    rate = '30.00';
    forgetRate();
    expect((await quote(env, deps, { id: 'order00001', amount: 199, expires: now + HOUR }))!.amount).toBe(q.amount);
  });
  it('gives 99 orders 99 amounts, and the next one none until one is free', async () => {
    const seen = new Set<string>();
    for (let i = 0; i < 99; i++) seen.add((await order(`order${String(i).padStart(5, '0')}`))!.amount);
    expect(seen.size).toBe(99);
    expect(await order('order99999')).toBeNull();
    now += HOUR + COIN_GRACE + 1;
    expect(await quote(env, deps, { id: 'order99999', amount: 199, expires: now + HOUR })).not.toBeNull();
  });
  it('refuses without a plausible rate', async () => {
    rate = '3.38';
    expect(await order('order00001')).toBeNull();
    rate = null;
    expect(await order('order00002')).toBeNull();
  });
  it('keeps amounts whole', () => {
    expect(dollars(6_480_100)).toBe('6.4801');
    expect(unitsOf(6_480_100n * 10n ** 12n, 18)).toBe(6_480_100);
    expect(unitsOf(6_480_100n * 10n ** 12n + 1n, 18)).toBeNull();
    expect(unitsOf(6_480_100n, 6)).toBe(6_480_100);
  });
});

describe('the scan', () => {
  it('asks no chain while no order waits', async () => {
    expect(await scan(env, deps)).toEqual([]);
    expect(calls).toEqual([]);
  });
  it('finds the transfer of the exact amount', async () => {
    const q = (await order('order00001'))!;
    logs = [log(wei(q.amount))];
    const due = await scan(env, deps);
    expect(due).toEqual([{ ref: `coin:bsc:0x${'d'.repeat(64)}:3`, orderId: 'order00001', payer: `USDT bsc 0x${'c'.repeat(40)}` }]);
  });
  it('takes either token', async () => {
    const q = (await order('order00001'))!;
    logs = [log(wei(q.amount), { address: CHAINS.bsc.tokens[1]!.address })];
    expect((await scan(env, deps))[0]?.payer).toMatch(/^USDC bsc/);
  });
  it.each([
    ['another amount', (raw: bigint) => log(raw - 10n ** 14n)],
    ['a hair more', (raw: bigint) => log(raw + 1n)],
    ['a token that is not ours', (raw: bigint) => log(raw, { address: `0x${'e'.repeat(40)}` })],
    ['another receiver', (raw: bigint) => log(raw, { topics: [log(0n).topics[0], topic(OURS), topic(`0x${'1'.repeat(40)}`)] })],
    ['a removed log', (raw: bigint) => log(raw, { removed: true })],
    ['an unconfirmed block', (raw: bigint) => log(raw, { blockNumber: `0x${(HEAD - 5).toString(16)}` })],
  ])('does not pay with %s', async (_name, make) => {
    const q = (await order('order00001'))!;
    logs = [make(wei(q.amount))];
    expect(await scan(env, deps)).toEqual([]);
  });
  it('keeps a transfer that names no order for the admin page', async () => {
    const q = (await order('order00001'))!;
    logs = [log(wei(q.amount) - 10n ** 17n)];
    await scan(env, deps);
    expect(await env.DB.prepare('SELECT COUNT(*) AS n FROM coin_transfers WHERE order_id IS NULL').first()).toMatchObject({ n: 1 });
  });
  it('does not pay with a transfer older than the quote, or after its reservation', async () => {
    const q = (await order('order00001'))!;
    logs = [log(wei(q.amount))];
    blockTime = START - 10 * 60_000;
    expect(await scan(env, deps)).toEqual([]);
    blockTime = START + HOUR + COIN_GRACE + 60_000;
    logs = [log(wei(q.amount), { logIndex: '0x9' })];
    now += 10_000;
    expect(await scan(env, deps)).toEqual([]);
  });
  it('pays an order that expired while the transfer was on its way', async () => {
    const q = (await order('order00001'))!;
    now += HOUR + 20 * 60_000;
    blockTime = now - 60_000;
    logs = [log(wei(q.amount))];
    // A first scan this late reads the hours in pieces, one a turn.
    let due = await scan(env, deps);
    for (let turn = 0; turn < 10 && !due.length; turn++) {
      now += 10_000;
      due = await scan(env, deps);
    }
    expect(due[0]?.orderId).toBe('order00001');
  });
  it('gives an unsettled payment again, and a settled one never', async () => {
    const q = (await order('order00001'))!;
    logs = [log(wei(q.amount))];
    expect(await scan(env, deps)).toHaveLength(1);
    expect(await scan(env, deps)).toHaveLength(1);
    await env.DB.prepare("UPDATE coin_transfers SET order_id = 'order00001'").run();
    await env.DB.prepare("UPDATE orders SET status = 'paid'").run();
    now += 10_000;
    expect(await scan(env, deps)).toEqual([]);
  });
  it('reads a chain once for many pages', async () => {
    await order('order00001');
    await scan(env, deps);
    const n = calls.length;
    await scan(env, deps);
    expect(calls.length).toBe(n);
  });
  it('survives a node that does not answer, and reads what it missed later', async () => {
    const q = (await order('order00001'))!;
    logs = [log(wei(q.amount))];
    nodeDown = true;
    expect(await scan(env, deps)).toEqual([]);
    nodeDown = false;
    now += 10_000;
    expect(await scan(env, deps)).toHaveLength(1);
  });
  it('goes to the next node when one refuses, and never mixes two', async () => {
    const q = (await order('order00001'))!;
    logs = [log(wei(q.amount))];
    const refuse: Deps = {
      now: deps.now,
      fetch: (async (input: string, init?: RequestInit) =>
        String(input) === CHAINS.bsc.rpc[0] && String(init?.body).includes('eth_getLogs')
          ? Response.json({ error: { code: -32005 } }, { status: 429 })
          : deps.fetch(input, init)) as unknown as typeof fetch,
    };
    expect(await scan(env, refuse)).toHaveLength(1);
    expect(calls.filter((c) => c.method === 'eth_blockNumber').map((c) => c.url)).toEqual(CHAINS.bsc.rpc.slice(0, 2));
    expect(new Set(calls.filter((c) => c.method === 'eth_getLogs').map((c) => c.url))).toEqual(new Set([CHAINS.bsc.rpc[1]]));
  });
  it('never asks for more blocks than a node gives, and goes on where it stopped', async () => {
    await order('order00001');
    now += 2.9 * HOUR;
    await scan(env, deps);
    const spans = calls.filter((c) => c.method === 'eth_getLogs').map((c) => c.params[0] as { fromBlock: string; toBlock: string });
    expect(spans.length).toBeLessThanOrEqual(3);
    for (const s of spans) expect(parseInt(s.toBlock, 16) - parseInt(s.fromBlock, 16)).toBeLessThan(900);
    const last = parseInt(spans.at(-1)!.toBlock, 16);
    calls = [];
    now += 10_000;
    await scan(env, deps);
    const first = calls.find((c) => c.method === 'eth_getLogs')!.params[0] as { fromBlock: string };
    expect(parseInt(first.fromBlock, 16)).toBeLessThanOrEqual(last);
    expect(parseInt(first.fromBlock, 16)).toBeGreaterThan(last - 700);
  });
});
