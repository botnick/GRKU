/**
 * GRKU Plus: the small service behind the paid tiers of grku.app. A buyer picks a tier on the
 * site, the site opens an order here and shows a PromptPay QR for its amount, the buyer pays with
 * any Thai bank app and uploads the slip, this service verifies the slip with a slip-verification
 * provider (SlipOK or EasySlip), marks the order paid, records what the buyer owns, and answers
 * with a signed key that the site keeps. A key is a bearer for one owner (an email, or an
 * anonymous id); what the owner has is read here each time, so later purchases add up without a
 * new key. An email can ask for a magic link that carries its key to another device.
 *
 * No card data, no gateway: the money goes from the buyer's bank to the PromptPay account, or as
 * USDT or USDC to GRKU's address (src/coins.ts).
 *
 * The same Worker serves the GRKU assistant (src/chat/): it shares the database, the keys, and the
 * Turnstile secret, so a GRKU Plus key raises the assistant's tier without another service.
 */
import { chat, ChatError, d1Store, dayOf, fetchKnowledge, startSession, type ChatDeps, type ChatEnv } from './chat';
import { d1Cache } from './chat/cache';
import { coinsFor, coinsOn, payerOf, quote, scan, type CoinEnv } from './coins';

export interface Env extends ChatEnv, CoinEnv {
  DB: D1Database;
  SITE_URL: string;
  EXTRA_ORIGINS: string;
  PROMPTPAY_ID: string;
  RECEIVER_NAME: string;
  /** The receiver as the page shows it next to the QR: the account holder's name. */
  RECEIVER_DISPLAY: string;
  /** The TrueMoney Wallet phone that receives gift links (อั่งเปา); a secret. Unset: no TrueMoney. */
  TRUEMONEY_PHONE?: string;
  /** "on" offers gift links on the page. Off while TrueMoney's edge answers this Worker with a 403 page. */
  TRUEMONEY_LINKS: string;
  /** The gift proxy in Thailand that calls TrueMoney for this Worker (TrueMoney's edge refuses Workers). */
  ANGPAO_PROXY?: string;
  /** The bearer key of the gift proxy; a secret. Unset: redeem straight at TrueMoney. */
  ANGPAO_PROXY_KEY?: string;
  /** The last digits of the bank accounts that receive the PromptPay money, comma-separated. */
  RECEIVER_ACCOUNTS?: string;
  /** More CORS origins with `*` for one label, such as https://*.grku-site.pages.dev (previews). */
  PREVIEW_ORIGINS?: string;
  SLIP_PROVIDER: 'slipok' | 'easyslip' | 'mock';
  SLIPOK_BRANCH: string;
  SLIPOK_KEY?: string;
  EASYSLIP_KEY?: string;
  KEY_SECRET: string;
  RESEND_KEY?: string;
  MAIL_FROM: string;
  /** The hosting mailbox that sends the mails over SMTP (STARTTLS, AUTH PLAIN); MAIL_PASS is a secret. */
  MAIL_HOST: string;
  MAIL_PORT: string;
  MAIL_USER: string;
  MAIL_PASS?: string;
  /** The password of the admin page (/admin); a secret. Unset: the admin page is closed. */
  ADMIN_PASSWORD?: string;
}

/** The tiers and their prices in baht. The site shows the same table (web/src/plus.ts). */
/** The launch prices, until LAUNCH_ENDS; the site shows the same tables. */
export const LAUNCH_PRICES: Record<string, number> = {
  plus: 199,
  slots25: 79,
  'pack:kodak': 49,
  'pack:fuji': 49,
  'pack:slide': 49,
  'pack:mono': 49,
  'pack:cinema': 49,
  'pack:indie': 49,
  'pack:instant': 49,
};
/** The regular prices, from LAUNCH_ENDS on. */
export const REGULAR_PRICES: Record<string, number> = {
  plus: 299,
  slots25: 119,
  'pack:kodak': 79,
  'pack:fuji': 79,
  'pack:slide': 79,
  'pack:mono': 79,
  'pack:cinema': 79,
  'pack:instant': 79,
  'pack:indie': 79,
};
/** The end of the launch prices: 1 January 2027, 00:00 Bangkok time. */
const LAUNCH_ENDS = Date.parse('2027-01-01T00:00:00+07:00');
/** The prices that hold at `now`. */
const pricesAt = (now = Date.now()) => (now < LAUNCH_ENDS ? LAUNCH_PRICES : REGULAR_PRICES);
/** The least an order can cost after the credit of earlier purchases. */
const MIN_AMOUNT = 20;
/** The free tier: this many looks of the library on the card. */
const FREE_SLOTS = 10;
/** An open order expires after this long. */
const ORDER_TTL = 60 * 60 * 1000;

interface Entitlement {
  packs: string[];
  slots: number;
  plus: boolean;
  paid: number;
}

const FREE: Entitlement = { packs: [], slots: FREE_SLOTS, plus: false, paid: 0 };

export default {
  async fetch(request: Request, env: Env, ctx?: ExecutionContext): Promise<Response> {
    const url = new URL(request.url);
    // The admin page: its own headers, no CORS (src/admin).
    if (url.pathname === '/admin' || url.pathname.startsWith('/admin/')) return adminRoute(request, adminDeps(env));
    const origin = request.headers.get('Origin') ?? '';
    const cors = corsHeaders(origin, env);
    if (request.method === 'OPTIONS') return new Response(null, { status: 204, headers: cors });
    try {
      const response = url.pathname.startsWith('/chat') ? await chatRoute(request, url, env, ctx) : await route(request, url, env, ctx);
      for (const [k, v] of Object.entries(cors)) response.headers.set(k, v);
      return response;
    } catch (error) {
      if (error instanceof ChatError) {
        const headers: Record<string, string> = { ...cors };
        if (typeof error.extra.retryAfter === 'number') headers['Retry-After'] = String(error.extra.retryAfter);
        return json({ error: error.code, ...error.extra }, error.status, headers);
      }
      const message = error instanceof HttpError ? error.message : 'unexpected';
      const status = error instanceof HttpError ? error.status : 500;
      if (status === 500) console.error(error);
      return json({ error: message }, status, cors);
    }
  },
  /** Once a minute: the USDT and USDC of the orders that wait, also when their page is closed. */
  async scheduled(_event: ScheduledController, env: Env): Promise<void> {
    await payCoins(env);
  },
};

function adminDeps(env: Env): AdminDeps {
  return {
    env: env as unknown as AdminEnv,
    now: () => Date.now(),
    sleep: (ms) => new Promise((resolve) => setTimeout(resolve, ms)),
    settleCoin: (ref, orderId) => settleCoin(ref, orderId, env),
    sendKey: async (email) => mailKey(email, await mintKey(email, env), 'admin', env),
  };
}

class HttpError extends Error {
  constructor(
    public status: number,
    message: string,
  ) {
    super(message);
  }
}

function corsHeaders(origin: string, env: Env): Record<string, string> {
  const allowed = [env.SITE_URL, ...(env.EXTRA_ORIGINS ?? '').split(',')].map((o) => o.trim()).filter(Boolean);
  const allow = allowed.includes(origin) || previewOrigin(origin, env.PREVIEW_ORIGINS ?? '') ? origin : allowed[0] ?? '*';
  return {
    'Access-Control-Allow-Origin': allow,
    'Access-Control-Allow-Methods': 'GET, POST, OPTIONS',
    'Access-Control-Allow-Headers': 'Content-Type, Authorization',
    'Access-Control-Expose-Headers': 'Retry-After',
    Vary: 'Origin',
  };
}

/** Whether `origin` matches one of `patterns` (comma-separated, `*` for one DNS label). */
export function previewOrigin(origin: string, patterns: string): boolean {
  return patterns
    .split(',')
    .map((p) => p.trim())
    .filter(Boolean)
    .some((pattern) => {
      const [head, tail] = pattern.split('*');
      if (tail === undefined) return origin === pattern;
      if (!origin.startsWith(head!) || !origin.endsWith(tail)) return false;
      return /^[a-z0-9-]+$/.test(origin.slice(head!.length, origin.length - tail.length));
    });
}

function json(body: unknown, status = 200, headers: Record<string, string> = {}): Response {
  return new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json', ...headers } });
}

async function route(request: Request, url: URL, env: Env, ctx?: ExecutionContext): Promise<Response> {
  const path = url.pathname.replace(/\/+$/, '') || '/';
  if (request.method === 'GET' && path === '/') return json({ service: 'grku-plus', prices: pricesAt(), regular: REGULAR_PRICES, launch_ends: LAUNCH_ENDS, free_slots: FREE_SLOTS });
  if (request.method === 'GET' && path === '/prices') return json({ prices: pricesAt(), regular: REGULAR_PRICES, launch_ends: LAUNCH_ENDS, free_slots: FREE_SLOTS, min_amount: MIN_AMOUNT, methods: { promptpay: !!env.PROMPTPAY_ID, truemoney: !!env.TRUEMONEY_PHONE, coins: coinsOn(env) } });
  if (request.method === 'POST' && path === '/order') return order(request, env);
  if (request.method === 'GET' && path.startsWith('/order/')) return orderStatus(path.slice('/order/'.length), env, ctx);
  if (request.method === 'POST' && path === '/slip') return slip(request, env);
  if (request.method === 'POST' && path === '/angpao') return angpao(request, env);
  if (request.method === 'GET' && path === '/angpao/probe') return angpaoProbe(env);
  if (request.method === 'POST' && path === '/coins') return coins(request, env);
  if (request.method === 'POST' && path === '/magic') return magic(request, env);
  if (request.method === 'GET' && path === '/me') return me(url, env);
  throw new HttpError(404, 'not found');
}

// ---- The assistant -----------------------------------------------------------------------------

/** POST /chat/session and POST /chat: the GRKU assistant (src/chat/index.ts). */
async function chatRoute(request: Request, url: URL, vars: Env, ctx?: ExecutionContext): Promise<Response> {
  const path = url.pathname.replace(/\/+$/, '');
  if (request.method !== 'POST') throw new HttpError(405, 'use POST');
  // The switch and the limits that the admin page set (admin_settings) over the vars.
  const env = await withSettings(vars);
  const deps: ChatDeps = {
    env,
    store: d1Store(env.DB),
    now: () => Date.now(),
    human: (token) => humanToken(token, request, env, 'grku-chat'),
    async plusOwner(key) {
      const owner = await ownerOfKey(key, env).catch(() => null);
      if (!owner) return null;
      // Any purchase counts, as GRKU Studio opens for any purchase (web/src/plus.ts studioUnlocked).
      const owned = await entitlementOf(owner, env);
      return { owner, plus: owned.plus || owned.paid > 0 || owned.packs.length > 0 || owned.slots > FREE_SLOTS };
    },
    fetch: (input, init) => fetch(input, init),
    waitUntil: (promise) => (ctx ? ctx.waitUntil(promise) : void promise),
    knowledge: () => fetchKnowledge(env, (input, init) => fetch(input, init), Date.now()),
    cache: d1Cache(env.DB),
    pricePhase: () => (Date.now() < LAUNCH_ENDS ? 'launch' : 'regular'),
    // For the admin page: the last answer and the last failure of each provider, and the failures of the day.
    providerStatus(provider, ok, code) {
      const now = Date.now();
      const write = ok
        ? env.DB.prepare('INSERT INTO chat_provider (name, model, ok_at) VALUES (?, ?, ?) ON CONFLICT(name, model) DO UPDATE SET ok_at = excluded.ok_at').bind(provider.name, provider.model, now).run()
        : Promise.all([
            env.DB.prepare('INSERT INTO chat_provider (name, model, err_at, err_code) VALUES (?, ?, ?, ?) ON CONFLICT(name, model) DO UPDATE SET err_at = excluded.err_at, err_code = excluded.err_code')
              .bind(provider.name, provider.model, now, code)
              .run(),
            d1Store(env.DB).add(dayOf(now), [{ key: `e:${provider.name}:${code}`, n: 1 }]),
          ]);
      deps.waitUntil(write.catch(() => {}));
    },
  };
  if (path === '/chat/session') return startSession(request, deps);
  if (path === '/chat') return chat(request, deps);
  throw new HttpError(404, 'not found');
}

// ---- Orders -------------------------------------------------------------------------------------

async function order(request: Request, env: Env): Promise<Response> {
  const body = (await request.json().catch(() => ({}))) as { tier?: string; email?: string; key?: string; turnstile?: string };
  if (env.TURNSTILE_SECRET && !(await humanToken(body.turnstile ?? '', request, env))) throw new HttpError(403, 'turnstile failed');
  const tier = body.tier ?? '';
  const price = pricesAt()[tier];
  if (!price) throw new HttpError(400, 'unknown tier');
  // The owner: the key's owner, else the email, else a new anonymous id.
  let owner = body.key ? await ownerOfKey(body.key, env) : null;
  const email = normalizeEmail(body.email);
  if (!owner) owner = email ?? `anon:${randomId()}`;
  if (!env.PROMPTPAY_ID) throw new HttpError(503, 'payments are not set up');
  const owned = await entitlementOf(owner, env);
  if (owned.plus) throw new HttpError(409, 'already plus');
  if (tier.startsWith('pack:') && owned.packs.includes(tier.slice(5))) throw new HttpError(409, 'already owned');
  if (tier === 'slots25' && owned.slots >= 25) throw new HttpError(409, 'already owned');
  // The credit: what was paid before counts toward the library and the slots, not toward a pack.
  const credit = tier === 'plus' || tier === 'slots25' ? owned.paid : 0;
  const amount = Math.max(MIN_AMOUNT, price - credit);
  const id = randomId();
  const now = Date.now();
  // Satang that no other open order of this amount has: the exact amount names this order, so a
  // slip cannot pay the wrong one.
  const taken = await env.DB.prepare('SELECT cents FROM orders WHERE amount = ? AND status = ? AND created > ?').bind(amount, 'open', now - ORDER_TTL).all<{ cents: number }>();
  const used = new Set((taken.results ?? []).map((r) => r.cents));
  const free = Array.from({ length: 99 }, (_, i) => i + 1).filter((c) => !used.has(c));
  if (free.length === 0) throw new HttpError(503, 'too many open orders, try again in a minute');
  const cents = free[crypto.getRandomValues(new Uint32Array(1))[0]! % free.length]!;
  await env.DB.prepare('INSERT INTO orders (id, owner, tier, amount, cents, status, created) VALUES (?, ?, ?, ?, ?, ?, ?)')
    .bind(id, owner, tier, amount, cents, 'open', now)
    .run();
  const exact = exactAmount(amount, cents);
  return json({ order: id, tier, amount: exact, promptpay: promptPayPayload(env.PROMPTPAY_ID, exact), expires: now + ORDER_TTL, receiver: receiverOf(env), angpao: !!env.TRUEMONEY_PHONE && env.TRUEMONEY_LINKS === 'on', coins: coinsFor(env, amount) });
}

/** Whether a Turnstile token from the page stands: Cloudflare's siteverify with our secret. */
async function humanToken(token: string, request: Request, env: Env, action = 'plus-order'): Promise<boolean> {
  if (!token) return false;
  const form = new FormData();
  form.append('secret', env.TURNSTILE_SECRET ?? '');
  form.append('response', token);
  const ip = request.headers.get('CF-Connecting-IP');
  if (ip) form.append('remoteip', ip);
  const response = await fetch('https://challenges.cloudflare.com/turnstile/v0/siteverify', { method: 'POST', body: form }).catch(() => null);
  const result = (await response?.json().catch(() => null)) as { success?: boolean; action?: string; hostname?: string } | null;
  // The token must come from our page on our site: the action the page sets, a hostname of ours.
  const site = new URL(env.SITE_URL).hostname;
  const hosts = [site, `www.${site}`, ...(action === 'grku-chat' ? (env.CHAT_TURNSTILE_HOSTS ?? '').split(',').map((h) => h.trim()).filter(Boolean) : [])];
  return result?.success === true && result.action === action && hosts.includes(result.hostname ?? '');
}

/** The amount to pay for an order: its baht and its satang. */
function exactAmount(baht: number, cents: number): number {
  return Math.round(baht * 100 + (cents ?? 0)) / 100;
}

/** The receiver as the page shows it: the name, and the PromptPay with only its last digits. */
function receiverOf(env: Env): { name: string; account: string } {
  return { name: env.RECEIVER_DISPLAY || env.RECEIVER_NAME || 'GRKU', account: `PromptPay ${'•'.repeat(4)}${env.PROMPTPAY_ID.slice(-4)}` };
}

/**
 * The state of an order, for the page that waits while a phone uploads the slip: `open` with
 * the amount, `paid` with the key (the order id is the 14-character secret of that page), or
 * `expired`.
 */
async function orderStatus(id: string, env: Env, ctx?: ExecutionContext): Promise<Response> {
  const row = await env.DB.prepare('SELECT * FROM orders WHERE id = ?').bind(id).first<{
    id: string; owner: string; tier: string; amount: number; cents: number; status: string; created: number;
  }>();
  if (!row || !/^[a-z0-9]{10,20}$/.test(id)) throw new HttpError(404, 'no such order');
  const exact = exactAmount(row.amount, row.cents);
  // The page asks every few seconds: the chains are read after the answer, so the next one knows.
  if (row.status !== 'paid' && coinsOn(env)) ctx?.waitUntil(payCoins(env).catch((e) => console.error(e)));
  if (row.status === 'paid') return json({ status: 'paid', tier: row.tier, amount: exact, ...(await paidResponse(row.owner, env)) });
  if (Date.now() - row.created > ORDER_TTL) return json({ status: 'expired', tier: row.tier, amount: exact });
  return json({ status: 'open', tier: row.tier, amount: exact, promptpay: promptPayPayload(env.PROMPTPAY_ID, exact), expires: row.created + ORDER_TTL, receiver: receiverOf(env), coins: coinsFor(env, row.amount) });
}

// ---- Slips --------------------------------------------------------------------------------------

interface Slip {
  ref: string;
  amount: number;
  /** The time of the transfer in milliseconds, or 0 when the provider gives none. */
  time: number;
  receiver: string;
  payer: string;
  /** The receiver's account or PromptPay proxy as the slip shows it (masked), when the provider gives it. */
  receiverAccount?: string;
}

async function slip(request: Request, env: Env): Promise<Response> {
  const form = await request.formData().catch(() => null);
  if (!form) throw new HttpError(400, 'send a form');
  const orderId = String(form.get('order') ?? '');
  const file = form.get('file');
  const payload = String(form.get('payload') ?? '');
  const row = await env.DB.prepare('SELECT * FROM orders WHERE id = ?').bind(orderId).first<{
    id: string; owner: string; tier: string; amount: number; cents: number; status: string; created: number;
  }>();
  if (!row) throw new HttpError(404, 'no such order');
  if (row.status === 'paid') return json(await paidResponse(row.owner, env));
  if (Date.now() - row.created > ORDER_TTL) throw new HttpError(410, 'order expired');
  const exact = exactAmount(row.amount, row.cents);
  const verified = await verifySlip(file instanceof File ? file : null, payload, exact, env);
  if (!verified) throw new HttpError(422, 'slip not readable');
  // To the satang: the exact amount is this order's own.
  if (Math.round(verified.amount * 100) !== Math.round(exact * 100)) throw new HttpError(422, `amount ${verified.amount.toFixed(2)} is not ${exact.toFixed(2)}`);
  if (verified.time && verified.time < row.created - 10 * 60 * 1000) throw new HttpError(422, 'slip is older than the order');
  // Some banks give the receiver only in English (Krungsri: MR. THANAWAT C), so RECEIVER_NAME lists
  // each spelling, comma-separated.
  const names = (env.RECEIVER_NAME ?? '').split(',').map((n) => n.trim().toLowerCase()).filter(Boolean);
  if (names.length && !names.some((n) => verified.receiver.toLowerCase().includes(n)))
    throw new HttpError(422, 'the money did not come to GRKU');
  // The slip masks the receiving account, but its last digits show: the PromptPay ID, or the bank
  // account behind it (a KBank slip shows the account, xxx-x-x3117-x). Either must be ours.
  const shown = (verified.receiverAccount ?? '').replace(/\D/g, '');
  const ours = [env.PROMPTPAY_ID.slice(-4), ...(env.RECEIVER_ACCOUNTS ?? '').split(',').map((d) => d.trim()).filter(Boolean)];
  if (shown.length >= 4 && !ours.some((digits) => shown.endsWith(digits) || digits.endsWith(shown.slice(-4)))) {
    console.warn('receiver account', verified.receiverAccount, 'not one of', ours.join(','));
    throw new HttpError(422, 'the money did not come to GRKU');
  }
  const used = await env.DB.prepare('SELECT ref FROM slips WHERE ref = ?').bind(verified.ref).first();
  if (used) throw new HttpError(409, 'slip already used');
  return json(await settle(row, verified.ref, verified.payer, env));
}

/** Books a payment of the whole order: the reference once only, the order, what the owner has; then the key. */
async function settle(row: { id: string; owner: string; tier: string; amount: number }, ref: string, payer: string, env: Env, more: D1PreparedStatement[] = []) {
  const now = Date.now();
  const owned = await entitlementOf(row.owner, env);
  const next = grant(owned, row.tier, row.amount);
  await env.DB.batch([
    env.DB.prepare('INSERT INTO slips (ref, order_id, amount, payer, created) VALUES (?, ?, ?, ?, ?)').bind(ref, row.id, row.amount, payer, now),
    env.DB.prepare("UPDATE orders SET status = 'paid', paid_at = ?, slip_ref = ? WHERE id = ?").bind(now, ref, row.id),
    env.DB.prepare(
      'INSERT INTO entitlements (owner, packs, slots, plus, paid, updated) VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT(owner) DO UPDATE SET packs = excluded.packs, slots = excluded.slots, plus = excluded.plus, paid = excluded.paid, updated = excluded.updated',
    ).bind(row.owner, JSON.stringify(next.packs), next.slots, next.plus ? 1 : 0, next.paid, now),
    ...more,
  ]);
  const result = await paidResponse(row.owner, env);
  if (!row.owner.startsWith('anon:')) await mailKey(row.owner, result.key, 'paid', env).catch((e) => console.error(e));
  return result;
}

// ---- USDT and USDC ------------------------------------------------------------------------------

const coinDeps = { now: () => Date.now(), fetch: (input: RequestInfo | URL, init?: RequestInit) => fetch(input, init) };

/** POST /coins {order}: what to send, and the networks and addresses to send it to. */
async function coins(request: Request, env: Env): Promise<Response> {
  if (!coinsOn(env)) throw new HttpError(503, 'coins are not set up');
  const body = (await request.json().catch(() => ({}))) as { order?: string };
  const row = await env.DB.prepare('SELECT * FROM orders WHERE id = ?').bind(String(body.order ?? '')).first<{ id: string; owner: string; amount: number; status: string; created: number }>();
  if (!row) throw new HttpError(404, 'no such order');
  if (row.status === 'paid') return json(await paidResponse(row.owner, env));
  if (Date.now() - row.created > ORDER_TTL) throw new HttpError(410, 'order expired');
  if (!coinsFor(env, row.amount)) throw new HttpError(422, 'too little for coins');
  const made = await quote(env, coinDeps, { id: row.id, amount: row.amount, expires: row.created + ORDER_TTL });
  if (!made) throw new HttpError(503, 'no quote, try again in a minute');
  return json(made);
}

/** Settles every order that a transfer on the chains has paid. */
async function payCoins(env: Env): Promise<void> {
  if (!coinsOn(env)) return;
  for (const due of await scan(env, coinDeps)) {
    try {
      await settleCoin(due.ref, due.orderId, env);
    } catch (error) {
      console.error('coins settle', due.ref, error instanceof Error ? error.message : 'failed');
    }
  }
}

/**
 * Pays an order with a transfer: from the scan, or by hand from the admin page (an order that
 * expired too). False when the transfer or the order is gone or used. Two settlements at once: the
 * reference in `slips` is a primary key, so the second batch fails as a whole.
 */
async function settleCoin(ref: string, orderId: string, env: Env): Promise<boolean> {
  const [transfer, row] = await Promise.all([
    env.DB.prepare('SELECT * FROM coin_transfers WHERE ref = ? AND order_id IS NULL').bind(ref).first<{ ref: string; chain: string; symbol: string; sender: string }>(),
    env.DB.prepare("SELECT * FROM orders WHERE id = ? AND status = 'open'").bind(orderId).first<{ id: string; owner: string; tier: string; amount: number }>(),
  ]);
  if (!transfer || !row) return false;
  await settle(row, ref, payerOf(transfer), env, [env.DB.prepare('UPDATE coin_transfers SET order_id = ? WHERE ref = ?').bind(row.id, ref)]);
  return true;
}

/** What `tier` adds to `owned`, with `amount` baht paid. */
export function grant(owned: Entitlement, tier: string, amount: number): Entitlement {
  const next: Entitlement = { ...owned, packs: [...owned.packs], paid: owned.paid + amount };
  if (tier === 'plus') next.plus = true;
  else if (tier === 'slots25') next.slots = Math.max(next.slots, 25);
  else if (tier.startsWith('pack:') && !next.packs.includes(tier.slice(5))) next.packs.push(tier.slice(5));
  return next;
}

async function paidResponse(owner: string, env: Env) {
  const owned = await entitlementOf(owner, env);
  return { key: await mintKey(owner, env), owner: maskOwner(owner), entitlement: owned };
}

async function verifySlip(file: File | null, payload: string, amount: number, env: Env): Promise<Slip | null> {
  if (env.SLIP_PROVIDER === 'mock') {
    // Development: any slip pays its order once. The reference is the hash of the image or payload.
    const bytes = file ? new Uint8Array(await file.arrayBuffer()) : new TextEncoder().encode(payload || String(Date.now()));
    const digest = await crypto.subtle.digest('SHA-256', bytes);
    return { ref: 'mock:' + hex(new Uint8Array(digest)).slice(0, 24), amount, time: Date.now(), receiver: env.RECEIVER_NAME, payer: 'mock' };
  }
  if (env.SLIP_PROVIDER === 'slipok') {
    if (!env.SLIPOK_KEY || !env.SLIPOK_BRANCH) throw new HttpError(503, 'SlipOK is not set up');
    const url = `https://api.slipok.com/api/line/apikey/${env.SLIPOK_BRANCH}`;
    const headers: Record<string, string> = { 'x-authorization': env.SLIPOK_KEY };
    let response: Response;
    if (file) {
      const body = new FormData();
      body.append('files', file, file.name || 'slip.jpg');
      body.append('log', 'true');
      response = await fetch(url, { method: 'POST', headers, body });
    } else {
      response = await fetch(url, { method: 'POST', headers: { ...headers, 'Content-Type': 'application/json' }, body: JSON.stringify({ data: payload, log: true }) });
    }
    const result = (await response.json().catch(() => null)) as { success?: boolean; data?: Record<string, unknown>; message?: string } | null;
    if (!result?.success || !result.data) {
      console.warn('slipok', response.status, result?.message);
      return null;
    }
    const d = result.data;
    const receiver = d.receiver as { displayName?: string; name?: string } | undefined;
    const sender = d.sender as { displayName?: string; name?: string } | undefined;
    return {
      ref: String(d.transRef ?? ''),
      amount: Number(d.amount ?? 0),
      time: slipokTime(String(d.transDate ?? ''), String(d.transTime ?? '')),
      receiver: `${receiver?.displayName ?? ''} ${receiver?.name ?? ''}`.trim(),
      payer: `${sender?.displayName ?? ''} ${sender?.name ?? ''}`.trim(),
    };
  }
  if (env.SLIP_PROVIDER === 'easyslip') {
    // EasySlip API v2: https://document.easyslip.com/en/v2/ — one request for a QR payload or an
    // image, Bearer key, { success, data, message }. matchAmount makes EasySlip compare the amount
    // itself; checkDuplicate marks a slip that was verified before (our own payments table is the
    // final check, so a duplicate here is only logged).
    if (!env.EASYSLIP_KEY) throw new HttpError(503, 'EasySlip is not set up');
    const url = 'https://api.easyslip.com/v2/verify/bank';
    const headers: Record<string, string> = { Authorization: `Bearer ${env.EASYSLIP_KEY}` };
    let response: Response;
    if (file) {
      const body = new FormData();
      body.append('image', file, file.name || 'slip.jpg');
      body.append('matchAmount', String(amount));
      body.append('checkDuplicate', 'true');
      response = await fetch(url, { method: 'POST', headers, body });
    } else {
      response = await fetch(url, { method: 'POST', headers: { ...headers, 'Content-Type': 'application/json' }, body: JSON.stringify({ payload, matchAmount: amount, checkDuplicate: true }) });
    }
    const result = (await response.json().catch(() => null)) as { success?: boolean; data?: Record<string, unknown>; message?: string; code?: string } | null;
    if (!result?.success || !result.data) {
      console.warn('easyslip', response.status, result?.code, result?.message);
      return null;
    }
    const d = result.data;
    const raw = (d.rawSlip ?? d) as Record<string, unknown>;
    const slipAmount = raw.amount as { amount?: number } | undefined;
    const receiver = raw.receiver as { account?: { name?: { th?: string; en?: string } } } | undefined;
    const sender = raw.sender as { account?: { name?: { th?: string; en?: string } } } | undefined;
    if (d.isDuplicate) console.warn('easyslip duplicate', raw.transRef);
    const receiverAccount = (raw.receiver as { account?: { proxy?: { account?: string }; bank?: { account?: string } } } | undefined)?.account;
    return {
      receiverAccount: receiverAccount?.proxy?.account ?? receiverAccount?.bank?.account,
      ref: String(raw.transRef ?? ''),
      amount: Number(d.amountInSlip ?? slipAmount?.amount ?? 0),
      time: raw.date ? Date.parse(String(raw.date)) : 0,
      receiver: `${receiver?.account?.name?.th ?? ''} ${receiver?.account?.name?.en ?? ''}`.trim(),
      payer: `${sender?.account?.name?.th ?? ''} ${sender?.account?.name?.en ?? ''}`.trim(),
    };
  }
  throw new HttpError(503, 'no slip provider');
}

/** SlipOK gives the date as YYYYMMDD and the time as HH:mm:ss, Bangkok time. */
function slipokTime(date: string, time: string): number {
  if (!/^\d{8}$/.test(date)) return 0;
  const iso = `${date.slice(0, 4)}-${date.slice(4, 6)}-${date.slice(6, 8)}T${/^\d{2}:\d{2}(:\d{2})?$/.test(time) ? time : '00:00:00'}+07:00`;
  const parsed = Date.parse(iso);
  return Number.isNaN(parsed) ? 0 : parsed;
}

// ---- TrueMoney gift links (อั่งเปา) ----------------------------------------------------------------

/**
 * Redeems one gift hash to the wallet of TRUEMONEY_PHONE: through the proxy when it is set up, else
 * straight at TrueMoney. The proxy passes TrueMoney's answer through unchanged, so both give the same
 * JSON; a proxy failure (blocked, timeout) becomes a status code that is not SUCCESS.
 */
async function redeemVoucher(env: Env, code: string): Promise<{ http: number; text: string }> {
  const viaProxy = !!(env.ANGPAO_PROXY && env.ANGPAO_PROXY_KEY);
  const response = viaProxy
    ? await fetch(`${env.ANGPAO_PROXY!.replace(/\/$/, '')}/redeem`, {
        method: 'POST',
        headers: { Authorization: `Bearer ${env.ANGPAO_PROXY_KEY}`, 'Content-Type': 'application/json' },
        body: JSON.stringify({ hash: code, mobile: env.TRUEMONEY_PHONE }),
      }).catch(() => null)
    : await fetch(`https://gift.truemoney.com/campaign/vouchers/${code}/redeem`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
        body: JSON.stringify({ mobile: env.TRUEMONEY_PHONE, voucher_hash: code }),
      }).catch(() => null);
  return { http: response?.status ?? 0, text: (await response?.text().catch(() => '')) ?? '' };
}

/**
 * Redeems a TrueMoney Wallet gift link to GRKU's wallet and pays the order with it. TrueMoney has
 * no "look before you take" call, so the gift is redeemed first: a gift of at least the amount pays
 * the order; a smaller one is kept as credit on the owner (`paid`), and the answer says how much
 * is still missing. The gift API is the one the TrueMoney app itself calls; it is not documented.
 */
async function angpao(request: Request, env: Env): Promise<Response> {
  if (!env.TRUEMONEY_PHONE) throw new HttpError(503, 'truemoney is not set up');
  const body = (await request.json().catch(() => ({}))) as { order?: string; link?: string };
  const orderId = String(body.order ?? '');
  const code = /(?:[?&]v=)?([A-Za-z0-9]{10,64})\s*$/.exec(String(body.link ?? '').trim())?.[1];
  if (!code) throw new HttpError(400, 'not a gift link');
  const row = await env.DB.prepare('SELECT * FROM orders WHERE id = ?').bind(orderId).first<{
    id: string; owner: string; tier: string; amount: number; status: string; created: number;
  }>();
  if (!row) throw new HttpError(404, 'no such order');
  if (row.status === 'paid') return json(await paidResponse(row.owner, env));
  if (Date.now() - row.created > ORDER_TTL) throw new HttpError(410, 'order expired');
  const ref = `tmn:${code}`;
  if (await env.DB.prepare('SELECT ref FROM slips WHERE ref = ?').bind(ref).first()) throw new HttpError(409, 'slip already used');
  const answer = await redeemVoucher(env, code);
  let parsed: unknown = null;
  try {
    parsed = JSON.parse(answer.text);
  } catch {
    parsed = null;
  }
  const result = parsed as
    | { status?: { code?: string; message?: string }; data?: { voucher?: { redeemed_amount_baht?: string; amount_baht?: string }; my_ticket?: { amount_baht?: string }; owner_profile?: { full_name?: string } } }
    | null;
  // The proxy's own errors ({"error":"timeout"}, "blocked") have no status: report them as such.
  const proxyError = (parsed as { error?: string } | null)?.error;
  const status = result?.status?.code ?? (proxyError ? `PROXY_${proxyError.toUpperCase().replace(/\W+/g, '_')}` : 'NO_ANSWER');
  if (status !== 'SUCCESS') {
    console.warn('truemoney', status, result?.status?.message);
    throw new HttpError(422, `gift ${status}`);
  }
  const got = Number(result?.data?.my_ticket?.amount_baht ?? result?.data?.voucher?.redeemed_amount_baht ?? 0);
  if (!(got > 0)) throw new HttpError(422, 'gift NO_AMOUNT');
  const now = Date.now();
  const owned = await entitlementOf(row.owner, env);
  const payer = result?.data?.owner_profile?.full_name ?? 'truemoney';
  if (got + 0.001 < row.amount) {
    // Too small: keep it as credit and ask for the rest.
    const next = { ...owned, paid: owned.paid + Math.round(got) };
    await env.DB.batch([
      env.DB.prepare('INSERT INTO slips (ref, order_id, amount, payer, created) VALUES (?, ?, ?, ?, ?)').bind(ref, row.id, Math.round(got), payer, now),
      env.DB.prepare(
        'INSERT INTO entitlements (owner, packs, slots, plus, paid, updated) VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT(owner) DO UPDATE SET paid = excluded.paid, updated = excluded.updated',
      ).bind(row.owner, JSON.stringify(next.packs), next.slots, next.plus ? 1 : 0, next.paid, now),
      env.DB.prepare('UPDATE orders SET amount = ? WHERE id = ?').bind(row.amount - Math.round(got), row.id),
      // A quote in coins was for the whole amount: the next one is for the rest.
      env.DB.prepare('DELETE FROM coin_quotes WHERE order_id = ?').bind(row.id),
    ]);
    throw new HttpError(422, `gift SHORT ${Math.round(got)} ${row.amount - Math.round(got)}`);
  }
  const next = grant(owned, row.tier, Math.round(got));
  await env.DB.batch([
    env.DB.prepare('INSERT INTO slips (ref, order_id, amount, payer, created) VALUES (?, ?, ?, ?, ?)').bind(ref, row.id, Math.round(got), payer, now),
    env.DB.prepare("UPDATE orders SET status = 'paid', paid_at = ?, slip_ref = ? WHERE id = ?").bind(now, ref, row.id),
    env.DB.prepare(
      'INSERT INTO entitlements (owner, packs, slots, plus, paid, updated) VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT(owner) DO UPDATE SET packs = excluded.packs, slots = excluded.slots, plus = excluded.plus, paid = excluded.paid, updated = excluded.updated',
    ).bind(row.owner, JSON.stringify(next.packs), next.slots, next.plus ? 1 : 0, next.paid, now),
  ]);
  const result2 = await paidResponse(row.owner, env);
  if (!row.owner.startsWith('anon:')) await mailKey(row.owner, result2.key, 'paid', env).catch((e) => console.error(e));
  return json(result2);
}

/**
 * Whether TrueMoney's gift endpoint answers this Worker at all: a redeem of a hash that does not
 * exist should give a JSON error (VOUCHER_NOT_FOUND). Their edge answers scripted clients from
 * some networks with an HTML 403 instead; then the gift links cannot work from here.
 */
async function angpaoProbe(env: Env): Promise<Response> {
  if (!env.TRUEMONEY_PHONE) return json({ enabled: false });
  const hash = 'probe000000000000000000000000000000';
  const { http, text } = await redeemVoucher(env, hash);
  let code: string | null = null;
  try {
    code = (JSON.parse(text) as { status?: { code?: string } }).status?.code ?? null;
  } catch {
    code = null;
  }
  return json({ enabled: true, proxy: !!(env.ANGPAO_PROXY && env.ANGPAO_PROXY_KEY), http, json: code !== null, code, sample: code === null ? text.slice(0, 80) : undefined });
}

// ---- Keys and owners ---------------------------------------------------------------------------

async function entitlementOf(owner: string, env: Env): Promise<Entitlement> {
  const row = await env.DB.prepare('SELECT packs, slots, plus, paid FROM entitlements WHERE owner = ?').bind(owner).first<{
    packs: string; slots: number; plus: number; paid: number;
  }>();
  if (!row) return { ...FREE };
  return { packs: JSON.parse(row.packs) as string[], slots: row.slots, plus: row.plus === 1, paid: row.paid };
}

async function me(url: URL, env: Env): Promise<Response> {
  const key = url.searchParams.get('key') ?? '';
  const owner = await ownerOfKey(key, env);
  if (!owner) throw new HttpError(401, 'bad key');
  return json({ owner: maskOwner(owner), entitlement: await entitlementOf(owner, env) });
}

async function magic(request: Request, env: Env): Promise<Response> {
  const body = (await request.json().catch(() => ({}))) as { email?: string };
  const email = normalizeEmail(body.email);
  if (!email) throw new HttpError(400, 'send an email');
  const row = await env.DB.prepare('SELECT owner FROM entitlements WHERE owner = ?').bind(email).first();
  // The same answer whether or not the email bought anything, so the list of buyers stays private.
  if (row) await mailKey(email, await mintKey(email, env), 'magic', env).catch((e) => console.error(e));
  return json({ sent: true });
}

/** A key: base64url(JSON {o: owner, i: issued}) . base64url(HMAC-SHA256). */
/** The letters of a short key: no 0/O, 1/I/L, so a key read aloud or typed by hand stays right. */
const KEY_LETTERS = '23456789ABCDEFGHJKMNPQRSTUVWXYZ';

/** A short key in the form AAAA-AAA-AAAA, from 31^11 (about 2.5e16) codes. */
function shortKey(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(11));
  const letters = Array.from(bytes, (b) => KEY_LETTERS[b % KEY_LETTERS.length]).join('');
  return `${letters.slice(0, 4)}-${letters.slice(4, 7)}-${letters.slice(7)}`;
}

/** A typed key as stored: upper case, the dashes in place, the look-alike letters read as ours. */
function normalizeShortKey(key: string): string | null {
  const plain = key.toUpperCase().replace(/[^0-9A-Z]/g, '').replace(/O/g, '0').replace(/[IL]/g, '1');
  if (plain.length !== 11) return null;
  return `${plain.slice(0, 4)}-${plain.slice(4, 7)}-${plain.slice(7)}`;
}

/** The owner's short key: the one it has, or a new one. */
export async function mintKey(owner: string, env: Env): Promise<string> {
  const known = await env.DB.prepare('SELECT code FROM keys WHERE owner = ?').bind(owner).first<{ code: string }>();
  if (known) return known.code;
  for (let attempt = 0; attempt < 5; attempt++) {
    const code = shortKey();
    const done = await env.DB.prepare('INSERT OR IGNORE INTO keys (code, owner, created) VALUES (?, ?, ?)').bind(code, owner, Date.now()).run();
    if (done.meta.changes === 1) return code;
    const again = await env.DB.prepare('SELECT code FROM keys WHERE owner = ?').bind(owner).first<{ code: string }>();
    if (again) return again.code;
  }
  throw new HttpError(503, 'could not make a key');
}

export async function ownerOfKey(key: string, env: Env): Promise<string | null> {
  // A short key (AAAA-AAA-AAAA), or a long signed key of the first days, which still works.
  const short = !key.includes('.') ? normalizeShortKey(key) : null;
  if (short) {
    const row = await env.DB.prepare('SELECT owner FROM keys WHERE code = ?').bind(short).first<{ owner: string }>();
    return row?.owner ?? null;
  }
  const [payload, mac] = key.trim().split('.');
  if (!payload || !mac) return null;
  if ((await sign(payload, env.KEY_SECRET)) !== mac) return null;
  try {
    const data = JSON.parse(new TextDecoder().decode(unb64url(payload))) as { o?: string };
    return typeof data.o === 'string' && data.o ? data.o : null;
  } catch {
    return null;
  }
}

async function sign(text: string, secret: string): Promise<string> {
  if (!secret) throw new HttpError(503, 'KEY_SECRET is not set');
  const key = await crypto.subtle.importKey('raw', new TextEncoder().encode(secret), { name: 'HMAC', hash: 'SHA-256' }, false, ['sign']);
  return b64url(new Uint8Array(await crypto.subtle.sign('HMAC', key, new TextEncoder().encode(text))));
}

function normalizeEmail(email: unknown): string | null {
  if (typeof email !== 'string') return null;
  const trimmed = email.trim().toLowerCase();
  return /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(trimmed) ? trimmed : null;
}

function maskOwner(owner: string): string {
  if (owner.startsWith('anon:')) return 'anon';
  const [user = '', domain = ''] = owner.split('@');
  return `${user.slice(0, 2)}${'*'.repeat(Math.max(1, user.length - 2))}@${domain}`;
}

function randomId(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(10));
  return b64url(bytes).replace(/[-_]/g, 'x').toLowerCase();
}

function b64url(bytes: Uint8Array): string {
  let binary = '';
  for (const b of bytes) binary += String.fromCharCode(b);
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function unb64url(text: string): Uint8Array {
  const padded = text.replace(/-/g, '+').replace(/_/g, '/') + '='.repeat((4 - (text.length % 4)) % 4);
  return Uint8Array.from(atob(padded), (c) => c.charCodeAt(0));
}

function hex(bytes: Uint8Array): string {
  return [...bytes].map((b) => b.toString(16).padStart(2, '0')).join('');
}

// ---- PromptPay ----------------------------------------------------------------------------------

/**
 * The EMVCo payload of a PromptPay QR for `id` with `amount` baht: the one that every Thai bank
 * app scans. `id` is a phone (10 digits), a national ID (13 digits), or an e-wallet ID (15 digits).
 */
export function promptPayPayload(id: string, amount: number): string {
  const digits = id.replace(/\D/g, '');
  let target: string;
  if (digits.length === 10 && digits.startsWith('0')) target = tlv('01', '0066' + digits.slice(1));
  else if (digits.length === 13) target = tlv('02', digits);
  else if (digits.length === 15) target = tlv('03', digits);
  else throw new HttpError(503, 'PROMPTPAY_ID is not a phone, an ID, or an e-wallet');
  const body =
    tlv('00', '01') +
    tlv('01', amount > 0 ? '12' : '11') +
    tlv('29', tlv('00', 'A000000677010111') + target) +
    tlv('53', '764') +
    (amount > 0 ? tlv('54', amount.toFixed(2)) : '') +
    tlv('58', 'TH') +
    '6304';
  return body + crc16(body);
}

function tlv(id: string, value: string): string {
  return id + value.length.toString().padStart(2, '0') + value;
}

/** CRC-16/CCITT-FALSE, as the EMVCo QR specification asks, in four upper-case hex digits. */
export function crc16(text: string): string {
  let crc = 0xffff;
  for (const byte of new TextEncoder().encode(text)) {
    crc ^= byte << 8;
    for (let i = 0; i < 8; i++) crc = crc & 0x8000 ? ((crc << 1) ^ 0x1021) & 0xffff : (crc << 1) & 0xffff;
  }
  return crc.toString(16).toUpperCase().padStart(4, '0');
}

// ---- Mail ----------------------------------------------------------------------------------------

/** Where buyers reply: a read mailbox, not the noreply sender. */
const REPLY_TO = 'support@grku.app';

/** Sends the key email and records the attempt (to, why, ok or the error; no content) in mail_log. */
async function mailKey(email: string, key: string, kind: 'paid' | 'magic' | 'admin', env: Env): Promise<void> {
  try {
    await sendKeyMail(email, key, env);
  } catch (error) {
    await logMail(env.DB, email, kind, error);
    throw error;
  }
  await logMail(env.DB, email, kind, null);
}

async function sendKeyMail(email: string, key: string, env: Env): Promise<void> {
  const link = `${env.SITE_URL}/#plus=${key}`;
  const subject = 'คีย์ GRKU Plus ของคุณ · Your GRKU Plus key';
  const html = `<!doctype html><html lang="th"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>GRKU Plus</title></head><body style="margin:0;padding:24px;font-family:-apple-system,'Segoe UI',Roboto,'Noto Sans Thai',sans-serif;color:#1a1a1a;line-height:1.5"><p>ขอบคุณที่สนับสนุน GRKU</p><p>คีย์ GRKU Plus ของคุณ · Your GRKU Plus key:</p><p style="font-family:ui-monospace,Menlo,Consolas,monospace;font-size:24px;font-weight:700;letter-spacing:2px;padding:12px 16px;border:1px solid #ccc;border-radius:8px;display:inline-block">${key}</p><p>กดลิงก์นี้บนเครื่องที่ต้องการใช้ เพื่อปลดล็อกฟิล์มลุคของคุณ:<br><a href="${link}">${link}</a></p><p>หรือวางคีย์นี้ในหน้า "มีคีย์อยู่แล้ว" ของ GRKU Plus ลิงก์และคีย์ใช้ได้ทุกเครื่อง เก็บอีเมลฉบับนี้ไว้</p><hr><p>Thank you for supporting GRKU. Open the link on the device you use, or paste the key into "I have a key". They work on every device; keep this email.</p><p style="color:#666;font-size:13px">GRKU · <a href="${env.SITE_URL}">${env.SITE_URL.replace(/^https?:\/\//, '')}</a> · ${REPLY_TO}</p></body></html>`;
  const text = `ขอบคุณที่สนับสนุน GRKU\n\nกดลิงก์นี้บนเครื่องที่ต้องการใช้ เพื่อปลดล็อกฟิล์มลุคของคุณ:\n${link}\n\nหรือวางคีย์นี้ในหน้า "มีคีย์อยู่แล้ว" ของ GRKU Plus:\n${key}\n\nลิงก์และคีย์ใช้ได้ทุกเครื่อง เก็บอีเมลฉบับนี้ไว้\n\n--\nThank you for supporting GRKU. Open the link on the device you use, or paste the key into "I have a key". They work on every device; keep this email.\n\nGRKU · ${env.SITE_URL} · ${REPLY_TO}\n`;
  if (env.MAIL_PASS) {
    // The hosting mailbox: MAIL_FROM is "Name <address>".
    const from = /^(.*?)\s*<([^>]+)>$/.exec(env.MAIL_FROM);
    await sendMail(
      { host: env.MAIL_HOST, port: Number(env.MAIL_PORT) || 587, user: env.MAIL_USER, pass: env.MAIL_PASS },
      { from: { name: from?.[1] || 'GRKU', address: from?.[2] || env.MAIL_USER }, to: email, replyTo: REPLY_TO, subject, html, text },
    );
    return;
  }
  if (!env.RESEND_KEY) throw new Error('no mailer is set up');
  const response = await fetch('https://api.resend.com/emails', {
    method: 'POST',
    headers: { Authorization: `Bearer ${env.RESEND_KEY}`, 'Content-Type': 'application/json' },
    body: JSON.stringify({ from: env.MAIL_FROM, to: [email], reply_to: REPLY_TO, subject, html, text }),
  });
  if (!response.ok) throw new Error(`resend ${response.status} ${(await response.text()).slice(0, 200)}`);
}
import { sendMail } from './smtp';
import { adminRoute, logMail, withSettings, type AdminDeps, type AdminEnv } from './admin';

