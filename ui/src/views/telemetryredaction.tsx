// What a project redacts of what its telemetry sends (card 1122, O8; `docs/design/otel.md` §10), in its Telemetry in the
// project's Settings (`TelemetrySettings`, card 1191): each pattern on or off, the attribute keys it keeps, those it keeps
// hashed, and how many values each signal's last request had masked, dropped and hashed, never what. Its own secrets
// are always masked, and nothing here turns that off. Read once and again as the stream says it was set, or as a
// pipeline of the project laid rows (a request's events heard), never by asking on a timer.

import { useCallback, useEffect, useState } from 'preact/hooks';
import { attempt } from '../store.ts';
import { ALWAYS_KEPT, countsSaid, keysOf, PATTERNS, SIGNALS } from '../telemetry.ts';
import type { Redacted, Redaction } from '../telemetry.ts';
import { keepRedaction, readRedaction } from '../telemetrycalls.ts';
import { Field, useEvents } from '../ui.tsx';
import { ago } from '../util.ts';

/** What is being changed and not yet saved: each pattern, whether only the keys named are kept, and the two lists as written. */
interface Draft {
  patterns: Record<string, boolean>;
  only: boolean;
  allowed: string;
  hashed: string;
}

const draftOf = (kept: Redaction): Draft => ({
  patterns: { ...kept.patterns },
  only: kept.allowed !== null,
  allowed: (kept.allowed ?? []).join('\n'),
  hashed: kept.hashed.join('\n'),
});

/** What a draft asks to keep. */
const askedOf = (draft: Draft): Redaction => ({
  patterns: draft.patterns,
  allowed: draft.only ? keysOf(draft.allowed) : null,
  hashed: keysOf(draft.hashed),
});

export function RedactionPart({ project }: { project: string }) {
  const [kept, setKept] = useState<Redaction | null>(null);
  const [redacted, setRedacted] = useState<Redacted>({});
  const [draft, setDraft] = useState<Draft | null>(null);
  const [busy, setBusy] = useState(false);
  const read = useCallback(
    () =>
      void readRedaction(project).then(
        (now) => (setKept(now.redaction), setRedacted(now.redacted)),
        () => setKept(null),
      ),
    [project],
  );
  useEffect(read, [read]);
  useEvents(['otlp.set', 'project.fill.items'], (event) => event.data?.project === project && read(), [read, project], read);
  if (!kept) return null;
  const now = draft ?? draftOf(kept);
  const change = (said: Partial<Draft>) => setDraft({ ...now, ...said });
  const changed = JSON.stringify(askedOf(now)) !== JSON.stringify(askedOf(draftOf(kept)));
  const save = async () => {
    setBusy(true);
    const saved = await attempt(() => keepRedaction(project, askedOf(now)));
    setBusy(false);
    if (saved) (setKept(saved), setDraft(null));
  };
  return (
    <section class="telemetry-part telemetry-redaction" aria-label="Redaction">
      <h3>Redaction</h3>
      <p class="faint">
        What an application sends is redacted as it is read, before anything of it is kept. The project's own secrets are always masked as{' '}
        <code>‹secret›</code>, wherever they appear.
      </p>
      <fieldset class="telemetry-patterns">
        <legend>Mask</legend>
        {PATTERNS.map((one) => (
          <label key={one.word} class="telemetry-check">
            <input
              type="checkbox"
              name={`pattern-${one.word}`}
              checked={now.patterns[one.word] !== false}
              onChange={(event) => change({ patterns: { ...now.patterns, [one.word]: event.currentTarget.checked } })}
            />
            <span>{one.label}</span>
            <code>{one.mark}</code>
          </label>
        ))}
      </fieldset>
      <label class="telemetry-check">
        <input type="checkbox" name="only" checked={now.only} onChange={(event) => change({ only: event.currentTarget.checked })} />
        <span>Keep only the attribute keys named</span>
      </label>
      {now.only && (
        <Field label="Attribute keys kept, one a line">
          <textarea name="allowed" rows={3} value={now.allowed} placeholder="user.id" onInput={(event) => change({ allowed: event.currentTarget.value })} />
          <span class="faint">Any other is dropped as it comes. {ALWAYS_KEPT.join(', ')} are always kept: every row is made of them.</span>
        </Field>
      )}
      <Field label="Attribute keys hashed, one a line">
        <textarea name="hashed" rows={2} value={now.hashed} placeholder="user.id" onInput={(event) => change({ hashed: event.currentTarget.value })} />
        <span class="faint">Kept as a hash made with this project's own key: the same value is the same hash, to group by, and the value is never kept.</span>
      </Field>
      <button type="button" class="telemetry-redaction-save" disabled={!changed || busy} onClick={() => void save()}>
        Save
      </button>
      <dl class="telemetry-redacted" aria-label="The last request of each signal">
        {SIGNALS.map((one) => {
          const last = redacted[one.called.toLowerCase()];
          return (
            <div key={one.path} data-signal={one.called.toLowerCase()}>
              <dt>{one.called}</dt>
              <dd>{last ? `${countsSaid(last.counts)} · ${ago(last.at)}` : <span class="faint">Nothing received yet</span>}</dd>
            </div>
          );
        })}
      </dl>
    </section>
  );
}
