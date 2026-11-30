/**
 * Payment in USDT or USDC, straight to GRKU's own addresses: no gateway, no transaction hash to
 * paste. An order gets one amount in dollars, to four decimals, that no other order waits for; a
 * transfer of exactly that amount of any token in CHAINS to our address pays it. The Worker reads
 * the Transfer logs of the official token contracts from public nodes: while a page waits for its
 * order, and once a minute from the cron trigger while any order waits.
 *
 * Every transfer that arrives is kept in `coin_transfers`; one that names no order (an exchange took
 * its fee out of the amount, or it came too late) waits there for the admin page to settle by hand.
 *
 * The address may be a deposit address of an exchange. A transfer between two accounts of one
 * exchange usually never reaches the chain, so the page warns about it (COIN_EXCHANGE).
 */

export interface CoinEnv {
  DB: D1Database;
  /** "on" offers USDT and USDC for each chain below that has an address. */
  COIN_PAY?: string;
  COIN_ADDRESS_BSC?: string;
  COIN_ADDRESS_TRON?: string;
  COIN_ADDRESS_ETHEREUM?: string;
  COIN_ADDRESS_BASE?: string;
  COIN_ADDRESS_POLYGON?: string;
  /** The exchange that the addresses belong to, as the page names it; empty for an own wallet. */
  COIN_EXCHANGE?: string;
  /** Percent on top of the price for a payment in USDT or USDC; the page shows it. */
  COIN_FEE_PERCENT?: string;
  /** No coins for an order under this many baht (the least deposit of an exchange). */
  COIN_MIN_BAHT?: string;
  /** More nodes to ask first, comma-separated (a private URL with a key belongs in a secret). */
  COIN_RPC_BSC?: string;
  COIN_RPC_TRON?: string;
  COIN_RPC_ETHEREUM?: string;
  COIN_RPC_BASE?: string;
  COIN_RPC_POLYGON?: string;
}

export type ChainId = 'bsc' | 'tron' | 'ethereum' | 'base' | 'polygon';
export type Symbol = 'USDT' | 'USDC';

interface Chain {
  name: string;
  /** The name on a button, and the token standard as exchanges write it. */
  short: string;
  standard: string;
  /** The least blocks on top of a transfer before it counts. */
  confirmations: number;
  /** Milliseconds per block, on the low side: how far back a first scan looks. */
  blockMs: number;
  /** Free public nodes, checked from a Worker on 2026-11-30: many refuse Cloudflare's shared addresses. */
  rpc: string[];
  /** Blocks of one eth_getLogs. */
  span: number;
  /** Blocks read again on every scan, in case a node answered before it had them. */
  overlap: number;
  tokens: { symbol: Symbol; address: string; decimals: number }[];
}

/** The contracts: checked on chain (symbol and decimals) on 2026-11-30. Not the bridged USDC.e of Polygon. */
export const CHAINS: Record<ChainId, Chain> = {
  bsc: {
    name: 'BNB Smart Chain (BEP20)',
    short: 'BNB Chain',
    standard: 'BEP20',
    confirmations: 20,
    blockMs: 400,
    span: 900,
    overlap: 600,
    rpc: ['https://rpc-bsc.48.club', 'https://bsc.api.pocket.network', 'https://bsc-rpc.publicnode.com'],
    tokens: [
      { symbol: 'USDT', address: '0x55d398326f99059ff775485246999027b3197955', decimals: 18 },
      { symbol: 'USDC', address: '0x8ac76a51cc950d9822d68b83fe1ad97b32cd580d', decimals: 18 },
    ],
  },
  // TRON answers the same requests as the others; its addresses are 41 and the twenty bytes, in base58.
  tron: {
    name: 'TRON (TRC20)',
    short: 'TRON',
    standard: 'TRC20',
    confirmations: 20,
    blockMs: 2900,
    span: 900,
    overlap: 120,
    rpc: ['https://tron-evm-rpc.publicnode.com', 'https://tron.api.pocket.network'],
    tokens: [{ symbol: 'USDT', address: '0xa614f803b6fd780986a42c78ec9c7f77e6ded13c', decimals: 6 }],
  },
  // USDC only: the owner's exchange showed no USDT deposit on Ethereum.
  ethereum: {
    name: 'Ethereum (ERC20)',
    short: 'Ethereum',
    standard: 'ERC20',
    confirmations: 6,
    blockMs: 11_500,
    span: 900,
    overlap: 30,
    rpc: ['https://gateway.tenderly.co/public/mainnet', 'https://rpc.flashbots.net', 'https://rpc.mevblocker.io', 'https://eth.api.pocket.network'],
    tokens: [{ symbol: 'USDC', address: '0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48', decimals: 6 }],
  },
  base: {
    name: 'Base',
    short: 'Base',
    standard: 'Base',
    confirmations: 15,
    blockMs: 1900,
    span: 900,
    overlap: 60,
    rpc: ['https://base-rpc.publicnode.com'],
    tokens: [{ symbol: 'USDC', address: '0x833589fcd6edb6e08f4c7c32d4f71b54bda02913', decimals: 6 }],
  },
  polygon: {
    name: 'Polygon',
    short: 'Polygon',
    standard: 'Polygon',
    confirmations: 20,
    blockMs: 1700,
    span: 900,
    overlap: 60,
    rpc: ['https://polygon-bor-rpc.publicnode.com'],
    tokens: [
      { symbol: 'USDT', address: '0xc2132d05d31c914a87c6611c10748aeb04b58e8f', decimals: 6 },
      { symbol: 'USDC', address: '0x3c499c542cef5e3811e1192ce70d8cc03d5c3359', decimals: 6 },
    ],
  },
};
const CHAIN_IDS = Object.keys(CHAINS) as ChainId[];

/** The fee of a payment in coins, in percent: 0 to 50. */
const feeOf = (env: CoinEnv): number => {
  const fee = Number(env.COIN_FEE_PERCENT || 0);
  return Number.isFinite(fee) && fee >= 0 && fee <= 50 ? fee : 0;
};

/** Units of one dollar: amounts are kept to six decimals, as integers. */
const DOLLAR = 1_000_000;
/** One step of the tag that tells two orders of one price apart: $0.0001. */
const TAG = 100;
/** The tags of one price: $0.0001 to $0.0099, so two prices a cent apart never meet. */
const TAGS = 99;
/** A transfer that the chain took this long after the order closed still pays it, and the amount stays reserved. */
export const COIN_GRACE = 2 * 60 * 60 * 1000;
/** How often the waiting pages of all buyers make one chain be read. */
const SCAN_EVERY = 8_000;
/**
 * The most log requests of one scan of one chain; the next scan goes on from there. Small, so that a
 * scan of three chains and a settlement stay within the 50 requests of Cloudflare's free plan.
 */
const MAX_REQUESTS = 3;
/** Transfers under this are dust: not kept. */
const DUST = DOLLAR / 10;

const TRANSFER = '0xddf252ad1be2c89b69c2b068fc378daa952ba7f163c4a11628f55a4df523b3ef';

export interface Deps {
  now(): number;
  fetch: typeof fetch;
}

const BASE58 = '123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz';

/** The twenty bytes of an address in lower-case hex, as the logs have them: 0x…, or T… of TRON. Null for neither. */
export function bytesOf(chain: ChainId, address: string): string | null {
  if (chain !== 'tron') return /^0x[0-9a-fA-F]{40}$/.test(address) ? address.slice(2).toLowerCase() : null;
  if (!/^T[1-9A-HJ-NP-Za-km-z]{33}$/.test(address)) return null;
  let n = 0n;
  for (const letter of address) n = n * 58n + BigInt(BASE58.indexOf(letter));
  const raw = n.toString(16).padStart(50, '0');
  return raw.length === 50 && raw.startsWith('41') ? raw.slice(2, 42) : null;
}

const addressOf = (env: CoinEnv, chain: ChainId): string | null => {
  const address = { bsc: env.COIN_ADDRESS_BSC, tron: env.COIN_ADDRESS_TRON, ethereum: env.COIN_ADDRESS_ETHEREUM, base: env.COIN_ADDRESS_BASE, polygon: env.COIN_ADDRESS_POLYGON }[chain]?.trim() ?? '';
  return bytesOf(chain, address) ? address : null;
};

const chainsOf = (env: CoinEnv): ChainId[] => (env.COIN_PAY === 'on' ? CHAIN_IDS.filter((chain) => addressOf(env, chain)) : []);

/** Whether the page may offer USDT and USDC. */
export const coinsOn = (env: CoinEnv): boolean => chainsOf(env).length > 0;

/** Whether an order of `baht` may be paid in coins. */
export const coinsFor = (env: CoinEnv, baht: number): boolean => coinsOn(env) && baht >= Number(env.COIN_MIN_BAHT || 0);

// ---- The quote ----------------------------------------------------------------------------------

/** Dollars of an amount in units, with four decimals: exactly what the buyer sends. */
export const dollars = (units: number): string => (units / DOLLAR).toFixed(4);

/** The baht of a dollar, kept for five minutes in this isolate. */
let rateCache: { rate: number; at: number } | null = null;
const plausible = (rate: number) => Number.isFinite(rate) && rate >= 25 && rate <= 45;

export async function thbRate(deps: Deps): Promise<number | null> {
  if (rateCache && deps.now() - rateCache.at < 5 * 60 * 1000) return rateCache.rate;
  const sources: [string, (body: unknown) => number][] = [
    // What the baht market pays for a USDT, then the currency rate of a dollar.
    ['https://api.bitkub.com/api/v3/market/ticker?sym=USDT_THB', (b) => Number((b as { highest_bid?: string }[])[0]?.highest_bid)],
    ['https://open.er-api.com/v6/latest/USD', (b) => Number((b as { rates?: { THB?: number } }).rates?.THB)],
    ['https://api.frankfurter.dev/v1/latest?base=USD&symbols=THB', (b) => Number((b as { rates?: { THB?: number } }).rates?.THB)],
  ];
  for (const [url, read] of sources) {
    try {
      const response = await deps.fetch(url, { signal: AbortSignal.timeout(5000) });
      const rate = response.ok ? read(await response.json()) : NaN;
      if (plausible(rate)) {
        rateCache = { rate, at: deps.now() };
        return rate;
      }
    } catch {
      // The next source.
    }
  }
  // An older rate is better than none for an hour.
  return rateCache && deps.now() - rateCache.at < 60 * 60 * 1000 ? rateCache.rate : null;
}

/** For the tests: forget the rate. */
export const forgetRate = () => void (rateCache = null);

export interface Quote {
  /** What to send, in dollars with four decimals. */
  amount: string;
  /** The price in baht, without the fee. */
  baht: number;
  /** The fee in percent that `amount` holds. */
  fee: number;
  rate: number;
  expires: number;
  exchange: string;
  options: { chain: ChainId; network: string; short: string; standard: string; symbol: Symbol; contract: string; address: string }[];
}

interface QuoteRow {
  order_id: string;
  units: number;
  rate: number;
  fee: number;
  created: number;
  expires: number;
  reserved: number;
}

const quoteRow = (env: CoinEnv, order: string) => env.DB.prepare('SELECT * FROM coin_quotes WHERE order_id = ?').bind(order).first<QuoteRow>();

/**
 * The quote of an open order that ends at `expires`: the one it has, or a new one. Null when no
 * rate answers or every tag of the price is taken.
 */
export async function quote(env: CoinEnv, deps: Deps, order: { id: string; amount: number; expires: number }): Promise<Quote | null> {
  let row = await quoteRow(env, order.id);
  if (!row) {
    const rate = await thbRate(deps);
    if (!rate) return null;
    const now = deps.now();
    const fee = feeOf(env);
    // The price and the fee, up to the next cent, then the tag. The tiny step keeps 5.10 from 5.1000000001.
    const base = Math.ceil((order.amount * (100 + fee)) / rate - 1e-9) * (DOLLAR / 100);
    // The tags that wait, in one query: the free plan gives a request 50. Another order may take the
    // same tag in between, so the insert checks again, and a few tries are enough.
    const taken = await env.DB.prepare('SELECT units FROM coin_quotes WHERE reserved > ? AND units > ? AND units <= ?').bind(now, base, base + TAGS * TAG).all<{ units: number }>();
    const used = new Set((taken.results ?? []).map((r) => r.units));
    const free = Array.from({ length: TAGS }, (_, i) => base + (i + 1) * TAG).filter((units) => !used.has(units));
    for (let attempt = 0; attempt < 4 && free.length && !row; attempt++) {
      const [units] = free.splice(crypto.getRandomValues(new Uint32Array(1))[0]! % free.length, 1) as [number];
      const done = await env.DB.prepare(
        'INSERT INTO coin_quotes (order_id, units, rate, created, expires, reserved, fee) SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7 WHERE NOT EXISTS (SELECT 1 FROM coin_quotes WHERE units = ?2 AND reserved > ?4) ON CONFLICT(order_id) DO NOTHING',
      )
        .bind(order.id, units, rate, now, order.expires, order.expires + COIN_GRACE, fee)
        .run();
      // Ours, or the one that a second request of the same page made first.
      row = done.meta.changes === 1 ? { order_id: order.id, units, rate, fee, created: now, expires: order.expires, reserved: order.expires + COIN_GRACE } : await quoteRow(env, order.id);
    }
    if (!row) return null;
  }
  return {
    amount: dollars(row.units),
    baht: order.amount,
    fee: row.fee,
    rate: row.rate,
    expires: row.expires,
    exchange: env.COIN_EXCHANGE?.trim() ?? '',
    options: chainsOf(env).flatMap((chain) =>
      CHAINS[chain].tokens.map((token) => ({ chain, network: CHAINS[chain].name, short: CHAINS[chain].short, standard: CHAINS[chain].standard, symbol: token.symbol, contract: token.address, address: addressOf(env, chain)! })),
    ),
  };
}

// ---- The chains ---------------------------------------------------------------------------------

interface Log {
  address: string;
  topics: string[];
  data: string;
  blockNumber: string;
  transactionHash: string;
  logIndex: string;
  removed?: boolean;
}

export interface Transfer {
  /** coin:<chain>:<transaction>:<log>, the reference in `slips`. */
  ref: string;
  chain: ChainId;
  symbol: Symbol;
  units: number;
  exact: boolean;
  sender: string;
  time: number;
}

const nodesOf = (env: CoinEnv, chain: ChainId): string[] => {
  const extra = { bsc: env.COIN_RPC_BSC, tron: env.COIN_RPC_TRON, ethereum: env.COIN_RPC_ETHEREUM, base: env.COIN_RPC_BASE, polygon: env.COIN_RPC_POLYGON }[chain] ?? '';
  return [...extra.split(',').map((u) => u.trim()).filter(Boolean), ...CHAINS[chain].rpc];
};

async function rpc<T>(url: string, deps: Deps, method: string, params: unknown[]): Promise<T> {
  const response = await deps.fetch(url, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ jsonrpc: '2.0', id: 1, method, params }),
    signal: AbortSignal.timeout(8000),
  });
  const body = (await response.json().catch(() => ({}))) as { result?: T; error?: { code?: number } };
  if (body.result === undefined || body.result === null) throw new Error(`${method} ${response.status} ${body.error?.code ?? ''}`);
  return body.result;
}

/** Reads one chain from the first node that answers: the head and the logs of one node, never mixed. */
async function scanChain(env: CoinEnv, deps: Deps, chain: ChainId, oldest: number): Promise<void> {
  const failed: string[] = [];
  for (const [index, url] of nodesOf(env, chain).entries()) {
    try {
      return await scanNode(env, deps, chain, oldest, url);
    } catch (error) {
      // Not the URL: it may hold a key.
      failed.push(`${index}: ${error instanceof Error ? error.message.slice(0, 80) : 'failed'}`);
    }
  }
  throw new Error(`${chain} ${failed.join('; ')}`);
}

const hexOf = (n: number) => `0x${n.toString(16)}`;

/** The units (six decimals) of a raw token amount, or null when it is not a whole number of them. */
export function unitsOf(raw: bigint, decimals: number): number | null {
  const scale = 10n ** BigInt(decimals - 6);
  if (raw % scale !== 0n) return null;
  const units = raw / scale;
  return units <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(units) : null;
}

/** Reads one chain from its cursor to the last confirmed block and keeps what arrived. */
async function scanNode(env: CoinEnv, deps: Deps, chain: ChainId, oldest: number, url: string): Promise<void> {
  const { confirmations, blockMs, span, overlap, tokens } = CHAINS[chain];
  const receiver = bytesOf(chain, addressOf(env, chain)!)!;
  const head = parseInt(await rpc<string>(url, deps, 'eth_blockNumber', []), 16) - confirmations;
  const cursor = await env.DB.prepare('SELECT block FROM coin_cursor WHERE chain = ?').bind(chain).first<{ block: number }>();
  // Never further back than the oldest order that waits.
  const floor = head - Math.ceil((deps.now() - oldest) / blockMs) - overlap;
  let from = Math.max(floor, (cursor?.block ?? 0) - overlap, 0);
  const times = new Map<string, number>();
  for (let request = 0; request < MAX_REQUESTS && from <= head; request++) {
    const to = Math.min(from + span - 1, head);
    const logs = await rpc<Log[]>(url, deps, 'eth_getLogs', [
      { address: tokens.map((t) => t.address), topics: [TRANSFER, null, `0x${receiver.padStart(64, '0')}`], fromBlock: hexOf(from), toBlock: hexOf(to) },
    ]);
    const found: Transfer[] = [];
    for (const log of logs) {
      // The node filters; what it answers is still checked: the token, the event, and the receiver.
      const token = tokens.find((t) => t.address === log.address?.toLowerCase());
      if (!token || log.removed || log.topics.length !== 3 || log.topics[0] !== TRANSFER) continue;
      if (log.topics[2]!.slice(-40).toLowerCase() !== receiver) continue;
      const raw = BigInt(log.data);
      const exact = unitsOf(raw, token.decimals);
      const units = exact ?? Number(raw / 10n ** BigInt(token.decimals - 6));
      if (units < DUST) continue;
      if (!times.has(log.blockNumber)) {
        const block = await rpc<{ timestamp: string }>(url, deps, 'eth_getBlockByNumber', [log.blockNumber, false]);
        times.set(log.blockNumber, parseInt(block.timestamp, 16) * 1000);
      }
      found.push({
        ref: `coin:${chain}:${log.transactionHash}:${parseInt(log.logIndex, 16)}`,
        chain,
        symbol: token.symbol,
        units,
        // An amount finer than six decimals names no order.
        exact: exact !== null,
        sender: `0x${log.topics[1]!.slice(-40)}`,
        time: times.get(log.blockNumber)!,
      });
    }
    if (found.length) {
      await env.DB.batch(
        found.map((t) =>
          env.DB.prepare('INSERT OR IGNORE INTO coin_transfers (ref, chain, symbol, units, exact, sender, time, seen) VALUES (?, ?, ?, ?, ?, ?, ?, ?)').bind(t.ref, t.chain, t.symbol, t.units, t.exact ? 1 : 0, t.sender, t.time, deps.now()),
        ),
      );
    }
    await env.DB.prepare('INSERT INTO coin_cursor (chain, block, scanned) VALUES (?1, ?2, 0) ON CONFLICT(chain) DO UPDATE SET block = MAX(block, ?2)').bind(chain, to).run();
    from = to + 1;
  }
}

/** Takes the turn to read `chain`, unless someone read it a moment ago. */
async function takeTurn(env: CoinEnv, deps: Deps, chain: ChainId): Promise<boolean> {
  const now = deps.now();
  await env.DB.prepare('INSERT OR IGNORE INTO coin_cursor (chain, block, scanned) VALUES (?, 0, 0)').bind(chain).run();
  const done = await env.DB.prepare('UPDATE coin_cursor SET scanned = ? WHERE chain = ? AND scanned <= ?').bind(now, chain, now - SCAN_EVERY).run();
  return done.meta.changes === 1;
}

export interface Due {
  ref: string;
  orderId: string;
  payer: string;
}

/**
 * Reads the chains while any order waits, and gives the transfers that pay one: the exact amount,
 * on the chain after the quote was made and before its reservation ended. The caller settles them.
 */
export async function scan(env: CoinEnv, deps: Deps): Promise<Due[]> {
  const now = deps.now();
  const waiting = await env.DB.prepare("SELECT MIN(q.created) AS oldest, COUNT(*) AS n FROM coin_quotes q JOIN orders o ON o.id = q.order_id WHERE q.reserved > ? AND o.status = 'open'")
    .bind(now)
    .first<{ oldest: number | null; n: number }>();
  if (!waiting?.n || waiting.oldest === null) return [];
  for (const chain of chainsOf(env)) {
    try {
      if (await takeTurn(env, deps, chain)) await scanChain(env, deps, chain, waiting.oldest);
    } catch (error) {
      // One chain that does not answer does not stop the others; its cursor waits.
      console.error('coins', error instanceof Error ? error.message : 'failed');
    }
  }
  // From the table, not from this scan, so a settlement that failed once is tried again. Two minutes
  // for the clocks of the chains.
  const due = await env.DB.prepare(
    `SELECT t.ref, t.chain, t.symbol, t.sender, q.order_id FROM coin_transfers t
       JOIN coin_quotes q ON q.units = t.units AND t.time >= q.created - 120000 AND t.time <= q.reserved
       JOIN orders o ON o.id = q.order_id AND o.status = 'open'
     WHERE t.order_id IS NULL AND t.exact = 1 AND q.reserved > ?1 - 86400000 ORDER BY t.time LIMIT 2`,
  )
    .bind(now)
    .all<{ ref: string; chain: string; symbol: string; sender: string; order_id: string }>();
  return (due.results ?? []).map((d) => ({ ref: d.ref, orderId: d.order_id, payer: payerOf(d) }));
}

/** How the books name who paid. */
export const payerOf = (t: { symbol: string; chain: string; sender: string }) => `${t.symbol} ${t.chain} ${t.sender}`;
