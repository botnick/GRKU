import { useRef, type KeyboardEvent, type PointerEvent } from 'react';

/**
 * A square that sets two camera values at once: across, the white balance shift from B (cool) to
 * A (warm); up, the saturation. The dot snaps to the camera's steps. Arrow keys move it one step.
 */
export function TonePad({
  x,
  y,
  xRange,
  yRange,
  onChange,
  labels,
  values,
  hint,
  yDisabled = false,
}: {
  x: number;
  y: number;
  xRange: readonly [number, number];
  yRange: readonly [number, number];
  onChange: (x: number, y: number) => void;
  /** The ends: left, right, bottom, top. */
  labels: readonly [string, string, string, string];
  /** The values as the camera shows them: across, then up. */
  values: readonly [string, string];
  hint: string;
  /** The look has no saturation: the dot moves across only. */
  yDisabled?: boolean;
}) {
  const pad = useRef<HTMLDivElement>(null);
  const clamp = (v: number, [lo, hi]: readonly [number, number]) => Math.min(hi, Math.max(lo, v));
  const fx = (x - xRange[0]) / (xRange[1] - xRange[0]);
  const fy = (y - yRange[0]) / (yRange[1] - yRange[0]);
  const move = (event: PointerEvent<HTMLDivElement>) => {
    const box = pad.current?.getBoundingClientRect();
    if (!box) return;
    const nx = clamp(Math.round(xRange[0] + ((event.clientX - box.left) / box.width) * (xRange[1] - xRange[0])), xRange);
    const ny = yDisabled ? y : clamp(Math.round(yRange[0] + (1 - (event.clientY - box.top) / box.height) * (yRange[1] - yRange[0])), yRange);
    if (nx !== x || ny !== y) onChange(nx, ny);
  };
  const key = (event: KeyboardEvent<HTMLDivElement>) => {
    const step = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowDown: [0, -1], ArrowUp: [0, 1] }[event.key];
    if (!step) return;
    event.preventDefault();
    onChange(clamp(x + step[0]!, xRange), yDisabled ? y : clamp(y + step[1]!, yRange));
  };
  return (
    <div className="flex flex-col gap-2">
      <div className="flex items-stretch">
        <div
          ref={pad}
          role="slider"
          tabIndex={0}
          aria-label={hint}
          aria-valuetext={`${values[0]}, ${values[1]}`}
          aria-valuenow={x}
          aria-valuemin={xRange[0]}
          aria-valuemax={xRange[1]}
          onPointerDown={(event) => { event.currentTarget.setPointerCapture(event.pointerId); move(event); }}
          onPointerMove={(event) => { if (event.currentTarget.hasPointerCapture(event.pointerId)) move(event); }}
          onKeyDown={key}
          className="relative aspect-[16/10] min-w-0 flex-1 cursor-crosshair touch-none overflow-hidden rounded-xl ring-1 ring-border focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand"
          style={{ background: 'linear-gradient(90deg, #2f6f9f 0%, #6b7a80 50%, #c98a3a 100%)' }}
        >
          {/* Up is more color: the lower part fades to gray. */}
          <div className="pointer-events-none absolute inset-0" style={{ background: yDisabled ? 'rgba(40,40,40,.35)' : 'linear-gradient(0deg, rgba(120,120,120,.92) 0%, rgba(120,120,120,0) 100%)' }} />
          <div className="pointer-events-none absolute inset-y-0 left-1/2 w-px bg-white/25" />
          {!yDisabled && <div className="pointer-events-none absolute inset-x-0 top-1/2 h-px bg-white/25" />}
          <div
            className="pointer-events-none absolute size-5 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-white bg-brand shadow-[0_1px_6px_rgba(0,0,0,.5)] transition-[left,top] duration-100 motion-reduce:transition-none"
            style={{ left: `${fx * 100}%`, top: `${(yDisabled ? 0.5 : 1 - fy) * 100}%` }}
          />
          {!yDisabled && (
            <>
              <span className="pointer-events-none absolute top-1.5 left-2 text-[11px] text-white/85">{labels[3]}</span>
              <span className="pointer-events-none absolute bottom-1.5 left-2 text-[11px] text-white/85">{labels[2]}</span>
            </>
          )}
          <span className="pointer-events-none absolute right-2 bottom-1.5 rounded bg-black/45 px-1.5 py-0.5 font-mono text-[11px] text-white">{yDisabled ? values[0] : `${values[0]} · ${values[1]}`}</span>
        </div>
      </div>
      <div className="flex justify-between text-[11px] text-muted-foreground">
        <span>{labels[0]}</span>
        <span>{labels[1]}</span>
      </div>
      <p className="text-xs text-muted-foreground">{hint}</p>
    </div>
  );
}
