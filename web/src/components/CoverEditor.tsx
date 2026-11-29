import { useId, useState } from 'react';
import { ChevronDown } from 'lucide-react';
import { cn } from '@/lib/utils';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import type { Strings } from '../i18n';
import { coverProblem } from '../import/lut';
import { coverIcon, validCover, validCoverText, type CoverFields } from '../import/names';
import { TaskSlot, type TaskResult } from '../import/task';
import { CoverIcon } from './EffectIcon';

/** The cover fields of an effect and why the camera cannot draw them (`coverProblem`). */
export interface CoverEditor {
  cover: CoverFields;
  /** Why the camera cannot draw the cover, or null while it can or while the check runs. */
  error: string | null;
  /** Sets the cover and checks that the camera can draw it. */
  show: (next: CoverFields) => Promise<TaskResult<string | null>>;
  /** Checks other fields without showing them. A later check or edit replaces this one. */
  probe: (fields: CoverFields) => Promise<TaskResult<string | null>>;
  /** Stops the running check. */
  cancel: () => void;
}

/** The state of a cover editor that starts with `initial`. Only the newest check changes it. */
export function useCoverEditor(initial: CoverFields): CoverEditor {
  const [cover, setCover] = useState<CoverFields>(initial);
  const [error, setError] = useState<string | null>(null);
  const [check] = useState(() => new TaskSlot());

  function show(next: CoverFields): Promise<TaskResult<string | null>> {
    setCover(next);
    setError(null);
    if (!validCover(next)) {
      check.cancel();
      return Promise.resolve({ current: false });
    }
    const checked = check.run(() => coverProblem(next));
    void checked.then((result) => {
      if (result.current) setError(result.value);
    });
    return checked;
  }

  return {
    cover,
    error,
    show,
    probe: (fields) => check.run(() => coverProblem(fields)),
    cancel: () => check.cancel(),
  };
}

interface Props {
  strings: Strings;
  editor: CoverEditor;
  disabled?: boolean;
}

/**
 * The film cover icon of an effect: the icon and its text in one row, and the brand, film name,
 * number, and band to edit behind "Edit the icon", which opens by itself when a field needs a fix.
 */
export function CoverFieldset({ strings: t, editor, disabled }: Props) {
  const ids = useId();
  const { cover, error } = editor;
  const [opened, setOpened] = useState(false);
  const invalid = !validCover(cover) || !!error;
  const open = opened || invalid;
  const edit = <K extends keyof CoverFields>(key: K, value: CoverFields[K]) =>
    void editor.show({ ...cover, [key]: value });
  const summary = [cover.brand, cover.name, cover.number].filter(Boolean).join(" · ");
  return (
    <fieldset className="flex flex-col gap-2 disabled:opacity-60" disabled={disabled}>
      <legend className="mb-2 text-sm font-medium">{t.iconHeading}</legend>
      <div className="flex items-start gap-4 rounded-xl border bg-card p-3">
        <div className="flex size-[84px] shrink-0 items-center justify-center rounded-lg bg-muted">
          <CoverIcon cover={coverIcon(cover)} className="size-16" />
        </div>
        <div className="min-w-0 flex-1">
          <button
            type="button"
            aria-expanded={open}
            aria-controls={`${ids}-fields`}
            disabled={invalid}
            onClick={() => setOpened(!opened)}
            className="-mx-2 flex w-[calc(100%+1rem)] items-center justify-between gap-2 rounded-md px-2 py-1.5 text-left text-sm font-medium outline-none transition-colors hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-default disabled:hover:bg-transparent"
          >
            {t.iconEdit}
            <ChevronDown className={cn("size-4 shrink-0 text-muted-foreground transition-transform", open && "rotate-180")} aria-hidden="true" />
          </button>
          <p className="truncate text-[13px] text-muted-foreground">{summary}</p>
          {open && (
            <div id={`${ids}-fields`} className="mt-3 grid grid-cols-2 gap-3">
              {(
                [
                  ["brand", t.iconBrand, true],
                  ["name", t.iconFilm, true],
                  ["number", t.iconNumber, false],
                ] as const
              ).map(([key, label, required]) => (
                <div key={key} className="flex min-w-0 flex-col gap-1.5">
                  <Label htmlFor={`${ids}-${key}`}>{label}</Label>
                  <Input
                    id={`${ids}-${key}`}
                    type="text"
                    value={cover[key]}
                    maxLength={12}
                    aria-invalid={(required || cover[key] !== "") && !validCoverText(cover[key])}
                    onChange={(event) => edit(key, event.target.value)}
                  />
                </div>
              ))}
              <div className="flex items-center gap-2 self-end pb-2.5">
                <Checkbox
                  id={`${ids}-band`}
                  checked={cover.band}
                  onCheckedChange={(value) => edit("band", value === true)}
                />
                <Label htmlFor={`${ids}-band`}>{t.iconBand}</Label>
              </div>
              {!validCover(cover) && <p className="col-span-2 text-sm text-destructive">{t.iconNote}</p>}
            </div>
          )}
        </div>
      </div>
      {error && <p className="text-sm text-destructive">{t.iconTooWide}</p>}
    </fieldset>
  );
}
