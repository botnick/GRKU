import { useEffect, useRef, useState } from "react";
import { Check, Copy, LoaderCircle } from "lucide-react";
import QRCode from "qrcode";
import { Button } from "@/components/ui/button";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { Label } from "@/components/ui/label";
import { cn } from "@/lib/utils";
import type { Strings } from "../i18n";
import { coinQuote, errorKind, PlusError, type CoinQuote, type Order, type Paid } from "../plus";

interface Props {
  order: Order;
  strings: Strings;
  /** The order was paid already. */
  onPaid: (paid: Paid) => void;
}

/** The colors that the coins are known by. */
const COIN = { USDT: "#26a17b", USDC: "#2775ca" } as const;

/**
 * Payment in USDT or USDC: the coin, its network, and a paper ticket with the QR, the exact amount,
 * and the address, each copied with one press. The sheet already asks for the state of the order, so
 * a transfer unlocks it without anything here.
 */
export function CoinPay({ order, strings: t, onPaid }: Props) {
  const [quote, setQuote] = useState<CoinQuote | null>(null);
  const [symbol, setSymbol] = useState("USDT");
  const [chain, setChain] = useState("");
  const [qr, setQr] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState<"amount" | "address" | null>(null);
  const [now, setNow] = useState(() => Date.now());

  const symbols = [...new Set(quote?.options.map((o) => o.symbol))];
  const networks = quote?.options.filter((o) => o.symbol === symbol) ?? [];
  const option = networks.find((o) => o.chain === chain) ?? networks[0];

  // The quote comes with the panel: the same one each time, so a look at another method loses nothing.
  const asked = useRef(false);
  useEffect(() => {
    if (asked.current) return;
    asked.current = true;
    void start();
    // Once for this order.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    if (!quote) return;
    const timer = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(timer);
  }, [quote]);

  // The plain address: every wallet and exchange reads it, unlike a payment link.
  const address = option?.address;
  useEffect(() => {
    setQr(null);
    if (!address) return;
    let live = true;
    QRCode.toDataURL(address, { margin: 0, width: 560, errorCorrectionLevel: "H" })
      .then((url) => {
        if (live) setQr(url);
      })
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, [address]);

  async function start() {
    setBusy(true);
    setError(null);
    try {
      const made = await coinQuote(order.order);
      if ("key" in made) onPaid(made);
      else {
        setNow(Date.now());
        setSymbol(made.options[0]?.symbol ?? "USDT");
        setQuote(made);
      }
    } catch (failure) {
      setError(
        failure instanceof PlusError && failure.status === 503
          ? t.plus.coinUnavailable
          : t.plus[errorKind(failure)],
      );
    } finally {
      setBusy(false);
    }
  }

  async function copy(what: "amount" | "address", text: string) {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(what);
      setTimeout(() => setCopied(null), 1600);
    } catch {
      // The text is on the screen to select.
    }
  }

  if (error || !quote)
    return (
      <div className="flex min-h-48 flex-col items-center justify-center gap-3 rounded-xl border p-4 text-center">
        {busy ? (
          <LoaderCircle className="size-5 animate-spin text-muted-foreground" aria-hidden="true" />
        ) : (
          <>
            <p role="alert" className="m-0 text-sm">
              {error}
            </p>
            <Button type="button" variant="outline" onClick={start}>
              {t.plus.coinStart}
            </Button>
          </>
        )}
      </div>
    );

  const left = Math.max(0, Math.floor((quote.expires - now) / 1000));
  if (left === 0 || !option)
    return (
      <p role="alert" className="m-0 text-sm text-destructive">
        {t.plus.orderExpired}
      </p>
    );

  const clock = `${Math.floor(left / 60)}:${String(left % 60).padStart(2, "0")}`;

  return (
    <div className="flex flex-col gap-4">
      <RadioGroup
        value={symbol}
        onValueChange={setSymbol}
        aria-label={t.plus.coinToken}
        className="grid grid-cols-2 gap-2"
      >
        {symbols.map((s) => (
          <Label
            key={s}
            className="flex h-12 cursor-pointer items-center gap-2.5 rounded-lg border px-3 text-[15px] font-semibold has-focus-visible:ring-[3px] has-focus-visible:ring-ring/50 has-data-[state=checked]:border-foreground has-data-[state=checked]:bg-card"
          >
            <CoinMark symbol={s} className="size-7" />
            {s}
            <RadioGroupItem value={s} className="ml-auto" />
          </Label>
        ))}
      </RadioGroup>

      {/* A network is part of the address: choosing another one changes the ticket below. */}
      <RadioGroup
        value={option.chain}
        onValueChange={setChain}
        aria-label={t.plus.coinToken}
        className="flex flex-wrap gap-2"
      >
        {networks.map((o) => (
          <Label
            key={o.chain}
            className="relative flex h-9 cursor-pointer items-center gap-1.5 rounded-full border px-3.5 text-[13px] font-medium has-focus-visible:ring-[3px] has-focus-visible:ring-ring/50 has-data-[state=checked]:border-foreground has-data-[state=checked]:bg-foreground has-data-[state=checked]:text-background"
          >
            <RadioGroupItem value={o.chain} className="absolute size-px opacity-0" />
            {o.short}
            {o.standard !== o.short && <span className="font-normal opacity-70">{o.standard}</span>}
          </Label>
        ))}
      </RadioGroup>

      {/* The ticket: white paper in either theme, as the PromptPay card beside it. */}
      <div className="overflow-hidden rounded-xl bg-white text-neutral-900 shadow-sm light:ring-1 light:ring-border">
        <div className="flex items-center justify-between gap-3 bg-[#2a2a2a] px-4 py-3 text-white">
          <span className="font-sans text-lg font-extrabold tracking-tight">
            GRKU<span className="text-[#d94135]">.</span>
          </span>
          <span className="text-right text-[13px] leading-tight text-white/80">{option.network}</span>
        </div>

        <div className="flex justify-center px-4 pt-6 pb-5">
          <div className="relative size-44">
            {qr && <img src={qr} alt="" width="176" height="176" className="block size-44" />}
            <span className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 rounded-full bg-white p-1">
              <CoinMark symbol={option.symbol} className="size-9" />
            </span>
          </div>
        </div>

        <CopyRow
          label={t.plus.coinAmount}
          action={t.plus.coinCopyAmount}
          done={copied === "amount"}
          onCopy={() => void copy("amount", quote.amount)}
        >
          {/* The last two digits are this order's own: marked, so nobody rounds them off. */}
          <span className="font-sans text-[34px] leading-none font-bold tracking-tight tabular-nums">
            {quote.amount.slice(0, -2)}
            <span className="underline decoration-[#d94135] decoration-[3px] underline-offset-[6px]">
              {quote.amount.slice(-2)}
            </span>
          </span>
          <span className="text-base font-semibold">{option.symbol}</span>
        </CopyRow>
        <p className="m-0 px-4 pb-4 text-[13px] text-neutral-600">
          {t.plus.coinBreakdown(quote.baht, quote.fee, quote.rate.toFixed(2))}
        </p>

        {/* The tear line of a ticket, between what to send and where. */}
        <div className="border-t-2 border-dashed border-neutral-200" aria-hidden="true" />

        <CopyRow
          label={t.plus.coinAddress}
          action={t.plus.coinCopyAddress}
          done={copied === "address"}
          onCopy={() => void copy("address", option.address)}
          className="pb-4"
        >
          <span className="font-mono text-[13px] leading-relaxed break-all text-neutral-500">
            <b className="text-neutral-900">{option.address.slice(0, 6)}</b>
            {option.address.slice(6, -4)}
            <b className="text-neutral-900">{option.address.slice(-4)}</b>
          </span>
        </CopyRow>

        <p className="m-0 bg-amber-100 px-4 py-3 text-[13px] leading-snug text-amber-950">
          {t.plus.coinNetworkWarn(option.symbol, option.network)}
          {quote.exchange && <> {t.plus.coinExchangeWarn(quote.exchange)}</>}
        </p>
      </div>

      <div className="flex items-start gap-3">
        <span className="mt-1.5 size-2 shrink-0 rounded-full bg-amber-400 motion-safe:animate-pulse" aria-hidden="true" />
        <p role="status" className="m-0 flex-1 text-[13px] leading-relaxed">
          {t.plus.coinWaiting}
        </p>
        <span className="text-[15px] font-semibold tabular-nums" aria-hidden="true">
          {clock}
        </span>
      </div>
      <p className="m-0 text-[13px] leading-relaxed text-muted-foreground">
        {t.plus.coinAmountNote(`${quote.amount} ${option.symbol}`)}
      </p>
    </div>
  );
}

/** A line of the ticket that copies itself: the whole line is the button. */
function CopyRow({
  label,
  action,
  done,
  onCopy,
  className,
  children,
}: {
  label: string;
  action: string;
  done: boolean;
  onCopy: () => void;
  className?: string;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      onClick={onCopy}
      aria-label={action}
      className={cn(
        "flex w-full cursor-pointer items-center justify-between gap-4 px-4 pt-4 pb-2 text-left outline-none hover:bg-neutral-50 focus-visible:ring-[3px] focus-visible:ring-neutral-900/30 focus-visible:ring-inset",
        className,
      )}
    >
      <span className="flex min-w-0 flex-col gap-1.5">
        <span className="text-[13px] text-neutral-600">{label}</span>
        <span className="flex min-w-0 items-baseline gap-2">{children}</span>
      </span>
      {done ? (
        <Check className="size-5 shrink-0 text-emerald-700" aria-hidden="true" />
      ) : (
        <Copy className="size-5 shrink-0 text-neutral-500" aria-hidden="true" />
      )}
    </button>
  );
}

/** A coin: its color and its letter, as wallets draw it. */
function CoinMark({ symbol, className }: { symbol: string; className?: string }) {
  return (
    <svg viewBox="0 0 32 32" className={cn("shrink-0", className)} aria-hidden="true">
      <circle cx="16" cy="16" r="16" fill={COIN[symbol as keyof typeof COIN] ?? "#171717"} />
      {symbol === "USDT" ? (
        <g fill="none" stroke="#fff">
          <path d="M9 9.5h14M16 9.5V25" strokeWidth="3.2" />
          <ellipse cx="16" cy="15.6" rx="8" ry="2.3" strokeWidth="1.5" />
        </g>
      ) : (
        <g fill="none" stroke="#fff" strokeLinecap="round">
          <path d="M12.6 6.6a10 10 0 0 0 0 18.8M19.4 6.6a10 10 0 0 1 0 18.8" strokeWidth="2" />
          <path d="M19.2 13c-.4-1.4-1.6-2-3.2-2-1.9 0-3.1.9-3.1 2.3 0 3.3 6.4 1.7 6.4 5.2 0 1.5-1.3 2.5-3.3 2.5-1.8 0-3-.8-3.4-2.2M16 9v2M16 21v2" strokeWidth="1.9" />
        </g>
      )}
    </svg>
  );
}
