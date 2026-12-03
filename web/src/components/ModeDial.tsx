import { useMemo, useState } from 'react';
import { cn } from '@/lib/utils';
import { PRESETS } from '../generated/recipes';
import type { Family } from '../recipes';
import type { RecipeStrings } from '../recipeStrings';

type Slot = 'U1' | 'U2' | 'U3';
const SLOTS: readonly Slot[] = ['U1', 'U2', 'U3'];
/** What a user position holds: as it is on the camera, GRKU off, or a recipe of the site by its preset ID. */
type Choice = { kind: 'keep' } | { kind: 'off' } | { kind: 'recipe'; id: string };

/** The positions of the mode dial, clockwise from P, as the top of each camera shows them. */
const POSITIONS: Readonly<Record<'gr3' | 'gr4', readonly string[]>> = {
  gr3: ['P', 'Av', 'Tv', 'M', 'U3', 'U2', 'U1'],
  gr4: ['P', 'Av', 'Tv', 'Sn', 'M', 'U3', 'U2', 'U1'],
};
/** The angle between two positions, and where the index mark is: at the left of the dial, as on the camera. */
const STEP = 36;
const MARK = 180;

/**
 * The mode dial of a GR, drawn from above, that turns the chosen user position to the index mark.
 * Each label sits at its angle; the disc turns as a whole and the labels stay upright.
 */
function Dial({ positions, active, name }: { positions: readonly string[]; active: Slot; name: string }) {
  const at = (index: number) => -90 + index * STEP;
  const turn = MARK - at(positions.indexOf(active));
  const knurl = useMemo(() => [...Array(96).keys()].map((i) => (i * 360) / 96), []);
  return (
    <div className="relative aspect-square w-full max-w-[340px] [container-type:inline-size]" role="img" aria-label={name}>
      <svg viewBox="-160 -160 320 320" className="absolute inset-0 size-full" aria-hidden="true">
        <defs>
          <radialGradient id="dial-plate" cx="50%" cy="50%" r="50%">
            <stop offset="0.7" stopColor="#1c1c1c" />
            <stop offset="1" stopColor="#0d0d0d" />
          </radialGradient>
        </defs>
        <circle r="156" fill="url(#dial-plate)" />
        {/* The index mark of the body, at the left. */}
        <rect x="-156" y="-5" width="22" height="10" rx="5" fill="#d9d9d4" />
      </svg>
      <div className="absolute inset-0 transition-transform duration-500 ease-[cubic-bezier(.3,.7,.2,1)] motion-reduce:transition-none" style={{ transform: `rotate(${turn}deg)` }}>
        <svg viewBox="-160 -160 320 320" className="size-full" aria-hidden="true">
          <defs>
            <radialGradient id="dial-top" cx="40%" cy="35%" r="75%">
              <stop offset="0" stopColor="#3a3a3a" />
              <stop offset="0.55" stopColor="#202020" />
              <stop offset="1" stopColor="#121212" />
            </radialGradient>
          </defs>
          <circle r="128" fill="#0f0f0f" />
          {knurl.map((angle) => (
            <line key={angle} x1="118" x2="128" stroke="#4a4a4a" strokeWidth="1.6" transform={`rotate(${angle})`} />
          ))}
          <circle r="116" fill="url(#dial-top)" stroke="#000" strokeOpacity="0.6" />
          <circle r="62" fill="none" stroke="#000" strokeOpacity="0.35" />
        </svg>
        {positions.map((label, index) => {
          const angle = (at(index) * Math.PI) / 180;
          const user = label.startsWith('U');
          const on = label === active;
          return (
            <span
              key={label}
              className={cn('absolute -translate-x-1/2 -translate-y-1/2 font-semibold leading-none', on ? 'text-brand' : user ? 'text-[#e8e8e3]' : 'text-[#bdbdb8]')}
              style={{ left: `${50 + Math.cos(angle) * 27.5}%`, top: `${50 + Math.sin(angle) * 27.5}%`, fontSize: 'clamp(18px, 7.6cqw, 26px)' }}
            >
              <span className="block transition-transform duration-500 ease-[cubic-bezier(.3,.7,.2,1)] motion-reduce:transition-none" style={{ transform: `rotate(${-turn}deg)` }}>{label}</span>
            </span>
          );
        })}
      </div>
    </div>
  );
}

/** The menu path of the Mode Dial page in GRKU Settings, as the camera names it. */
const MODE_DIAL_PATH = 'MENU › Customize (C) › GRKU › GRKU Settings › Mode Dial';

/**
 * Plan U1 to U3 of the mode dial: pick a position, then what it holds, and read the steps to do on
 * the camera. Nothing here writes to the card: the camera saves a user position itself (Save Current
 * Settings in GRKU Settings).
 */
export function ModeDialPlanner({ r, family = 'gr3' }: { r: RecipeStrings; family?: Family }) {
  const [camera, setCamera] = useState<'gr3' | 'gr4'>(family === 'gr3' ? 'gr3' : 'gr4');
  const [slot, setSlot] = useState<Slot>('U1');
  const [choices, setChoices] = useState<Record<Slot, Choice>>({ U1: { kind: 'keep' }, U2: { kind: 'keep' }, U3: { kind: 'keep' } });
  const recipes = useMemo(
    () => PRESETS.flatMap((preset) => {
      const recipe = preset.recipes.find((item) => item.family === camera) ?? preset.recipes[0];
      return recipe ? [{ id: preset.id, name: recipe.name }] : [];
    }).slice(0, 10),
    [camera],
  );
  const nameOf = (choice: Choice) => (choice.kind === 'keep' ? r.dialKeep : choice.kind === 'off' ? r.dialOff : (recipes.find((item) => item.id === choice.id)?.name ?? r.dialKeep));
  const choice = choices[slot];
  const pick = (next: Choice) => setChoices((all) => ({ ...all, [slot]: next }));
  const same = (a: Choice, b: Choice) => a.kind === b.kind && (a.kind !== 'recipe' || (b.kind === 'recipe' && a.id === b.id));
  const chip = 'rounded-full border px-3.5 py-1.5 text-sm transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand';
  const steps =
    choice.kind === 'off'
      ? [r.dialStepMenu(MODE_DIAL_PATH), r.dialStepOff(slot)]
      : choice.kind === 'recipe'
        ? [r.dialStepInstall(nameOf(choice)), r.dialStepApply(nameOf(choice)), r.dialStepMenu(MODE_DIAL_PATH), r.dialStepSave(slot), r.dialStepTurn(slot)]
        : [];

  return (
    <div className="grid items-center gap-x-10 gap-y-8 rounded-2xl border bg-card p-5 sm:p-8 lg:grid-cols-[minmax(0,5fr)_minmax(0,7fr)]">
      <div className="flex flex-col items-center gap-4">
        <Dial positions={POSITIONS[camera]} active={slot} name={r.dialAria(slot)} />
        <div className="flex gap-1 rounded-full border p-1 text-[13px]" role="group" aria-label={r.dialCamera}>
          {(['gr3', 'gr4'] as const).map((key) => (
            <button key={key} type="button" aria-pressed={camera === key} onClick={() => setCamera(key)} className={cn('rounded-full px-3 py-1 transition-colors', camera === key ? 'bg-foreground text-background' : 'text-muted-foreground hover:text-foreground')}>
              {key === 'gr3' ? 'GR III / IIIx' : 'GR IV'}
            </button>
          ))}
        </div>
      </div>

      <div className="flex min-w-0 flex-col gap-5">
        <div>
          <h3 className="text-lg font-semibold">{r.dialTitle}</h3>
          <p className="mt-1 max-w-[60ch] text-sm leading-relaxed text-muted-foreground">{r.dialLead}</p>
        </div>
        <div className="grid grid-cols-3 gap-2" role="tablist" aria-label={r.dialTitle}>
          {SLOTS.map((key) => (
            <button
              key={key}
              type="button"
              role="tab"
              aria-selected={slot === key}
              onClick={() => setSlot(key)}
              className={cn(
                'flex min-w-0 flex-col items-center gap-0.5 rounded-xl border px-2 py-3 transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand',
                slot === key ? 'border-brand/70 bg-brand/10' : 'hover:bg-muted/50',
              )}
            >
              <span className={cn('text-2xl font-semibold tracking-tight', slot === key && 'text-brand')}>{key}</span>
              <span className="w-full truncate text-center text-xs text-muted-foreground">{nameOf(choices[key])}</span>
            </button>
          ))}
        </div>
        <div className="flex flex-wrap gap-2" role="radiogroup" aria-label={r.dialChoose(slot)}>
          {[{ kind: 'keep' } as Choice, { kind: 'off' } as Choice, ...recipes.map((item) => ({ kind: 'recipe', id: item.id }) as Choice)].map((item) => {
            const on = same(item, choice);
            return (
              <button key={item.kind === 'recipe' ? item.id : item.kind} type="button" role="radio" aria-checked={on} onClick={() => pick(item)} className={cn(chip, on ? 'border-foreground bg-foreground text-background' : 'hover:bg-muted/60')}>
                {nameOf(item)}
              </button>
            );
          })}
        </div>
        {steps.length === 0 ? (
          <p className="text-sm text-muted-foreground">{r.dialKeepNote}</p>
        ) : (
          <ol className="flex flex-col gap-2.5">
            {steps.map((text, index) => (
              <li key={text} className="flex gap-3 text-sm leading-relaxed">
                <span className="flex size-6 shrink-0 items-center justify-center rounded-full bg-muted font-mono text-xs">{index + 1}</span>
                <span className="pt-0.5">{text}</span>
              </li>
            ))}
          </ol>
        )}
      </div>
    </div>
  );
}
